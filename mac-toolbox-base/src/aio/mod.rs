//! `aio`: futures over the Mac's own asynchronous calls (feature `aio`).
//!
//! This is the half of `mac-toolbox-async` that touches the system: the
//! interrupt-level code, the reactor and the I/O sources. Programs use it
//! through `mac_toolbox_async` (re-exported as `fs`, `net`, `serial`), whose
//! executor calls [`turn`] on every pass.
//!
//! A File Manager, Device Manager or MacTCP call made asynchronously returns
//! at once; when it ends the system calls the parameter block's completion
//! routine at interrupt level. Here every such call is an *operation* (see
//! `op`): a nonrelocatable block with a header and the parameter block, and a
//! data buffer of its own. The completion routine writes only into the
//! header, sets [`irq::PENDING`] and calls `WakeUpProcess` (interrupt safe,
//! Technote 1104). Everything else happens on the main thread in [`turn`].
//! Open Transport is used in its synchronous, nonblocking mode with a
//! notifier (readiness): nothing is in flight between two polls.
//!
//! | Code | Level | May do |
//! |---|---|---|
//! | futures, `turn`, `Drop`s | main thread | anything, the Toolbox included |
//! | completion routines, the Time Manager task, the OT notifier | interrupt (deferred with VM) | stores through `IrqFlag`, `Ticks`, `WakeUpProcess` |
//!
//! **Drop safety.** An operation's block, its buffer and any buffer it owns
//! are freed only after its completion routine has run. A future dropped
//! while its call is in flight leaves the operation to the reactor, which
//! frees it after the completion ([`Stats::reaped`]). What dropping does to
//! the call itself depends on the source (see each module): a file write
//! still happens, a serial read is ended with `KillIO`, a MacTCP read stays
//! with the stream.
//!
//! **Exit.** [`shutdown`] is an exit hook (`processes::at_exit`): it ends the
//! network streams and serial reads, takes the Time Manager task out, and
//! waits for the calls still in flight, so nothing completes into a heap
//! that has gone.

mod cell;
mod op;

pub mod clock;
pub mod coop;
pub mod fs;
pub mod io;
pub mod irq;
pub mod net;
pub mod serial;
pub mod tm;

pub use cell::MainCell;
pub use op::{in_flight, stats, Stats};

use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// 0: not started; 1: started; 2: shut down.
static STATE: AtomicU8 = AtomicU8::new(0);
static HOOKED: AtomicU8 = AtomicU8::new(0);

/// What the network and serial sources add to the reactor, set when a
/// program first uses them, so a program that does not is linked without
/// them (Open Transport's 68k glue alone is several KB).
#[derive(Clone, Copy)]
pub(crate) struct Hooks {
    /// Wakes the futures of endpoints that had events.
    pub net_turn: Option<fn()>,
    /// Futures waiting for endpoint events.
    pub net_waiting: Option<fn() -> u32>,
    /// Ends the streams at exit.
    pub net_shutdown: Option<fn()>,
    /// Ends the serial requests at exit.
    pub serial_shutdown: Option<fn()>,
    /// Closes the files still open, after the drain.
    pub fs_shutdown: Option<fn()>,
}

pub(crate) static HOOKS: MainCell<Hooks> =
    MainCell::new(Hooks { net_turn: None, net_waiting: None, net_shutdown: None, serial_shutdown: None, fs_shutdown: None });

fn hooks() -> Hooks {
    HOOKS.with(|h| *h)
}

/// Starts the layer (main thread; every entry point calls it): finds the
/// process to wake, fills the operation pool (not on a 64K ROM, whose heap is
/// small) and registers [`shutdown`] as an exit hook.
pub fn init() {
    if STATE.load(Relaxed) != 0 {
        return;
    }
    crate::main_thread::assert_main("aio::init");
    STATE.store(1, Relaxed);
    irq::init();
    #[cfg(target_arch = "m68k")]
    let pool = if crate::compat::is_64k_rom() { 0 } else { 4 };
    #[cfg(not(target_arch = "m68k"))]
    let pool = 4;
    op::fill_pool(pool);
    ensure_exit_hook();
}

/// [`shutdown`] has run: no new call is started.
pub(crate) fn shut_down() -> bool {
    STATE.load(Relaxed) == 2
}

pub(crate) fn ensure_exit_hook() {
    if HOOKED.load(Relaxed) == 0 {
        HOOKED.store(1, Relaxed);
        crate::processes::at_exit_runtime(shutdown);
    }
}

/// The main thread's turn of the reactor: when something happened since the
/// last turn ([`irq::PENDING`]), wakes the futures whose calls have ended,
/// frees the operations dropped in flight whose calls have ended, and wakes
/// the futures waiting on an Open Transport endpoint that had an event.
/// Gives `true` when it looked. Cheap (one flag test) when nothing happened.
pub fn turn() -> bool {
    if !irq::PENDING.take() {
        return false;
    }
    op::turn_ops();
    if let Some(f) = hooks().net_turn {
        f();
    }
    true
}

/// How long an event loop may sleep (ticks, at most `max`) as far as the
/// calls in flight are concerned: a tick when a call is in flight and nothing
/// can end the sleep early (no `WakeUpProcess`: System 6 and earlier), else
/// 30 ticks while calls are in flight or Open Transport waits (a bound on a
/// wake-up lost between the last look and the sleep).
pub fn sleep_cap(max: u32) -> u32 {
    if irq::PENDING.get() {
        return 0;
    }
    if STATE.load(Relaxed) != 1 {
        return max;
    }
    let busy = op::in_flight() > 0 || hooks().net_waiting.map_or(0, |f| f()) > 0;
    if !busy {
        max
    } else if irq::wakes_process() {
        max.min(30)
    } else {
        max.min(1)
    }
}

/// Ends the asynchronous calls before the program goes: MacTCP streams are
/// aborted and released, Open Transport endpoints closed, serial reads ended
/// with `KillIO`, the Time Manager task taken out; then the calls still in
/// flight are waited for (file calls without a bound, the others for 10 s),
/// and the files that `fs::File`s still hold open are closed.
/// An exit hook; programs need not call it. Main thread.
pub fn shutdown() {
    if STATE.load(Relaxed) != 1 {
        tm::disarm();
        return;
    }
    STATE.store(2, Relaxed);
    let h = hooks();
    if let Some(f) = h.net_shutdown {
        f();
    }
    if let Some(f) = h.serial_shutdown {
        f();
    }
    tm::disarm();
    let left = op::drain(600);
    SHUTDOWN_LEFT.store(left as u8, Relaxed);
    if let Some(f) = h.fs_shutdown {
        f();
    }
}

static SHUTDOWN_LEFT: AtomicU8 = AtomicU8::new(0);

/// After [`shutdown`]: calls that were still in flight when it gave up (only
/// device calls, after their abort and 10 s). For tests.
#[doc(hidden)]
pub fn __shutdown_left() -> u8 {
    SHUTDOWN_LEFT.load(Relaxed)
}
