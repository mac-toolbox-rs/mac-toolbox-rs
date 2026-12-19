//! Tasks on the heap (`alloc`): [`spawn_local`] and [`JoinHandle`].
//!
//! One executor per program, on the main thread. A task is an `Rc` holding
//! its future (it never moves once there, so it stays pinned), its output,
//! and the waker slot that wakes it. Tasks need not be `Send`: they never
//! leave the main thread.

use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

use crate::executor::{self, PassClock};
use crate::platform::{self, MainCell};
use crate::waker::{self, Slot};

const RUNNING: u8 = 0;
const DONE: u8 = 1;
const ABORTED: u8 = 2;

struct Header {
    slot: &'static Slot,
    state: Cell<u8>,
    join: Cell<Option<Waker>>,
}

struct Task<F: Future> {
    header: Header,
    fut: RefCell<Option<F>>,
    out: Cell<Option<F::Output>>,
}

trait Erased {
    fn header(&self) -> &Header;
    /// Polls; true when the task has ended (done or aborted).
    fn poll(&self) -> bool;
    /// Drops the future if it is not being polled; gives whether it did.
    fn drop_future(&self) -> bool;
    /// The future is not being polled.
    fn idle(&self) -> bool;
}

trait Joinable<T>: Erased {
    fn take(&self) -> Option<T>;
}

impl<F: Future> Erased for Task<F> {
    fn header(&self) -> &Header {
        &self.header
    }

    fn poll(&self) -> bool {
        if self.header.state.get() != RUNNING {
            self.drop_future();
            return true;
        }
        let Ok(mut fut) = self.fut.try_borrow_mut() else {
            // Being polled already (a nested pass): not now.
            return false;
        };
        let Some(f) = fut.as_mut() else { return true };
        // SAFETY: the future lives inside an `Rc` allocation and is never
        // moved out of it: it is only dropped in place (set to None). So it
        // is pinned for its whole life.
        let f = unsafe { Pin::new_unchecked(f) };
        let slot = self.header.slot;
        platform::coop_reset();
        executor::POLLS.store(executor::POLLS.load(core::sync::atomic::Ordering::Relaxed).wrapping_add(1), core::sync::atomic::Ordering::Relaxed);
        let w = slot.waker();
        match f.poll(&mut Context::from_waker(&w)) {
            Poll::Ready(v) => {
                *fut = None;
                drop(fut);
                self.out.set(Some(v));
                self.header.state.set(DONE);
                if let Some(j) = self.header.join.take() {
                    j.wake();
                }
                true
            }
            Poll::Pending => false,
        }
    }

    fn drop_future(&self) -> bool {
        match self.fut.try_borrow_mut() {
            Ok(mut f) => {
                // Dropped in place, never moved out (it is pinned: see
                // `poll`): what it owns is released here (timers unqueued,
                // calls orphaned).
                *f = None;
                true
            }
            Err(_) => false,
        }
    }

    fn idle(&self) -> bool {
        self.fut.try_borrow_mut().is_ok()
    }
}

impl<F: Future> Joinable<F::Output> for Task<F> {
    fn take(&self) -> Option<F::Output> {
        self.out.take()
    }
}

struct Local {
    tasks: Vec<Rc<dyn Erased>>,
}

static LOCAL: MainCell<Local> = MainCell::new(Local { tasks: Vec::new() });

/// The task was aborted (or the runtime shut down) before it finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cancelled;

impl core::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("task cancelled")
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Cancelled {}

/// Starts `fut` as a task on the main thread's executor. It runs on the
/// passes of the program's loop: the framework's event loop with the
/// feature `async`, [`block_on`](crate::block_on), or an
/// [`Executor`](crate::Executor)'s.
///
/// Dropping the [`JoinHandle`] lets the task run on (detached), as in
/// tokio; [`JoinHandle::abort`] ends it.
pub fn spawn_local<F: Future + 'static>(fut: F) -> JoinHandle<F::Output> {
    platform::init();
    let slot = waker::take().expect("aio: no waker slot");
    slot.ready.set();
    platform::pending().set();
    let task: Rc<Task<F>> = Rc::new(Task {
        header: Header { slot, state: Cell::new(RUNNING), join: Cell::new(None) },
        fut: RefCell::new(Some(fut)),
        out: Cell::new(None),
    });
    let erased: Rc<dyn Erased> = task.clone();
    LOCAL.with(|l| l.tasks.push(erased));
    JoinHandle { task }
}

/// Polls the woken tasks once each (the pass's task half). Tasks spawned
/// during the pass are polled on the next one.
pub(crate) fn poll_ready(clock: &PassClock) {
    let n = LOCAL.with(|l| l.tasks.len());
    let mut i = 0;
    let mut ended = false;
    while i < n {
        let t = LOCAL.with(|l| l.tasks.get(i).cloned());
        let Some(t) = t else { break };
        i += 1;
        let h = t.header();
        let aborted = h.state.get() != RUNNING;
        if !aborted && !h.slot.ready.get() {
            continue;
        }
        if !clock.left() {
            PassClock::stopped();
            break;
        }
        h.slot.ready.clear();
        if t.poll() {
            ended = true;
        }
    }
    if ended {
        tidy();
    }
}

/// Takes ended tasks off the list: their futures are dropped (outside the
/// list's borrow: a future's drop may do anything) and their slots given
/// back (the Rc's last owner may be a JoinHandle, which only reads the
/// output).
fn tidy() {
    let mut gone: Vec<Rc<dyn Erased>> = Vec::new();
    LOCAL.with(|l| {
        let mut k = 0;
        while k < l.tasks.len() {
            if l.tasks[k].header().state.get() != RUNNING && l.tasks[k].idle() {
                gone.push(l.tasks.remove(k));
            } else {
                k += 1;
            }
        }
    });
    for t in gone {
        t.drop_future();
        waker::give(t.header().slot);
    }
}

/// Tasks not yet ended.
pub fn tasks() -> usize {
    LOCAL.with(|l| l.tasks.len())
}

/// Drops every task (at the program's end).
pub(crate) fn shutdown() {
    loop {
        let t = LOCAL.with(|l| l.tasks.pop());
        let Some(t) = t else { break };
        let h = t.header();
        if h.state.get() == RUNNING {
            h.state.set(ABORTED);
        }
        t.drop_future();
        if let Some(j) = h.join.take() {
            j.wake();
        }
        waker::give(h.slot);
    }
}

/// A handle on a task of [`spawn_local`]: a future of its output
/// (`Err(Cancelled)` if it was aborted). Dropping it detaches the task.
pub struct JoinHandle<T> {
    task: Rc<dyn Joinable<T>>,
}

impl<T> JoinHandle<T> {
    /// Ends the task: its future is dropped (now, or on the next pass if it
    /// is being polled), and awaiting the handle gives `Err(Cancelled)`.
    /// Nothing happens to a task that has finished.
    pub fn abort(&self) {
        let h = self.task.header();
        if h.state.get() != RUNNING {
            return;
        }
        h.state.set(ABORTED);
        // Dropped now, unless it is being polled (then after that poll); its
        // slot goes back when the executor next tidies the list.
        self.task.drop_future();
        h.slot.ready.set();
        platform::pending().set();
        if let Some(j) = h.join.take() {
            j.wake();
        }
    }

    /// The task has ended (finished or aborted).
    pub fn is_finished(&self) -> bool {
        self.task.header().state.get() != RUNNING
    }

    /// The output if the task has ended (once).
    pub fn try_take(&mut self) -> Option<Result<T, Cancelled>> {
        match self.task.header().state.get() {
            RUNNING => None,
            DONE => self.task.take().map(Ok),
            _ => Some(Err(Cancelled)),
        }
    }
}

impl<T> Future for JoinHandle<T> {
    type Output = Result<T, Cancelled>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if let Some(r) = this.try_take() {
            return Poll::Ready(r);
        }
        let h = this.task.header();
        if h.state.get() == DONE {
            // The output was taken already.
            return Poll::Ready(Err(Cancelled));
        }
        let old = h.join.take();
        match old {
            Some(w) if w.will_wake(cx.waker()) => h.join.set(Some(w)),
            _ => h.join.set(Some(cx.waker().clone())),
        }
        Poll::Pending
    }
}
