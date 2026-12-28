//! The main thread, and how other threads get work done on it.
//!
//! **Only the main thread may call the Toolbox.** On Mac OS 8.6 and 9 a
//! PowerPC program's `std::thread` threads are preemptive Multiprocessing
//! Services tasks, and a task that calls QuickDraw, the Window, Menu, Dialog,
//! Control or Event Manager, the Memory Manager (`NewHandle`,
//! `DisposeHandle`, ...), the Resource Manager or the framework's networking
//! crashes the Mac or corrupts it. Everywhere else (68k, PowerPC without
//! Multiprocessing Services) std's threads are the Thread Manager's
//! cooperative threads, which the system would let call the Toolbox; the
//! framework applies the same rule there, so that a program tested on a
//! Quadra or a Plus behaves the same on Mac OS 9.
//!
//! What the framework does about it:
//!
//! - **At compile time:** every type through which the Toolbox is reached is
//!   neither `Send` nor `Sync`: windows, ports, handles and the handle-based
//!   collections (`Handle`, `HVec`, `HHashMap`, `Hrc`, `MacString`,
//!   `StringHandle`), `QuickDraw`, the menus, controls, dialogs, resources,
//!   TextEdit, the networking types, the app framework's `AppContext` and
//!   mac-toolbox-gui's `Ui`. Such a value cannot be moved into
//!   `std::thread::spawn` or used from a `std::thread::scope` thread: the
//!   compiler says ``cannot be sent between threads safely``.
//! - **At run time (feature `std`):** the functions that need no such value
//!   (`sound::sys_beep`, `init::init_all`, `Handle::new`, the drawing
//!   functions, `events::wait_next_event`, ...) check that they run on the
//!   main thread and panic with ``... called off the main thread`` when they
//!   do not. Without std there are no threads and no check.
//!
//! # Getting results to the window
//!
//! With plain std: a worker gets a `std::sync::mpsc::Sender` (or an
//! `Arc<Mutex<..>>`, an atomic, any std type that is `Send`), and the program
//! keeps the `Receiver` and empties it where its event loop gives it a turn:
//!
//! - mac-toolbox-app: in `Application::idle`, with `try_recv`/`try_iter`;
//! - mac-toolbox-gui: in `ui` (the window's `ui` runs again on each pass of
//!   the loop while threads are running, and about four times a second when
//!   none is, which is when a thread's last result is read; `ui.ticked()`
//!   stays the program's own timer);
//! - a loop of the program's own: before each `wait_next_event`, sleeping
//!   [`sleep_ticks`] ticks.
//!
//! The framework's loops make that prompt: while a thread the program made
//! is running ([`threads_running`]), they sleep in `WaitNextEvent` at most
//! [`THREAD_SLEEP_TICKS`], so a result sent by a worker is seen within about
//! a tick, and std's I/O from the threads (which the C library has the main
//! thread do) keeps flowing. With no thread running they sleep as long as
//! before. A worker may call [`wake`] after sending, which makes the loop's
//! next sleep 0; it is optional.
//!
//! **How the main thread is told apart:** by the stack. The main thread runs
//! on the application's stack, from `CurStackBase` down to `ApplLimit`
//! (the C library's start-up sizes it); every other thread has a stack of
//! its own elsewhere (a task's from Multiprocessing Services, a cooperative
//! thread's from the heap). The bounds are read once, by a static
//! constructor that runs before `main` on the main thread; the check is then
//! two loads and two comparisons. A/UX has no threads here: everything is the
//! main thread.

/// A field that makes the type holding it neither `Send` nor `Sync`: the
/// types through which the Toolbox is reached carry one, so that the compiler
/// keeps them on the main thread (``MainThreadOnly` cannot be sent between
/// threads safely``). It is zero-sized and changes nothing else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MainThreadOnly;

impl !Send for MainThreadOnly {}
impl !Sync for MainThreadOnly {}

/// Proof that the caller runs on the main thread: it can be had only there
/// ([`MainThread::get`], [`MainThread::expect`]), and it can be copied but not
/// sent to another thread. APIs that must run on the main thread may take it
/// as an argument.
#[derive(Clone, Copy, Debug)]
pub struct MainThread {
    _not_send: MainThreadOnly,
}

impl MainThread {
    /// The token, when the caller is the main thread.
    #[inline]
    pub fn get() -> Option<MainThread> {
        if is_current() {
            Some(MainThread { _not_send: MainThreadOnly })
        } else {
            None
        }
    }

    /// The token; panics when the caller is not the main thread.
    #[track_caller]
    #[inline]
    pub fn expect() -> MainThread {
        assert_main("MainThread::expect");
        MainThread { _not_send: MainThreadOnly }
    }
}

/// True when the caller is the program's main thread, the one that may call
/// the Toolbox. Always true without std (there are no other threads) and on
/// A/UX.
#[inline]
pub fn is_current() -> bool {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    {
        bounds::on_main_stack()
    }
    #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
    {
        true
    }
}

/// The check at the start of each Toolbox entry point that takes no value
/// which already proves the thread (see the module). Nothing without std.
#[doc(hidden)]
#[inline(always)]
#[cfg_attr(feature = "std", track_caller)]
pub fn assert_main(what: &'static str) {
    #[cfg(feature = "std")]
    if !is_current() {
        not_main(what)
    }
    #[cfg(not(feature = "std"))]
    let _ = what;
}

// Only with std: without it nothing refers to it, and its message would
// still be kept in a program that is not linked with LTO.
#[cfg(feature = "std")]
#[cold]
#[inline(never)]
#[track_caller]
fn not_main(what: &'static str) -> ! {
    panic!(
        "{what} called off the main thread: only the main thread may call the Toolbox \
         (send it what to do through a std::sync::mpsc channel)"
    )
}

#[cfg(all(feature = "std", not(target_os = "aux")))]
mod bounds {
    use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    static LO: AtomicUsize = AtomicUsize::new(0);
    static HI: AtomicUsize = AtomicUsize::new(0);

    /// The main stack's bounds, read on the main thread before `main` (the
    /// panic hook's static constructor calls this; see `panic_alert`).
    pub(crate) fn record() {
        let (lo, hi) = unsafe {
            (crate::sys::LMGetApplLimit() as usize, crate::sys::LMGetCurStackBase() as usize)
        };
        if lo != 0 && hi > lo {
            LO.store(lo, Relaxed);
            HI.store(hi, Relaxed);
        }
    }

    #[inline(always)]
    pub(crate) fn on_main_stack() -> bool {
        let hi = HI.load(Relaxed);
        // Not recorded (a program without the constructor): no threads known.
        if hi == 0 {
            return true;
        }
        let here = 0u8;
        let sp = core::hint::black_box(&here) as *const u8 as usize;
        sp <= hi && sp >= LO.load(Relaxed)
    }
}

#[cfg(all(feature = "std", not(target_os = "aux")))]
pub(crate) use bounds::record as record_main_stack;

// ---------------------------------------------------------------------------
// The event loop's sleep while threads run, and the optional wake
// ---------------------------------------------------------------------------

/// How long the framework's event loops sleep in `WaitNextEvent`, at most,
/// while a thread the program made is running: one tick (a sixtieth of a
/// second). Measured on Mac OS 9.2.1 in QEMU (PowerPC, preemptive threads),
/// with a worker that counts flat out and another that sends a result every
/// 137 ms, each sleep 4 s, two runs: a result is read by the main thread on
/// average 6 ms after it is sent (22 ms at most) when the loop sleeps 1 tick,
/// 13 ms with 2 ticks, 60 ms with 8 and 200 ms (up to 0.5 s) with 30; with 0
/// ticks, 0.2 ms. The counting worker's speed is the same with a sleep of 0,
/// 1 or 30 ticks and with the main thread blocked (within 1 %, the noise of
/// the measurement): on a Mac with one processor the main thread's extra
/// passes cost the workers next to nothing. One tick rather than 0 keeps the
/// rest of the system (other applications, the Finder) its time.
pub const THREAD_SLEEP_TICKS: u32 = 1;

/// How many threads the program made (with `std::thread`) are running, as
/// the C library counts them; the main thread is not counted. `None` when the
/// C library is one that does not say (built before it had
/// `__mac_threads_running`). Without std: always `Some(0)`.
#[inline]
pub fn threads_running() -> Option<usize> {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    {
        let n = __mac_threads_running();
        if n < 0 {
            None
        } else {
            Some(n as usize)
        }
    }
    #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
    {
        Some(0)
    }
}

/// The sleep for `WaitNextEvent` in an event loop that would otherwise
/// sleep `idle` ticks: 0 once after a [`wake`], [`THREAD_SLEEP_TICKS`] (or
/// `idle` if that is shorter) while a thread is running, `idle` when none is
/// (or the C library cannot say). A program with a loop of its own calls it
/// for each `wait_next_event`, after it has emptied its channels; the call
/// uses the wake up, so the loop sleeps again once it has looked.
#[inline]
pub fn sleep_ticks(idle: u32) -> u32 {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    {
        if waking::take() {
            return 0;
        }
        match threads_running() {
            Some(n) if n > 0 => idle.min(THREAD_SLEEP_TICKS),
            _ => idle,
        }
    }
    #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
    {
        idle
    }
}

/// [`sleep_ticks`] for the framework's own loops, which leaves the wake for
/// their [`take_wake`] after `WaitNextEvent`.
#[doc(hidden)]
#[inline]
pub fn loop_sleep_ticks(idle: u32) -> u32 {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    {
        if waking::pending() {
            return 0;
        }
        match threads_running() {
            Some(n) if n > 0 => idle.min(THREAD_SLEEP_TICKS),
            _ => idle,
        }
    }
    #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
    {
        idle
    }
}

/// Have the event loop look at once, instead of at the end of its current
/// sleep: a worker may call it after sending something to the main thread.
/// It is optional and safe on any thread, the main one included, and on
/// every system.
///
/// It marks the wake: the loop's next sleep is then 0, and mac-toolbox-gui
/// runs `ui`. With cooperative threads (68k, PowerPC without
/// Multiprocessing Services) the main thread sees the mark as soon as the
/// worker waits. From a preemptive task on Mac OS 9 it also ends the
/// `WaitNextEvent` the main thread sleeps in, the way the C library wakes it
/// for the calls it makes for its tasks (`__mac_mp_wake_main`: a small task
/// of the library's own calls `WakeUpProcess`, where the system lets a task;
/// one call per turn of the main thread). Where that cannot be done the loop
/// sees the mark at the end of its sleep, which is at most
/// [`THREAD_SLEEP_TICKS`] while the worker runs.
/// Measured with `examples/threads_window.rs` (20 results each way, send to
/// drawn): on a Quadra 800 (Mac OS 7.6.1) 17 to 20 ms on average without the
/// call and 3 to 6 ms with it. Without std it does nothing.
#[inline]
pub fn wake() {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    waking::wake();
}

/// For the framework's loops: true once after a [`wake`]. A program's own
/// loop has no need of it ([`sleep_ticks`] takes it).
#[doc(hidden)]
#[inline]
pub fn take_wake() -> bool {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    {
        waking::take()
    }
    #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
    {
        false
    }
}

/// The C library's count of running threads (clang-retro-mac-sdk, thread.c).
/// This weak definition, "I do not know", is what a program gets with a C
/// library that does not have it yet, or when nothing in the program makes a
/// thread (then the C library's thread code is not linked, and there is no
/// thread to count): the C library's own definition replaces it when it is
/// linked (a strong definition replaces a weak one, in both linkers of the
/// SDK).
#[cfg(all(feature = "std", not(target_os = "aux")))]
#[doc(hidden)]
#[no_mangle]
#[linkage = "weak"]
pub extern "C" fn __mac_threads_running() -> i32 {
    -1
}

/// The C library's thread mode (thread.c): 2 for preemptive MP tasks. Weak
/// default (-1) as for `__mac_threads_running`.
#[cfg(all(feature = "std", not(target_os = "aux")))]
#[doc(hidden)]
#[no_mangle]
#[linkage = "weak"]
pub extern "C" fn __mac_thread_mode() -> i32 {
    -1
}

/// The C library's way for a preemptive task to end the main thread's
/// `WaitNextEvent` (mp.c); it does nothing on any other thread. Weak default
/// (nothing: no such tasks) as for `__mac_threads_running`.
#[cfg(all(feature = "std", not(target_os = "aux")))]
#[doc(hidden)]
#[no_mangle]
#[linkage = "weak"]
pub extern "C" fn __mac_mp_wake_main() {}

#[cfg(all(feature = "std", not(target_os = "aux")))]
mod waking {
    use core::sync::atomic::{AtomicBool, Ordering::SeqCst};

    /// A wake was asked for and the loop has not seen it yet.
    static PENDING: AtomicBool = AtomicBool::new(false);

    pub(super) fn wake() {
        PENDING.store(true, SeqCst);
        super::__mac_mp_wake_main();
    }

    #[inline]
    pub(super) fn pending() -> bool {
        PENDING.load(SeqCst)
    }

    #[inline]
    pub(super) fn take() -> bool {
        // A load and a store, not a swap: the 68000 has no atomic exchange. A
        // wake that comes between the two is seen a pass later.
        if PENDING.load(SeqCst) {
            PENDING.store(false, SeqCst);
            true
        } else {
            false
        }
    }
}

/// Has the framework's modal dialogs and alerts call `pass` on their null
/// events from now on (feature `aio`): mac-toolbox-async gives its pass here
/// when the program starts its first task, so that tasks go on while a
/// dialog waits. Main thread.
#[cfg(feature = "aio")]
#[doc(hidden)]
pub fn set_modal_pass(pass: fn()) {
    modal::PASS.store(pass as *mut (), core::sync::atomic::Ordering::Relaxed);
}

/// The turn a filter of a modal dialog gives the rest of the program on a null
/// event, or on an update event for another window: the threads' (std), then
/// a pass of the tasks ([`set_modal_pass`]). A task may draw, and may wait for
/// a dialog of its own, before this returns; a window it leaves in front of
/// the dialog takes the dialog's events (Mac OS 9: the keys do nothing;
/// System 7.5.3: system error 25).
#[doc(hidden)]
#[inline]
pub fn modal_turn() {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    {
        crate::console::mark_seen();
        std::thread::yield_now();
    }
    #[cfg(any(feature = "aio", all(feature = "std", not(target_os = "aux"))))]
    if let Some(pass) = modal::pass() {
        pass();
    }
}

/// The filter the framework's modal dialogs and alerts give the Dialog
/// Manager (`ModalDialog`, `Alert`): none (null, the Dialog Manager's own
/// handling) while no thread the program made is running and it has started
/// no async task. Else a filter that keeps the threads going on each null
/// event (std's I/O from the threads, which the C library has the main
/// thread do, and the cooperative threads of a 68k), runs a pass of the
/// tasks ([`set_modal_pass`]), and presses the default item for Return and
/// Enter, as the Dialog Manager does without a filter. With `ticks` (mac-toolbox-gui's
/// modal windows) a null event after a [`wake`], while threads run, or just
/// after the last of them ended, also ends `ModalDialog` with item 0, so that
/// the dialog's `ui` runs and reads what they sent.
///
/// While the filter is in use, Escape and Command-period do not press an
/// alert's cancel button, as Mac OS 9 has them do without a filter (System
/// 7.5.3 does not). `StdFilterProc` is no replacement: it presses only the
/// items set with `SetDialogDefaultItem` and `SetDialogCancelItem`, so in a
/// dialog without them Return would do nothing.
#[cfg(any(feature = "aio", all(feature = "std", not(target_os = "aux"))))]
#[doc(hidden)]
pub fn modal_filter(ticks: bool) -> crate::sys::ModalFilterUPP {
    modal::filter(ticks)
}

/// Runs `show`, in whose alerts and dialogs Escape and Command-period press the
/// item `cancel`. (Those of `DialogBox::wait_for_item_or_key` have it already.)
#[cfg(any(feature = "aio", all(feature = "std", not(target_os = "aux"))))]
#[inline]
pub fn with_cancel_item<R>(cancel: i16, show: impl FnOnce() -> R) -> R {
    use core::sync::atomic::Ordering::Relaxed;
    assert_main("main_thread::with_cancel_item");
    struct Back(i16);
    impl Drop for Back {
        fn drop(&mut self) {
            modal::CANCEL.store(self.0, Relaxed);
        }
    }
    // Loads and stores: only the main thread has dialogs.
    let _back = Back(modal::CANCEL.load(Relaxed));
    modal::CANCEL.store(cancel, Relaxed);
    show()
}

/// Neither threads nor tasks: the Dialog Manager's own handling.
#[cfg(not(any(feature = "aio", all(feature = "std", not(target_os = "aux")))))]
#[doc(hidden)]
#[inline(always)]
pub fn modal_filter(_ticks: bool) -> crate::sys::ModalFilterUPP {
    core::ptr::null_mut()
}

#[cfg(any(feature = "aio", all(feature = "std", not(target_os = "aux"))))]
mod modal {
    use crate::sys;
    use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering::Relaxed};

    static UPP: AtomicPtr<sys::RoutineDescriptor> = AtomicPtr::new(core::ptr::null_mut());
    /// See `set_modal_pass`: a `fn()`, or null.
    #[cfg(feature = "aio")]
    pub(super) static PASS: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());

    /// The tasks' pass, if the program has any.
    #[inline]
    pub(super) fn pass() -> Option<fn()> {
        #[cfg(feature = "aio")]
        {
            let p = PASS.load(Relaxed);
            if !p.is_null() {
                // SAFETY: only `set_modal_pass` stores there, a `fn()`.
                return Some(unsafe { core::mem::transmute::<*mut (), fn()>(p) });
            }
        }
        None
    }

    /// The item that Escape and Command-period press; 0: none.
    pub(super) static CANCEL: core::sync::atomic::AtomicI16 = core::sync::atomic::AtomicI16::new(0);

    static TICKS: AtomicBool = AtomicBool::new(false);
    /// Threads were running at the filter's last pass, so one pass more is
    /// due when they have ended (the main thread's only).
    static WERE_RUNNING: AtomicBool = AtomicBool::new(false);
    /// The tick of the filter's last pass (the main thread's only).
    static LAST_PASS: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

    unsafe extern "pascal" fn filter_proc(
        dialog: sys::DialogPtr,
        event: *mut sys::EventRecord,
        item: *mut i16,
    ) -> sys::Boolean {
        let what = unsafe { (*event).what };
        // An update event for another window of the program (the console's,
        // or one behind the dialog) comes again and again while the dialog is
        // up, because nothing draws that window, and no null event comes
        // meanwhile: it is the threads' turn as well.
        let turn = what == 0 || (what == 6 && unsafe { (*event).message } as usize != dialog as usize);
        if turn {
            super::modal_turn();
            unsafe { super::tell_behind(dialog as sys::WindowRef, event) };
            let running = super::threads_running().is_some_and(|n| n > 0);
            if !TICKS.load(Relaxed) {
                WERE_RUNNING.store(running, Relaxed);
                return 0;
            }
            // A pass of the dialog's `ui`: at once after a `wake`; once a tick
            // while threads run (`ModalDialog` asks for events without a
            // pause); and one pass more after the last thread has ended, for
            // what it sent just before.
            let due = running || WERE_RUNNING.load(Relaxed);
            let tick = unsafe { sys::TickCount() };
            if super::take_wake() || (due && tick != LAST_PASS.load(Relaxed)) {
                LAST_PASS.store(tick, Relaxed);
                WERE_RUNNING.store(running, Relaxed);
                unsafe { *item = 0 };
                return 1;
            }
            WERE_RUNNING.store(due, Relaxed);
            return 0;
        }
        match what {
            8 => {
                unsafe { super::tell_behind(dialog as sys::WindowRef, event) };
                0
            }
            3 => {
                // keyDown: Return and Enter press the default item.
                let character = unsafe { (*event).message } as u8;
                if character == 13 || character == 3 {
                    unsafe { *item = (*(dialog as sys::DialogPeek)).aDefItem };
                    return 1;
                }
                let command = unsafe { (*event).modifiers } as u16 & 0x100 != 0;
                let cancel = CANCEL.load(Relaxed);
                if cancel != 0 && (character == 27 || (character == b'.' && command)) {
                    unsafe { *item = cancel };
                    return 1;
                }
                0
            }
            _ => 0,
        }
    }

    pub(super) fn filter(ticks: bool) -> sys::ModalFilterUPP {
        // Also for the pass after the last thread ended, and after a `wake`.
        let running = super::threads_running().is_some_and(|n| n > 0);
        #[cfg(all(feature = "std", not(target_os = "aux")))]
        let running = running || super::waking::pending();
        if !(running || WERE_RUNNING.load(Relaxed) || pass().is_some() || super::behind::is_set() || CANCEL.load(Relaxed) != 0) {
            return core::ptr::null_mut();
        }
        TICKS.store(ticks, Relaxed);
        let mut upp = UPP.load(Relaxed);
        if upp.is_null() {
            upp = unsafe { sys::NewModalFilterUPP(Some(filter_proc)) };
            UPP.store(upp, Relaxed);
        }
        upp
    }
}

/// Hands events of a modal dialog on to the program behind it (at the end:
/// see the crate's note on panic locations).
#[cfg(any(feature = "aio", all(feature = "std", not(target_os = "aux"))))]
mod behind {
    use crate::events::{Event, EventRecord};
    use crate::sys;
    use core::ptr;
    use core::sync::atomic::{AtomicPtr, Ordering::Relaxed};

    type Behind<'a> = &'a mut dyn FnMut(Event);

    /// What to call: a pointer to a [`Behind`] in the frame of the innermost
    /// `with_behind`; null while there is none, and while it runs.
    static BEHIND: AtomicPtr<()> = AtomicPtr::new(ptr::null_mut());

    /// Puts the one before back, also when something panics.
    struct Restore(*mut ());

    impl Drop for Restore {
        fn drop(&mut self) {
            BEHIND.store(self.0, Relaxed);
        }
    }

    pub fn with_behind<R>(behind: &mut dyn FnMut(Event), dialogs: impl FnOnce() -> R) -> R {
        super::assert_main("main_thread::with_behind");
        let mut behind: Behind = behind;
        let _restore = Restore(BEHIND.swap((&raw mut behind).cast(), Relaxed));
        dialogs()
    }

    #[inline]
    pub(super) fn is_set() -> bool {
        !BEHIND.load(Relaxed).is_null()
    }

    /// # Safety
    /// `event` is valid. Only from what a dialog on the main thread calls.
    pub(super) unsafe fn tell(window: sys::WindowRef, event: *const sys::EventRecord) {
        let event = unsafe { event.read() };
        let news = match event.what {
            0 => Event::Null,
            // Updates and activations of the windows behind.
            6 | 8 if event.message as usize != window as usize => {
                let mut record = EventRecord::new();
                unsafe { record.as_mut_ptr().write(event) };
                record.parse()
            }
            _ => return,
        };
        let restore = Restore(BEHIND.swap(ptr::null_mut(), Relaxed));
        if restore.0.is_null() {
            return;
        }
        // SAFETY: the pointer is into the frame of a `with_behind` that is
        // still running, and nobody else has it while it is out of `BEHIND`.
        // The port goes back only if its window is still there.
        unsafe {
            let mut port: sys::GrafPtr = ptr::null_mut();
            sys::GetPort(&mut port);
            let was_window = crate::windows::is_open(port as sys::WindowRef);
            (*restore.0.cast::<Behind>())(news);
            if !was_window || crate::windows::is_open(port as sys::WindowRef) {
                sys::SetPort(port);
            } else if !window.is_null() {
                sys::SetPort(window as sys::GrafPtr);
            }
        }
    }
}

/// Runs `dialogs`, which shows modal dialogs or alerts, with the program going
/// on behind them: `behind` is given the events of the program's other
/// windows (updates and activations), and `Event::Null` between events.
///
/// ```rust,ignore
/// let answer = with_behind(&mut |event| app.behind_a_dialog(event), || {
///     dialog.wait_for_item_or_key(OK, Some(CANCEL))
/// });
/// ```
///
/// An update has to be answered (`begin_update`, draw, `end_update`): it
/// comes again until then, and no null event does. A dialog that `behind`
/// itself shows has nothing behind it. For programs with threads (std) or
/// async tasks, which have something to go on with.
#[cfg(any(feature = "aio", all(feature = "std", not(target_os = "aux"))))]
#[inline]
pub fn with_behind<R>(behind: &mut dyn FnMut(crate::events::Event), dialogs: impl FnOnce() -> R) -> R {
    behind::with_behind(behind, dialogs)
}

/// Gives `with_behind`'s closure an event that a dialog's filter was given.
///
/// # Safety
///
/// `event` is valid. Only from what the dialog `window` calls while it waits.
#[doc(hidden)]
#[inline(always)]
pub unsafe fn tell_behind(window: crate::sys::WindowRef, event: *const crate::sys::EventRecord) {
    #[cfg(any(feature = "aio", all(feature = "std", not(target_os = "aux"))))]
    if behind::is_set() {
        unsafe { behind::tell(window, event) };
    }
    #[cfg(not(any(feature = "aio", all(feature = "std", not(target_os = "aux")))))]
    let _ = (window, event);
}
