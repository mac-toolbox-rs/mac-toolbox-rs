//! For event loops: one pass of the runtime, how long to sleep, the end.
//!
//! ```ignore
//! loop {
//!     mac_toolbox_async::runtime::poll();
//!     let sleep = mac_toolbox_async::runtime::sleep_ticks(30);
//!     // WaitNextEvent(everyEvent, &mut ev, sleep, None) ...
//! }
//! ```

use core::sync::atomic::Ordering::Relaxed;

use crate::executor;
use crate::platform;
use crate::timer;

/// One pass: the reactor, the timers, and (with `alloc`) each woken task of
/// [`spawn_local`](crate::spawn_local) once. Gives true if a task was
/// polled. Main thread. Called while a task is being polled (a modal
/// dialog's filter, `block_on` in a task), it polls the other woken tasks;
/// the one whose poll is under way waits for a later pass. Nesting has no
/// fixed limit; on 68k a nested pass with less than 1.5 KB of stack left
/// panics with a message saying so.
pub fn poll() -> bool {
    executor::turn();
    #[cfg(feature = "alloc")]
    {
        let _p = executor::Polling::enter();
        let before = executor::POLLS.load(Relaxed);
        crate::local::poll_ready(&executor::PassClock::start());
        return executor::POLLS.load(Relaxed) != before;
    }
    #[allow(unreachable_code)]
    false
}

/// Whether the program has started a task ([`spawn_local`](crate::spawn_local)):
/// until then an event loop may leave the runtime alone, and a program built
/// with async that starts none never starts it.
#[cfg(feature = "alloc")]
pub fn started() -> bool {
    crate::local::started()
}

/// How long the loop may sleep before the next pass (ticks, at most `max`):
/// 0 when a task is ready, else until the next timer, and less while calls
/// are in flight on a system without `WakeUpProcess`.
pub fn sleep_ticks(max: u32) -> u32 {
    platform::init();
    executor::sleep_ticks(max)
}

/// Waits up to `ticks` as the executors do (`WaitNextEvent` with no event
/// wanted, or `SystemTask`), ended early by a completion where the system
/// can. For loops of programs without an event loop of their own.
pub fn idle_wait(ticks: u32) {
    platform::idle_wait(ticks)
}

/// For event loops that wait themselves (`WaitNextEvent` with their own
/// mask): a wait that asked for `asked` ticks took `took`. Counted in
/// [`Stats`] (`waits`, `max_oversleep`, `long_oversleeps`) as the runtime's
/// own waits are, so a program can see the system oversleeping.
pub fn note_wait(asked: u32, took: u32) {
    platform::WAITS.store(platform::WAITS.load(Relaxed).wrapping_add(1), Relaxed);
    platform::record_wait(asked, took);
}

/// The end of the program's asynchronous work: every task of
/// `spawn_local` is dropped, the Time Manager task taken out, network
/// streams and serial reads ended, and the calls still in flight waited for
/// (see `mac_toolbox_base::aio::shutdown`, also an exit hook).
pub fn shutdown() {
    #[cfg(feature = "alloc")]
    crate::local::shutdown();
    timer::shutdown();
    platform::shutdown_io();
}

/// Counters, for tests and measurements.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    /// Passes of the runtime (reactor turns).
    pub passes: u32,
    /// Task polls.
    pub polls: u32,
    /// Passes that stopped polling at the 2-tick budget.
    pub budget_stops: u32,
    /// Idle waits (`WaitNextEvent` or `SystemTask`).
    pub waits: u32,
    /// The longest `WaitNextEvent` beyond the sleep asked for (ticks), and
    /// what that one asked for.
    pub max_oversleep: u32,
    pub max_oversleep_asked: u32,
    /// Waits that took 10 ticks or more longer than asked.
    pub long_oversleeps: u32,
    /// Timers queued now.
    pub timers: u32,
    /// Waker slots in use.
    pub slots: u32,
    /// The Time Manager is used for timers (else the clock is polled).
    pub time_manager: bool,
    /// The idle wait sleeps in `WaitNextEvent` (else `SystemTask`).
    pub wait_next_event: bool,
    /// The Time Manager task is installed now (after `shutdown`: false).
    pub time_manager_task: bool,
    /// The I/O layer's counters.
    #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
    pub io: mac_toolbox_base::aio::Stats,
    /// A completion can end the idle wait (`WakeUpProcess`).
    pub wakes_process: bool,
}

/// After [`shutdown`]: the calls it gave up waiting for (device calls
/// that did not end within 10 s of their abort). For tests.
pub fn shutdown_left() -> u32 {
    #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
    return mac_toolbox_base::aio::__shutdown_left() as u32;
    #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
    0
}

pub fn stats() -> Stats {
    platform::init();
    Stats {
        passes: executor::PASSES.load(Relaxed),
        polls: executor::POLLS.load(Relaxed),
        budget_stops: executor::BUDGET_STOPS.load(Relaxed),
        waits: platform::WAITS.load(Relaxed),
        max_oversleep: platform::MAX_OVERSLEEP.load(Relaxed),
        max_oversleep_asked: platform::MAX_OVERSLEEP_ASKED.load(Relaxed),
        long_oversleeps: platform::LONG_OVERSLEEPS.load(Relaxed),
        timers: timer::count(),
        slots: crate::waker::used(),
        time_manager: platform::timer_available(),
        wait_next_event: platform::sleeps_in_wne(),
        time_manager_task: platform::timer_installed(),
        #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
        io: mac_toolbox_base::aio::stats(),
        #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
        wakes_process: mac_toolbox_base::aio::irq::wakes_process(),
        #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
        wakes_process: false,
    }
}

/// The development computer's fake clock: moves it on by `ms` (for the
/// scripts of mac-toolbox-gui's pretend Toolbox and other host tests).
#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
#[doc(hidden)]
pub fn __host_advance_ms(ms: u32) {
    platform::idle_wait_ms(ms)
}
