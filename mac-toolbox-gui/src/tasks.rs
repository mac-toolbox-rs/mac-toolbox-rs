//! Async tasks in a window (feature `async`): `ui.spawn(future)`.
//!
//! The futures are those of `mac-toolbox-async` (re-exported as
//! [`aio`](crate::aio)): timers, files, TCP and serial over the Mac's own
//! asynchronous calls. The window's event loop is their executor: each pass
//! of `next_event` turns the reactor and polls the tasks that were woken
//! (`aio::runtime::poll`), and sleeps in `WaitNextEvent` no longer than the
//! next timer (`aio::runtime::sleep_ticks`). After a pass that polled a task,
//! `ui` runs once, so what the task changed (a [`Shared`] value) is shown;
//! as `ui` compares each value with what its item last showed, a task that
//! changes one number costs one item's redraw.
//!
//! - **Handles.** [`Task<T>`] is what `ui.spawn` gives: dropping it, or
//!   [`Task::cancel`], ends the task (its future is dropped: timers come off
//!   the queue, calls in flight are left to finish into memory the runtime
//!   owns). So a window's state owns its work. (`aio::spawn_local`'s
//!   `JoinHandle` detaches on drop, as tokio's does; `Task` is the other
//!   choice, for state a window holds.)
//! - **Sharing.** A task and the window share values through [`Shared<T>`]
//!   (an `Rc`: tasks run on the main thread, so no lock). Messages go
//!   through `aio::sync::channel`.
//! - **Modal dialogs and alerts** keep the tasks running: their filter
//!   polls on null events, and a gui modal dialog's `ui` runs after a pass
//!   that polled a task. A task should not open a modal itself: while it is
//!   up the other tasks wait (the executor is not re-entrant), which is never
//!   unsound but stalls them. Tasks change state; `ui` opens modals.
//! - **Quit** drops every task, takes the Time Manager task out and waits
//!   for the calls in flight (`aio::runtime::shutdown`) before the program
//!   returns.
//!
//! Without std the program needs an allocator: `run_app!(App, with_alloc)`.

extern crate alloc;

use alloc::rc::Rc;
use core::cell::{Cell, RefCell};
use core::future::Future;

use mac_toolbox_async::{spawn_local, JoinHandle};

/// A task a window started (`ui.spawn`): its result once it has finished.
/// Dropping it ends the task.
pub struct Task<T> {
    handle: Option<JoinHandle<T>>,
}

impl<T> Default for Task<T> {
    fn default() -> Self { Task { handle: None } }
}

impl<T> Task<T> {
    /// No task: what a field holds before anything is started.
    pub const fn none() -> Self { Task { handle: None } }
    /// Started, and neither finished nor cancelled.
    pub fn running(&self) -> bool { self.handle.as_ref().is_some_and(|h| !h.is_finished()) }
    /// Finished (with a result not yet taken).
    pub fn finished(&self) -> bool { self.handle.as_ref().is_some_and(|h| h.is_finished()) }
    /// The result, once, after the task has finished. `None` while it runs,
    /// after `cancel`, and once the result has been taken.
    pub fn take_result(&mut self) -> Option<T> {
        let h = self.handle.as_mut()?;
        match h.try_take()? {
            Ok(v) => { self.handle = None; Some(v) }
            Err(_) => { self.handle = None; None }
        }
    }
    /// Ends the task now: its future is dropped (see the module's notes).
    pub fn cancel(&mut self) {
        if let Some(h) = self.handle.take() { h.abort() }
    }
}

impl<T> Drop for Task<T> {
    fn drop(&mut self) { self.cancel() }
}

/// Starts `future` as a task of the window's event loop.
pub(crate) fn spawn<F: Future + 'static>(future: F) -> Task<F::Output> {
    STARTED.with(|s| s.set(true));
    Task { handle: Some(spawn_local(future)) }
}

/// A value a window shows and its tasks change: `Rc<RefCell<T>>` under
/// another name. Clones share the value.
pub struct Shared<T>(Rc<RefCell<T>>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self { Shared(self.0.clone()) }
}
impl<T: Default> Default for Shared<T> {
    fn default() -> Self { Shared::new(T::default()) }
}
impl<T> Shared<T> {
    pub fn new(value: T) -> Self { Shared(Rc::new(RefCell::new(value))) }
    /// Replaces the value.
    pub fn set(&self, value: T) { *self.0.borrow_mut() = value }
    /// Replaces the value and gives the old one.
    pub fn replace(&self, value: T) -> T { self.0.replace(value) }
    /// Reads the value in place.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R { f(&self.0.borrow()) }
    /// Changes the value in place.
    pub fn update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R { f(&mut self.0.borrow_mut()) }
}
impl<T: Clone> Shared<T> {
    /// A copy of the value.
    pub fn get(&self) -> T { self.0.borrow().clone() }
}

/// A flag of the event loop's, on a Mac.
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
struct Flag(Cell<bool>);
// SAFETY: on a Mac the gui runs on the main thread only
// (`toolbox::assert_main` at its entry points, `mac_toolbox_core`'s check);
// with std the program's other threads have no way to these flags (private
// to this module, used by `spawn`, the event loop and the modal filter, all
// main-thread code). (On the development computer each test thread runs its
// own program: the flags are thread-locals there.)
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
unsafe impl Sync for Flag {}
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
impl Flag {
    fn with<R>(&self, f: impl FnOnce(&Cell<bool>) -> R) -> R { f(&self.0) }
}
/// Whether a task has ever been started: until then the event loop leaves
/// the runtime alone and modal dialogs keep the Dialog Manager's own
/// handling (no filter).
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
static STARTED: Flag = Flag(Cell::new(false));
/// A pass polled a task and `ui` has not run since.
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
static OWED: Flag = Flag(Cell::new(false));
#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
std::thread_local! {
    static STARTED: Cell<bool> = const { Cell::new(false) };
    static OWED: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn started() -> bool { STARTED.with(|s| s.get()) }

/// The event loop's pass: true while `ui` is owed a run for what the
/// tasks did (until `ran_ui`). Nothing until the first `spawn`: a program
/// built with the feature that starts no task never starts the runtime
/// (tasks are started with `ui.spawn` and `Start::spawn`).
#[inline]
pub(crate) fn pass() -> bool {
    if !started() {
        return false;
    }
    if mac_toolbox_async::runtime::poll() {
        OWED.with(|o| o.set(true));
    }
    OWED.with(|o| o.get())
}
/// `ui` has run: it has shown what the tasks changed.
#[inline(always)]
pub(crate) fn ran_ui() { OWED.with(|o| o.set(false)) }

/// The end of the program's tasks (Quit): every task is dropped and the
/// calls in flight are waited for.
pub(crate) fn shutdown() {
    if started() {
        mac_toolbox_async::runtime::shutdown();
    }
}

/// Modal dialogs and alerts: a filter that keeps the tasks running.
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
pub(crate) mod modal {
    use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
    use mac_toolbox_sys as sys;

    /// A pass that polled a task ends `ModalDialog` with item 0 (a gui
    /// dialog's `ui` then runs); an alert's filter leaves it running.
    static ITEM0: AtomicBool = AtomicBool::new(false);
    static UPP: AtomicUsize = AtomicUsize::new(0);

    /// Called by the Dialog Manager for each event of `ModalDialog` or an
    /// alert, on the main thread.
    unsafe extern "pascal" fn filter_proc(dialog: sys::DialogPtr, event: *mut sys::EventRecord, item: *mut i16) -> sys::Boolean {
        // SAFETY: the Dialog Manager passes a valid event record and item.
        let (what, message) = unsafe { ((*event).what, (*event).message) };
        // A null event, or an update for another window (which comes again
        // and again while the dialog is up, with no null event meanwhile).
        if what == 0 || (what == 6 && message as usize != dialog as usize) {
            #[cfg(feature = "std")]
            mac_toolbox_core::events::yield_to_threads();
            let ran = mac_toolbox_async::runtime::poll();
            #[cfg(feature = "std")]
            let ran = mac_toolbox_core::main_thread::take_wake() || ran;
            if ran && ITEM0.load(Relaxed) {
                // SAFETY: as above.
                unsafe { *item = 0 };
                return 1;
            }
            return 0;
        }
        if what == 3 {
            // keyDown: Return and Enter press the default item, as the Dialog
            // Manager does without a filter.
            let character = message as u8;
            if character == 13 || character == 3 {
                // SAFETY: `dialog` is the Dialog Manager's dialog record.
                unsafe { *item = (*(dialog as sys::DialogPeek)).aDefItem };
                return 1;
            }
        }
        0
    }

    /// The filter to give `ModalDialog` (`item0`) or an alert while the
    /// program has tasks; null (the Dialog Manager's own handling) before
    /// the first task.
    pub(crate) fn filter(item0: bool) -> sys::ModalFilterUPP {
        if !super::started() {
            return core::ptr::null_mut();
        }
        ITEM0.store(item0, Relaxed);
        if UPP.load(Relaxed) == 0 {
            // SAFETY: main thread; a routine descriptor on PowerPC (the
            // procedure itself on 68k), kept for the program's life.
            let upp = unsafe { sys::NewModalFilterUPP(Some(filter_proc)) } as usize;
            UPP.store(upp, Relaxed);
        }
        UPP.load(Relaxed) as sys::ModalFilterUPP
    }
}
