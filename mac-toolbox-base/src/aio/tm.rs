//! One Time Manager task for the whole program, primed by the timer queue
//! (mac-toolbox-async) for its earliest deadline.
//!
//! Only the revised Time Manager is used (`_InsTime` there and Gestalt
//! `'tmgr'` >= 2: System 6.0.3 and later, every PowerPC Mac). With the
//! original Time Manager of the 128K ROM (System 3 to 6.0.2) a primed task of
//! a program made the Sony driver's floppy I/O hang on a Macintosh Plus with
//! System 3.0 (two probes, 2026-12-18: an asynchronous `PBWrite` never
//! completed, and a synchronous `_Read` issued by `Alert` spun for ever), and
//! the 64K ROM has no Time Manager. There the timer queue polls the clock on
//! each pass of the loop (a tick's resolution).

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

use super::irq::{self, IrqCount, IrqFlag};
use crate::sys;

/// The task fired since the main thread last looked.
static FIRED: IrqFlag = IrqFlag::new();
/// Times the task ran (statistics).
pub(crate) static FIRES: IrqCount = IrqCount::new();

/// 0: not decided; 1: the Time Manager is used; 2: not used.
static USE: AtomicU8 = AtomicU8::new(0);
/// 1 while the task is in the Time Manager's queue (main thread only).
static INSTALLED: AtomicU8 = AtomicU8::new(0);

/// The task record. Its address is given to the Time Manager; only the Time
/// Manager and `arm`/`disarm` (main thread) touch it.
struct TmCell(UnsafeCell<sys::TMTask>);
// SAFETY: written only on the main thread (`arm`, `disarm`) while the task is
// out of the Time Manager's queue (RmvTime first), and by the Time Manager.
unsafe impl Sync for TmCell {}
static TASK: TmCell = TmCell(UnsafeCell::new(sys::TMTask {
    qLink: core::ptr::null_mut(),
    qType: 0,
    tmAddr: None,
    tmCount: 0,
    tmWakeUp: 0,
    tmReserved: 0,
}));

/// The Time Manager task. Interrupt level: a flag, `PENDING` and
/// `WakeUpProcess`. On 68k the Time Manager calls it with `jsr` from its
/// interrupt handler, which has saved D0-D3/A0-A3, so an ordinary C function
/// with no arguments is right: it may change D0-D1/A0-A1 and keeps the rest.
/// It does not read A1 (the original Time Manager does not set it) nor A5
/// (this program's statics are reached without it).
#[no_mangle]
pub extern "C" fn mtb_aio_timer_fired() {
    FIRED.set();
    FIRES.bump();
    irq::signal();
}

/// PowerPC: the routine a `TimerUPP` (register-based, the task in A1) calls.
#[cfg(not(target_arch = "m68k"))]
extern "C" fn timer_fired_ppc(_task: *mut sys::TMTask) {
    mtb_aio_timer_fired();
}

/// Whether timers are driven by the Time Manager (decided once, main thread).
pub fn available() -> bool {
    match USE.load(Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let on = revised_time_manager();
            USE.store(if on { 1 } else { 2 }, Relaxed);
            on
        }
    }
}

/// Forces the Time Manager on (where `_InsTime` exists) or off, for tests of
/// both backends. Main thread, before any timer is armed.
#[doc(hidden)]
pub fn __force(on: bool) {
    #[cfg(target_arch = "m68k")]
    let have = crate::compat::trap_available(0xA058);
    #[cfg(not(target_arch = "m68k"))]
    let have = true;
    disarm();
    USE.store(if on && have { 1 } else { 2 }, Relaxed);
}

#[cfg(target_arch = "m68k")]
fn revised_time_manager() -> bool {
    // _InsTime (A058) and Gestalt (A1AD), then Gestalt 'tmgr' >= 2
    // (gestaltRevisedTimeMgr).
    if !crate::compat::trap_available(0xA058) || !crate::compat::trap_available(0xA1AD) {
        return false;
    }
    let mut response: i32 = 0;
    // SAFETY: Gestalt exists (checked above); `response` is a valid place.
    let err = unsafe { sys::Gestalt(u32::from_be_bytes(*b"tmgr"), &mut response) };
    err == 0 && response >= 2
}

#[cfg(not(target_arch = "m68k"))]
fn revised_time_manager() -> bool {
    true
}

/// Primes the task to fire in `delay_ms` milliseconds (at least 1), taking
/// back an earlier priming. Main thread (checked with std: `InsTime` and
/// `PrimeTime` are not for preemptive tasks); only when [`available`]. For
/// mac-toolbox-async's timer queue, which owns the one task: a program that
/// primes it too would take that queue's priming away.
#[doc(hidden)]
pub fn arm(delay_ms: u32) {
    crate::main_thread::assert_main("aio::tm::arm");
    if !available() {
        return;
    }
    let task = TASK.0.get();
    // SAFETY: main thread. RmvTime takes an installed task off the queue (it
    // does not fire afterwards: it runs at interrupt level, and the main
    // thread does not run while it runs); the record is then ours to write,
    // and InsTime/PrimeTime queue it again. The record is static, so it
    // outlives its queue entry; `disarm` (from aio::shutdown, an exit hook)
    // takes it off before the program goes.
    unsafe {
        if INSTALLED.load(Relaxed) != 0 {
            sys::RmvTime(task as sys::QElemPtr);
        }
        FIRED.clear();
        (*task).qLink = core::ptr::null_mut();
        (*task).qType = 0;
        (*task).tmAddr = timer_proc();
        (*task).tmCount = 0;
        (*task).tmWakeUp = 0;
        (*task).tmReserved = 0;
        sys::InsTime(task as sys::QElemPtr);
        INSTALLED.store(1, Relaxed);
        sys::PrimeTime(task as sys::QElemPtr, delay_ms.clamp(1, 0x7FFF_FFFF) as i32);
    }
    super::ensure_exit_hook();
}

/// Takes the task out of the Time Manager's queue. Main thread (or the
/// exit hook, wherever the program ends). For mac-toolbox-async's timer queue.
#[doc(hidden)]
pub fn disarm() {
    if INSTALLED.load(Relaxed) != 0 {
        // SAFETY: main thread; the task is installed (see `arm`).
        unsafe { sys::RmvTime(TASK.0.get() as sys::QElemPtr) };
        INSTALLED.store(0, Relaxed);
    }
    FIRED.clear();
}

/// Whether the task is in the Time Manager's queue now.
pub fn installed() -> bool {
    INSTALLED.load(Relaxed) != 0
}

/// True (once) when the task fired since the last call. Main thread.
pub fn take_fired() -> bool {
    FIRED.take()
}

/// Times the task has run.
pub fn fires() -> u32 {
    FIRES.get()
}

#[cfg(target_arch = "m68k")]
fn timer_proc() -> sys::ProcPtr {
    // SAFETY: a function pointer as another function pointer type; the Time
    // Manager calls it with no arguments it reads (see `mtb_aio_timer_fired`).
    Some(unsafe { core::mem::transmute::<extern "C" fn(), unsafe extern "C" fn() -> core::ffi::c_long>(mtb_aio_timer_fired) })
}

#[cfg(not(target_arch = "m68k"))]
fn timer_proc() -> sys::ProcPtr {
    use core::sync::atomic::AtomicPtr;
    static UPP: AtomicPtr<sys::RoutineDescriptor> = AtomicPtr::new(core::ptr::null_mut());
    let mut upp = UPP.load(Relaxed);
    if upp.is_null() {
        // uppTimerProcInfo: register-based, one 4-byte parameter in A1.
        const PROC_INFO: sys::ProcInfoType = 0x0000_B802;
        // SAFETY: main thread (called from `arm`); a routine descriptor for a
        // native function of the matching signature, made once and kept for
        // the program's life.
        upp = unsafe {
            sys::NewRoutineDescriptor(
                core::mem::transmute::<extern "C" fn(*mut sys::TMTask), sys::ProcPtr>(timer_fired_ppc),
                PROC_INFO,
                1,
            )
        };
        UPP.store(upp, Relaxed);
    }
    // SAFETY: the TMTask field is a ProcPtr in the bindings; on PowerPC it
    // holds a UniversalProcPtr (a routine descriptor), as Apple's header has.
    unsafe { core::mem::transmute::<sys::UniversalProcPtr, sys::ProcPtr>(upp) }
}
