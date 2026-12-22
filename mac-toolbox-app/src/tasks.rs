//! Async tasks in an [`Application`] (feature `async`).
//!
//! `ctx.spawn(future)` starts a task that the application's event loop runs
//! between events. It waits for what `mac-toolbox-async` offers (re-exported
//! as [`aio`](crate::aio)): timers, files, TCP, serial, channels, and with
//! `std` closures on the thread pool (`aio::pool`). The window, the menus and
//! the other tasks go on meanwhile.
//!
//! A task does not borrow the application: it lives across many events. It
//! holds an [`AppHandle`] instead, and hands the event loop closures that run
//! with `&mut` application and context, between two events:
//!
//! ```rust,ignore
//! fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
//!     if let Event::MenuSelect(raw) = event {
//!         if let Some(MenuSelection::File(FileMenu::Render)) = raw.as_menu() {
//!             let app = ctx.handle(self);
//!             let scene = self.scene.clone();
//!             self.render = ctx.spawn(async move {
//!                 // One closure per processor on Mac OS 9; see `aio::pool`.
//!                 let rows = pool::map(0..HEIGHT, move |y| scene.row(y)).await;
//!                 // On the main thread, with `&mut self`: draw, and answer.
//!                 let bytes = app.update(|me, ctx| me.show(rows, ctx)).await;
//!                 if let Err(e) = fs::write("Picture", &bytes).await {
//!                     app.update(move |me, ctx| me.report(e, ctx)).await;
//!                 }
//!             });
//!         }
//!     }
//!     Command::None
//! }
//! ```
//!
//! - **The application owns its work.** A [`Task`] ends when it is dropped,
//!   so a new value in `self.render` cancels the old one (and with it the
//!   pool's closures nobody waits for any more, and an `update` not yet
//!   run). [`Task::cancel`] ends it by hand; [`Task::detach`] lets it go on
//!   by itself.
//! - **Modal dialogs and alerts** keep the tasks running. Closures handed to
//!   the application wait until the method that shows the dialog has
//!   returned, as `self` is borrowed until then.
//! - **Menus being pulled down and windows being dragged** hold the tasks
//!   (the Toolbox does not return), as they hold `idle`; pool threads go on
//!   where they are preemptive.
//! - **Quit** calls [`Application::exit`], drops every task and waits for the
//!   system's calls in flight. A task that must finish first (a save) ends
//!   with [`AppHandle::quit`].
//!
//! Without std the program needs an allocator (`#[mac_main(with_alloc)]`),
//! and there is no pool. A program built with the feature that starts no task
//! never starts the runtime.

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::rc::Rc;
use core::cell::{Cell, RefCell};
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

use mac_toolbox_async::runtime;
pub use mac_toolbox_async::Task;

use crate::manager::{AppContext, ManagerSet};
use crate::runtime::Application;

type Post<A, M> = Box<dyn FnOnce(&mut A, &mut AppContext<M>)>;

/// What the tasks have for the event loop.
pub(crate) struct Posts<A, M: ManagerSet> {
    queue: RefCell<VecDeque<Post<A, M>>>,
    quit: Cell<bool>,
}

/// Before `init`, so that it can already start tasks.
pub(crate) fn install<A: Application<M>, M: ManagerSet>(ctx: &mut AppContext<M>) {
    let posts: Posts<A, M> = Posts { queue: RefCell::new(VecDeque::new()), quit: Cell::new(false) };
    ctx.base.posts = Some(Rc::new(posts));
}

/// The event loop's hold on the tasks.
pub(crate) struct Pump<A, M: ManagerSet> {
    posts: Option<Rc<Posts<A, M>>>,
}

/// What a pass came to: how long the loop may sleep, or that a task quit.
pub(crate) enum Pass {
    Sleep(u32),
    Quit,
}

impl<A: Application<M>, M: ManagerSet> Pump<A, M> {
    pub(crate) fn new(ctx: &AppContext<M>) -> Self {
        Pump { posts: posts(ctx) }
    }

    /// One pass: the woken tasks, the closures they left, and the tasks once
    /// more if there were any (one that awaited its closure goes on now, not
    /// after the next event). `idle`: how long the loop would sleep.
    pub(crate) fn pass(&self, app: &mut A, ctx: &mut AppContext<M>, idle: u32) -> Pass {
        let started = runtime::started();
        let mut busy = started && runtime::poll();
        if let Some(posts) = &self.posts {
            if posts.run(app, ctx) {
                busy = true;
                if runtime::started() {
                    runtime::poll();
                }
            }
            if posts.quit.get() {
                // What the tasks left just before (in the second poll).
                posts.run(app, ctx);
                return Pass::Quit;
            }
        }
        if busy {
            Pass::Sleep(0)
        } else if started {
            Pass::Sleep(runtime::sleep_ticks(idle))
        } else {
            Pass::Sleep(idle)
        }
    }

    /// The end of the program's tasks, after `Application::exit`.
    pub(crate) fn shutdown(self) {
        if runtime::started() {
            runtime::shutdown();
        }
    }
}

impl<A, M: ManagerSet> Posts<A, M> {
    /// Runs the closures that wait now, in order (those they add wait for the
    /// next pass). Whether there were any.
    fn run(&self, app: &mut A, ctx: &mut AppContext<M>) -> bool {
        let n = self.queue.borrow().len();
        for _ in 0..n {
            // Taken out first: the closure may post.
            let Some(f) = self.queue.borrow_mut().pop_front() else { break };
            f(app, ctx);
        }
        n != 0
    }
}

fn posts<A: Application<M>, M: ManagerSet>(ctx: &AppContext<M>) -> Option<Rc<Posts<A, M>>> {
    ctx.base.posts.clone()?.downcast().ok()
}

impl<M: ManagerSet> AppContext<M> {
    /// Starts `future` as a task of the application's event loop. Dropping
    /// the [`Task`] ends it, so the application keeps it (or calls
    /// [`Task::detach`]). See the module [`tasks`](crate::tasks).
    pub fn spawn<F: Future + 'static>(&self, future: F) -> Task<F::Output> {
        Task::spawn(future)
    }

    /// The application, for its tasks: `ctx.handle(self)`.
    ///
    /// # Panics
    ///
    /// When `app` is not of the type `AppBuilder::run` was given.
    #[track_caller]
    pub fn handle<A: Application<M>>(&self, _app: &A) -> AppHandle<A, M> {
        match posts(self) {
            Some(posts) => AppHandle { posts },
            None => panic!("AppContext::handle: not the application this program runs"),
        }
    }
}

/// The running application, as its tasks reach it (see the module
/// [`tasks`](crate::tasks)). From `ctx.handle(self)`; clones are the same
/// application. It stays on the main thread: a pool closure returns its
/// result to the task, which has the handle.
pub struct AppHandle<A, M: ManagerSet = crate::manager::StandardManagers> {
    posts: Rc<Posts<A, M>>,
}

impl<A, M: ManagerSet> Clone for AppHandle<A, M> {
    fn clone(&self) -> Self {
        AppHandle { posts: self.posts.clone() }
    }
}

impl<A: Application<M>, M: ManagerSet> AppHandle<A, M> {
    /// Runs `f` with the application and its context, between two events;
    /// awaiting the future gives what `f` returns. `f` is queued when this is
    /// called, behind those queued before; dropping the future before `f` has
    /// run (the task was cancelled) takes it back.
    ///
    /// ```rust,ignore
    /// let folder = app.update(|me, _| me.folder.clone()).await;
    /// ```
    pub fn update<R: 'static>(&self, f: impl FnOnce(&mut A, &mut AppContext<M>) -> R + 'static) -> Update<R> {
        let reply = Rc::new(Reply { state: Cell::new(ReplyState::Waiting(None)) });
        let theirs = reply.clone();
        self.post(move |app, ctx| {
            // Nobody waits: the task is gone, and what it wanted with it.
            if Rc::strong_count(&theirs) == 1 {
                return;
            }
            let r = f(app, ctx);
            if let ReplyState::Waiting(Some(w)) = theirs.state.replace(ReplyState::Ready(r)) {
                w.wake();
            }
        });
        Update { reply }
    }

    /// As [`update`](Self::update) without an answer: `f` runs whatever
    /// becomes of the task. Also for code that is no task (a callback).
    pub fn post(&self, f: impl FnOnce(&mut A, &mut AppContext<M>) + 'static) {
        self.posts.queue.borrow_mut().push_back(Box::new(f));
    }

    /// Ends the program as [`Command::Quit`](crate::Command::Quit) does, at
    /// the loop's next pass, after the closures queued by then.
    pub fn quit(&self) {
        self.posts.quit.set(true);
    }

    /// Starts another task, as `ctx.spawn` does.
    pub fn spawn<F: Future + 'static>(&self, future: F) -> Task<F::Output> {
        Task::spawn(future)
    }
}

struct Reply<R> {
    state: Cell<ReplyState<R>>,
}

enum ReplyState<R> {
    Waiting(Option<Waker>),
    Ready(R),
}

/// The future of [`AppHandle::update`].
#[must_use = "dropping it takes the closure back: await it, or use `post`"]
pub struct Update<R> {
    reply: Rc<Reply<R>>,
}

impl<R> Future for Update<R> {
    type Output = R;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<R> {
        match self.reply.state.replace(ReplyState::Waiting(None)) {
            ReplyState::Ready(r) => Poll::Ready(r),
            ReplyState::Waiting(_) => {
                self.reply.state.set(ReplyState::Waiting(Some(cx.waker().clone())));
                Poll::Pending
            }
        }
    }
}
