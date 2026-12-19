//! The interrupt-level half: what a completion routine, the Time Manager
//! task or the Open Transport notifier may do. Only byte stores and loads of
//! statics (the 68000 has no compare-and-swap, and a byte store cannot be
//! torn by an interrupt) and `WakeUpProcess`, which Apple lists as interrupt
//! safe (Technote 1104).

use core::cell::UnsafeCell;
use core::sync::atomic::AtomicBool;

use crate::sys;

/// A flag shared between the main thread and interrupt-level code.
///
/// On 68k every access is a volatile byte access between compiler fences:
/// clang-retro's m68k back end was seen to move an atomic load after an
/// atomic store to another byte even across `compiler_fence(SeqCst)`
/// (async probe, 2026-12-18), while volatile accesses keep their order. A
/// byte store cannot be torn by an interrupt, and a 68k Mac has one
/// processor. On PowerPC: sequentially consistent atomics.
#[repr(transparent)]
pub struct IrqFlag(AtomicBool);

impl IrqFlag {
    /// A flag that is clear.
    pub const fn new() -> Self {
        IrqFlag(AtomicBool::new(false))
    }

    /// Sets the flag. Interrupt safe.
    #[inline(always)]
    pub fn set(&self) {
        self.put(true)
    }

    /// Clears the flag. Interrupt safe.
    #[inline(always)]
    pub fn clear(&self) {
        self.put(false)
    }

    #[inline(always)]
    fn put(&self, v: bool) {
        #[cfg(target_arch = "m68k")]
        {
            use core::sync::atomic::{compiler_fence, Ordering::SeqCst};
            compiler_fence(SeqCst);
            // SAFETY: the pointer is the AtomicBool's own byte, valid for as
            // long as `self`; a byte store is atomic on a 68k Mac.
            unsafe { core::ptr::write_volatile(self.0.as_ptr(), v) };
            compiler_fence(SeqCst);
        }
        #[cfg(not(target_arch = "m68k"))]
        self.0.store(v, core::sync::atomic::Ordering::SeqCst);
    }

    /// Reads the flag. Interrupt safe.
    #[inline(always)]
    pub fn get(&self) -> bool {
        #[cfg(target_arch = "m68k")]
        {
            use core::sync::atomic::{compiler_fence, Ordering::SeqCst};
            compiler_fence(SeqCst);
            // SAFETY: as in `put`.
            let v = unsafe { core::ptr::read_volatile(self.0.as_ptr()) };
            compiler_fence(SeqCst);
            v
        }
        #[cfg(not(target_arch = "m68k"))]
        self.0.load(core::sync::atomic::Ordering::SeqCst)
    }

    /// Reads and clears the flag (a load, then a store: only for a flag that
    /// interrupt-level code only ever sets, so a set between the two is seen
    /// by whoever looks next, the caller having cleared it before looking at
    /// what the setter wrote first).
    #[inline(always)]
    pub fn take(&self) -> bool {
        if self.get() {
            self.clear();
            true
        } else {
            false
        }
    }
}

impl Default for IrqFlag {
    fn default() -> Self {
        Self::new()
    }
}

/// Something happened since the main thread last looked: a completion
/// routine ran, the Time Manager task fired, an Open Transport event came,
/// or a task was woken. Interrupt-level code sets it after what it wrote
/// itself; the reactor clears it before it looks at what was written.
pub static PENDING: IrqFlag = IrqFlag::new();

/// Set once, on the main thread, before `HAVE_PSN`.
struct PsnCell(UnsafeCell<sys::ProcessSerialNumber>);
// SAFETY: written once by `init` on the main thread before HAVE_PSN is set,
// and only read afterwards (interrupt level reads it only when HAVE_PSN is
// set, so after the write).
unsafe impl Sync for PsnCell {}
static PSN: PsnCell = PsnCell(UnsafeCell::new(sys::ProcessSerialNumber { highLongOfPSN: 0, lowLongOfPSN: 0 }));
static HAVE_PSN: IrqFlag = IrqFlag::new();
/// `WakeUpProcess` is wanted (a test knob: off, a completion only sets flags).
static WAKE_ON: IrqFlag = IrqFlag::new();

/// Main thread, once (from `aio::init`): finds this process, where the
/// Process Manager exists (System 7 and later; Gestalt `'os  '` bit
/// `gestaltLaunchControl`), so that interrupt-level code can end a
/// `WaitNextEvent` sleep.
pub(crate) fn init() {
    WAKE_ON.set();
    if !has_process_manager() {
        return;
    }
    let mut psn = sys::ProcessSerialNumber { highLongOfPSN: 0, lowLongOfPSN: 0 };
    // SAFETY: the Process Manager is there (checked above); `psn` is a valid
    // place for the result.
    if unsafe { sys::GetCurrentProcess(&mut psn) } == 0 {
        // SAFETY: main thread, before HAVE_PSN is set: nobody reads it yet.
        unsafe { *PSN.0.get() = psn };
        HAVE_PSN.set();
    }
}

/// True when the Process Manager is there: Gestalt `'os  '` has
/// `gestaltLaunchControl` (bit 3). False without Gestalt (before System 6.0.4).
fn has_process_manager() -> bool {
    #[cfg(target_arch = "m68k")]
    if !crate::compat::trap_available(0xA1AD) {
        return false;
    }
    let mut response: i32 = 0;
    // SAFETY: Gestalt is there (checked above on 68k; every PowerPC Mac has
    // it); `response` is a valid place.
    let err = unsafe { sys::Gestalt(u32::from_be_bytes(*b"os  "), &mut response) };
    err == 0 && response & (1 << 3) != 0
}

/// Whether interrupt-level code wakes the process (`WakeUpProcess`).
pub fn wakes_process() -> bool {
    HAVE_PSN.get() && WAKE_ON.get()
}

/// Turns `WakeUpProcess` from interrupt level on or off (on by default; off
/// is for measuring what it buys). Main thread.
#[doc(hidden)]
pub fn set_wake_process(on: bool) {
    if on {
        WAKE_ON.set()
    } else {
        WAKE_ON.clear()
    }
}

/// Interrupt safe: says "look again" and ends the process's
/// `WaitNextEvent` sleep where the Process Manager exists.
#[inline]
pub(crate) fn signal() {
    PENDING.set();
    wake_process();
}

/// Interrupt safe: `WakeUpProcess` for this process, where the Process
/// Manager exists. Not from a preemptive (MP) task: `WakeUpProcess` is not on
/// the list of calls those may make (wakers use `main_thread::wake`).
#[inline]
pub(crate) fn wake_process() {
    if HAVE_PSN.get() && WAKE_ON.get() {
        // SAFETY: PSN was written before HAVE_PSN was set and is never
        // written again; a copy on this stack is what WakeUpProcess reads.
        // WakeUpProcess is interrupt safe (TN1104), and is there (HAVE_PSN).
        unsafe {
            let mut psn = core::ptr::read_volatile(PSN.0.get());
            sys::WakeUpProcess(&mut psn);
        }
    }
}

/// A counter that interrupt-level code may bump (load, add, store: one
/// writer at a time per counter, or a lost count; for statistics only).
#[repr(transparent)]
pub struct IrqCount(core::sync::atomic::AtomicU32);

impl IrqCount {
    pub const fn new() -> Self {
        IrqCount(core::sync::atomic::AtomicU32::new(0))
    }
    #[inline(always)]
    pub fn bump(&self) {
        // SAFETY: a volatile load and store of the counter's own word.
        #[cfg(target_arch = "m68k")]
        unsafe {
            let p = self.0.as_ptr();
            core::ptr::write_volatile(p, core::ptr::read_volatile(p).wrapping_add(1));
        }
        #[cfg(not(target_arch = "m68k"))]
        self.0.store(self.0.load(core::sync::atomic::Ordering::Relaxed).wrapping_add(1), core::sync::atomic::Ordering::Relaxed);
    }
    #[inline]
    pub fn get(&self) -> u32 {
        self.0.load(core::sync::atomic::Ordering::Relaxed)
    }
}

impl Default for IrqCount {
    fn default() -> Self {
        Self::new()
    }
}

/// `Ticks` (low memory $16A), read at interrupt level too.
#[inline(always)]
pub(crate) fn ticks_now() -> u32 {
    // SAFETY: the low-memory global Ticks is a long at $16A on every Mac
    // (PowerPC programs read it the same way: LMGetTicks).
    unsafe { core::ptr::read_volatile(0x16A as *const u32) }
}
