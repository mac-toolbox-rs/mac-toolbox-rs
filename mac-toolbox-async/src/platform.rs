//! What the executor needs from the system. On a Mac: mac-toolbox-base's
//! `aio` layer (the reactor, the clock, the Time Manager task, the idle
//! wait). On the host (tests): a fake clock that idle waits move on.

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod mac {
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use mac_toolbox_base::aio;
    use mac_toolbox_sys as sys;

    pub(crate) use aio::irq::IrqFlag as Flag;
    pub(crate) use aio::MainCell;

    pub(crate) fn init() {
        aio::init();
    }

    /// `init` when on the main thread. With std the clock needs no `init`,
    /// so a std thread may read it.
    #[inline]
    pub(crate) fn init_for_clock() {
        #[cfg(feature = "std")]
        if !mac_toolbox_base::main_thread::is_current() {
            return;
        }
        aio::init();
    }

    #[inline]
    pub(crate) fn pending() -> &'static Flag {
        &aio::irq::PENDING
    }

    /// The reactor's turn: takes PENDING, then wakes the futures whose calls
    /// have ended and those of Open Transport endpoints with events.
    #[inline]
    pub(crate) fn turn_io() {
        aio::turn();
    }

    #[inline]
    pub(crate) fn now_ms() -> u32 {
        aio::clock::now_ms()
    }

    pub(crate) fn timer_available() -> bool {
        aio::tm::available()
    }

    pub(crate) fn timer_installed() -> bool {
        aio::tm::installed()
    }

    pub(crate) fn timer_arm(ms: u32) {
        aio::tm::arm(ms)
    }

    pub(crate) fn timer_disarm() {
        aio::tm::disarm()
    }

    pub(crate) fn timer_take_fired() -> bool {
        aio::tm::take_fired()
    }

    pub(crate) fn io_sleep_cap(max: u32) -> u32 {
        aio::sleep_cap(max)
    }

    #[inline]
    pub(crate) fn coop_reset() {
        aio::coop::reset()
    }

    /// Takes a unit of the cooperative budget: false when the caller must
    /// yield once.
    #[inline]
    pub(crate) fn coop_consume() -> bool {
        aio::coop::consume()
    }

    /// True on the main thread (always without std).
    #[inline]
    pub(crate) fn is_main() -> bool {
        #[cfg(feature = "std")]
        return mac_toolbox_base::main_thread::is_current();
        #[cfg(not(feature = "std"))]
        true
    }

    /// The first task was spawned: the framework's modal dialogs and alerts
    /// run passes from now on (`main_thread::set_modal_pass`).
    #[cfg(feature = "alloc")]
    pub(crate) fn tasks_started() {
        mac_toolbox_base::main_thread::set_modal_pass(modal_pass);
    }

    #[cfg(feature = "alloc")]
    fn modal_pass() {
        crate::runtime::poll();
    }

    /// What std's threads are here: 2 preemptive tasks (Multiprocessing
    /// Services), 1 cooperative threads, 0 none.
    #[cfg(feature = "std")]
    pub(crate) fn thread_mode() -> u8 {
        #[cfg(not(target_os = "aux"))]
        return match mac_toolbox_base::main_thread::__mac_thread_mode() {
            0 => 0,
            2 => 2,
            _ => 1,
        };
        #[cfg(target_os = "aux")]
        0
    }

    /// A pool thread starts (on a Mac `is_main` knows it by its stack).
    #[cfg(feature = "std")]
    pub(crate) fn enter_worker() {}

    /// Ends the main thread's idle wait from another thread (safe from an
    /// MP task).
    #[inline]
    pub(crate) fn wake_main() {
        #[cfg(feature = "std")]
        mac_toolbox_base::main_thread::wake();
    }

    pub(crate) fn shutdown_io() {
        aio::shutdown();
    }

    /// A nested pass (`depth` passes already under way) wants `need` bytes
    /// of stack below it: on 68k, with less left, a panic that says so (on
    /// a full heap the stack would run into it: system error 28, or heap
    /// blocks overwritten unseen).
    #[inline]
    pub(crate) fn check_nest_stack(depth: u32, need: usize) {
        let _ = depth;
        #[cfg(target_arch = "m68k")]
        if mac_toolbox_base::mem::stack_size() > 0 && mac_toolbox_base::mem::stack_left() < need {
            nest_too_deep();
        }
        #[cfg(not(target_arch = "m68k"))]
        let _ = need;
    }

    #[cfg(target_arch = "m68k")]
    #[cold]
    #[inline(never)]
    fn nest_too_deep() -> ! {
        panic!("aio: block_on (or a pass) nested inside tasks too deep for the stack: under 1.5 KB left (#[mac_main(stack = BYTES)] gives more)")
    }

    /// Counts a wait that took longer than asked (`Stats::max_oversleep`,
    /// `long_oversleeps`).
    pub(crate) fn record_wait(ticks: u32, took: u32) {
        if took > ticks {
            let over = took - ticks;
            if over >= 10 {
                LONG_OVERSLEEPS.store(LONG_OVERSLEEPS.load(Relaxed).wrapping_add(1), Relaxed);
            }
            if over > MAX_OVERSLEEP.load(Relaxed) {
                MAX_OVERSLEEP.store(over, Relaxed);
                MAX_OVERSLEEP_ASKED.store(ticks, Relaxed);
            }
        }
    }

    static HAVE_WNE: AtomicU32 = AtomicU32::new(0);
    pub(crate) static WAITS: AtomicU32 = AtomicU32::new(0);
    pub(crate) static MAX_OVERSLEEP: AtomicU32 = AtomicU32::new(0);
    pub(crate) static MAX_OVERSLEEP_ASKED: AtomicU32 = AtomicU32::new(0);
    pub(crate) static LONG_OVERSLEEPS: AtomicU32 = AtomicU32::new(0);

    fn has_wne() -> bool {
        match HAVE_WNE.load(Relaxed) {
            0 => {
                let w = mac_toolbox_base::compat::has_wait_next_event();
                HAVE_WNE.store(if w { 1 } else { 2 }, Relaxed);
                w
            }
            v => v == 1,
        }
    }

    /// Whether the idle wait sleeps in `WaitNextEvent` (else `SystemTask`).
    pub(crate) fn sleeps_in_wne() -> bool {
        has_wne()
    }

    /// Waits up to `ticks`: `WaitNextEvent` with no event wanted (events
    /// stay in the queue for the program), which a completion's or the Time
    /// Manager task's `WakeUpProcess` ends early; without it (64K ROM, System
    /// 3 to 6 without MultiFinder) one `SystemTask`, and the caller loops.
    pub(crate) fn idle_wait(ticks: u32) {
        // With std: the C library's cooperative threads run only while the
        // main thread yields, and while one runs the sleep is at most a tick.
        #[cfg(feature = "std")]
        let ticks = {
            mac_toolbox_base::events::yield_to_threads();
            let mut t = mac_toolbox_base::main_thread::loop_sleep_ticks(ticks);
            if mac_toolbox_base::main_thread::take_wake() {
                t = 0;
            }
            if mac_toolbox_base::main_thread::threads_running().is_none() {
                t = t.min(mac_toolbox_base::main_thread::THREAD_SLEEP_TICKS);
            }
            t
        };
        if ticks == 0 || pending().get() {
            return;
        }
        WAITS.store(WAITS.load(Relaxed).wrapping_add(1), Relaxed);
        // 68k: a program that has not started the Toolbox (no
        // `init::init_all`) must not call WaitNextEvent or SystemTask
        // (measured: System 7.6.1 on a Quadra 800 stopped with error type 1
        // in `WaitNextEvent` called before `InitWindows`). It waits on the
        // clock instead, ended early by `PENDING`.
        #[cfg(target_arch = "m68k")]
        if !mac_toolbox_base::quickdraw::toolbox_started() {
            // SAFETY: TickCount has no arguments and needs no Toolbox start.
            let start = unsafe { sys::TickCount() };
            while unsafe { sys::TickCount() }.wrapping_sub(start) < ticks && !pending().get() {}
            return;
        }
        if has_wne() {
            let mut event = sys::EventRecord::default();
            // SAFETY: main thread; `event` is a valid record; mask 0 takes no
            // event from the queue. TickCount has no arguments.
            let start = unsafe { sys::TickCount() };
            unsafe { sys::WaitNextEvent(0, &mut event, ticks.min(0x7FFF_FFFF) as i32, core::ptr::null_mut()) };
            // SAFETY: as above.
            let took = unsafe { sys::TickCount() }.wrapping_sub(start);
            record_wait(ticks, took);
        } else {
            // SAFETY: main thread; SystemTask has no arguments.
            unsafe { sys::SystemTask() };
        }
    }
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
pub(crate) use mac::*;

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
mod host {
    //! The host's stand-in: one thread at a time (tests hold a lock), a
    //! clock in milliseconds that only idle waits and tests move.
    use core::cell::{Cell, UnsafeCell};
    use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};

    pub(crate) struct Flag(AtomicBool);
    impl Flag {
        pub const fn new() -> Self {
            Flag(AtomicBool::new(false))
        }
        pub fn set(&self) {
            self.0.store(true, SeqCst)
        }
        pub fn clear(&self) {
            self.0.store(false, SeqCst)
        }
        pub fn get(&self) -> bool {
            self.0.load(SeqCst)
        }
        pub fn take(&self) -> bool {
            self.0.swap(false, SeqCst)
        }
    }

    pub(crate) struct MainCell<T> {
        value: UnsafeCell<T>,
        busy: Cell<bool>,
    }
    // SAFETY: the host tests run one at a time (they hold a lock), so one
    // thread uses these at a time; re-entry is refused below.
    unsafe impl<T> Sync for MainCell<T> {}
    impl<T> MainCell<T> {
        pub const fn new(value: T) -> Self {
            MainCell { value: UnsafeCell::new(value), busy: Cell::new(false) }
        }
        #[track_caller]
        pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
            assert!(!self.busy.replace(true), "re-entered");
            struct Release<'a>(&'a Cell<bool>);
            impl Drop for Release<'_> {
                fn drop(&mut self) {
                    self.0.set(false);
                }
            }
            let _r = Release(&self.busy);
            // SAFETY: one user at a time (above), not re-entered.
            f(unsafe { &mut *self.value.get() })
        }
    }

    static PENDING: Flag = Flag::new();
    pub(crate) static NOW: AtomicU32 = AtomicU32::new(1000);
    pub(crate) static WAITS: AtomicU32 = AtomicU32::new(0);
    pub(crate) static MAX_OVERSLEEP: AtomicU32 = AtomicU32::new(0);
    pub(crate) static MAX_OVERSLEEP_ASKED: AtomicU32 = AtomicU32::new(0);
    pub(crate) static LONG_OVERSLEEPS: AtomicU32 = AtomicU32::new(0);
    /// The armed "Time Manager" deadline (0: none), for tests.
    pub(crate) static ARMED: AtomicU32 = AtomicU32::new(0);
    pub(crate) static USE_TIMER: AtomicBool = AtomicBool::new(true);

    pub(crate) fn init() {}
    pub(crate) fn init_for_clock() {}
    pub(crate) fn pending() -> &'static Flag {
        &PENDING
    }
    pub(crate) fn turn_io() {
        PENDING.clear();
    }
    pub(crate) fn now_ms() -> u32 {
        NOW.load(SeqCst)
    }
    pub(crate) fn timer_available() -> bool {
        USE_TIMER.load(SeqCst)
    }
    pub(crate) fn timer_installed() -> bool {
        ARMED.load(SeqCst) != 0
    }
    pub(crate) fn timer_arm(ms: u32) {
        ARMED.store(now_ms().wrapping_add(ms).max(1), SeqCst)
    }
    pub(crate) fn timer_disarm() {
        ARMED.store(0, SeqCst)
    }
    pub(crate) fn timer_take_fired() -> bool {
        let a = ARMED.load(SeqCst);
        if a != 0 && (now_ms().wrapping_sub(a) as i32) >= 0 {
            ARMED.store(0, SeqCst);
            true
        } else {
            false
        }
    }
    pub(crate) fn io_sleep_cap(max: u32) -> u32 {
        if PENDING.get() {
            0
        } else {
            max
        }
    }
    pub(crate) fn coop_reset() {
        COOP.store(8, SeqCst)
    }
    /// The host's budget: 8 units per task poll (no clock part).
    static COOP: AtomicU32 = AtomicU32::new(8);
    pub(crate) fn coop_consume() -> bool {
        let left = COOP.load(SeqCst);
        if left == 0 {
            COOP.store(8, SeqCst);
            false
        } else {
            COOP.store(left - 1, SeqCst);
            true
        }
    }
    std::thread_local! {
        static WORKER: Cell<bool> = const { Cell::new(false) };
    }
    /// Not a pool thread's: the test's own.
    pub(crate) fn is_main() -> bool {
        !WORKER.get()
    }
    #[cfg(feature = "std")]
    pub(crate) fn enter_worker() {
        WORKER.set(true)
    }
    /// The Mac the tests pretend to run on.
    #[cfg(feature = "std")]
    pub(crate) static MODE: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(2);
    #[cfg(feature = "std")]
    pub(crate) fn thread_mode() -> u8 {
        MODE.load(SeqCst)
    }
    #[cfg(feature = "alloc")]
    pub(crate) fn tasks_started() {}
    pub(crate) fn wake_main() {}
    pub(crate) fn shutdown_io() {}
    pub(crate) fn check_nest_stack(_depth: u32, _need: usize) {}
    pub(crate) fn sleeps_in_wne() -> bool {
        true
    }
    pub(crate) fn record_wait(_ticks: u32, _took: u32) {}
    /// Moves the fake clock on by `ms`.
    pub(crate) fn idle_wait_ms(ms: u32) {
        NOW.fetch_add(ms, SeqCst);
        if timer_take_fired() {
            PENDING.set();
        }
    }
    /// Moves the fake clock on by the sleep (a tick is 50/3 ms).
    pub(crate) fn idle_wait(ticks: u32) {
        if ticks == 0 || PENDING.get() {
            return;
        }
        WAITS.fetch_add(1, SeqCst);
        NOW.fetch_add((ticks * 50).div_ceil(3), SeqCst);
        if timer_take_fired() {
            PENDING.set();
        }
    }
}

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
pub(crate) use host::*;

/// Milliseconds to whole ticks, rounded up.
#[inline]
pub(crate) fn ms_to_ticks(ms: u32) -> u32 {
    let ms = ms.min(0x0100_0000);
    (ms * 3).div_ceil(50)
}
