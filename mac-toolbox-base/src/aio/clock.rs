//! The clock of the timers: milliseconds since some moment (wrapping after
//! 49 days).
//!
//! - With std: the C library's `__mac_microseconds` (one clock for `Instant`
//!   and the timers).
//! - Without std: `Microseconds` where the system has it (System 7 and later,
//!   every PowerPC Mac), with the C library's check against a reading that
//!   jumps (clang-retro-mac-sdk 70e2201: on the Quadra 800 in QEMU about one
//!   reading in 100,000 is 83 ms ahead and the next right again), else
//!   `TickCount` (a sixtieth of a second).
//!
//! The arithmetic is 32-bit (16-bit digits for the division by 1000): no
//! 64-bit division, which would bring compiler-builtins' panic path in.

use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

#[cfg(not(feature = "std"))]
use super::cell::MainCell;
#[cfg(not(feature = "std"))]
use crate::sys;

/// 0: not decided; 1: microseconds; 2: ticks.
static SOURCE: AtomicU8 = AtomicU8::new(0);

/// Whether the clock steps in microseconds (`false`: in ticks).
pub fn fine() -> bool {
    source() == 1
}

#[cfg(not(feature = "std"))]
fn source() -> u8 {
    let s = SOURCE.load(Relaxed);
    if s != 0 {
        return s;
    }
    #[cfg(target_arch = "m68k")]
    let fine = crate::compat::trap_available(0xA193);
    #[cfg(not(target_arch = "m68k"))]
    let fine = true;
    let s = if fine { 1 } else { 2 };
    SOURCE.store(s, Relaxed);
    s
}

#[cfg(feature = "std")]
fn source() -> u8 {
    let s = SOURCE.load(Relaxed);
    if s != 0 {
        return s;
    }
    extern "C" {
        fn __mac_microseconds_fine() -> core::ffi::c_int;
    }
    // SAFETY: a C library function with no arguments (it picks its clock
    // once).
    let s = if unsafe { __mac_microseconds_fine() } != 0 { 1 } else { 2 };
    SOURCE.store(s, Relaxed);
    s
}

/// Microseconds as (high, low) words.
#[cfg(feature = "std")]
fn micros() -> (u32, u32) {
    extern "C" {
        fn __mac_microseconds() -> u64;
    }
    // SAFETY: a C library function with no arguments; any thread.
    let v = unsafe { __mac_microseconds() };
    ((v >> 32) as u32, v as u32)
}

#[cfg(not(feature = "std"))]
struct Last {
    /// The last raw reading (after the re-reading check).
    raw: (u32, u32),
    /// The last value given.
    out: (u32, u32),
    /// `Ticks` at the last reading.
    ticks: u32,
}

#[cfg(not(feature = "std"))]
static LAST: MainCell<Last> = MainCell::new(Last { raw: (0, 0), out: (0, 0), ticks: 0 });

#[cfg(not(feature = "std"))]
fn read_raw() -> (u32, u32) {
    let mut t = sys::UnsignedWide::default();
    // SAFETY: the call exists (`source` is 1); `t` is a valid place.
    unsafe { sys::Microseconds(&mut t) };
    (t.hi, t.lo)
}

/// `a - b` when `a >= b` (as a 32-bit count, saturated), else `None`.
#[cfg(not(feature = "std"))]
fn diff(a: (u32, u32), b: (u32, u32)) -> Option<u32> {
    if a.0 < b.0 || (a.0 == b.0 && a.1 < b.1) {
        return None;
    }
    let (lo, borrow) = a.1.overflowing_sub(b.1);
    let hi = a.0 - b.0 - borrow as u32;
    Some(if hi != 0 { u32::MAX } else { lo })
}

/// `a + d`, with the carry.
#[cfg(not(feature = "std"))]
fn add(a: (u32, u32), d: u32) -> (u32, u32) {
    let (lo, carry) = a.1.overflowing_add(d);
    (a.0.wrapping_add(carry as u32), lo)
}

/// Microseconds that never go back and never step further than `Ticks`
/// allows. A reading far from the last is read again until two agree (the
/// C library's `checked_microseconds`: on the Quadra 800 in QEMU about one
/// reading in 100,000 is 83 ms ahead and the next right again). A jump that
/// lasts for more than one reading passes that check, so each step is also
/// cut to the ticks since the last reading plus one (seen before the cut:
/// `aio_tasks`'s interval looked 57 and 62 ms late in 2 of 6 q800 runs, with
/// nothing late in the program). The steps are counted, not the readings,
/// so a reading that later comes back costs at most a tick.
#[cfg(not(feature = "std"))]
fn micros() -> (u32, u32) {
    const SANE_STEP: u32 = 20_000;
    const AGREE: u32 = 2_000;
    const TICK_US: u32 = 16_667;
    let mut v = read_raw();
    let now_ticks = super::irq::ticks_now();
    LAST.with(|l| {
        if l.raw == (0, 0) {
            *l = Last { raw: v, out: v, ticks: now_ticks };
            return v;
        }
        let ok = matches!(diff(v, l.raw), Some(d) if d < SANE_STEP);
        if !ok {
            for _ in 0..8 {
                let b = read_raw();
                if matches!(diff(b, v), Some(d) if d < AGREE) {
                    v = b;
                    break;
                }
                v = b;
            }
        }
        // Backwards: no step (the next readings step from this one).
        let step = diff(v, l.raw).unwrap_or(0);
        let ticks = now_ticks.wrapping_sub(l.ticks).min(200_000);
        let step = step.min((ticks + 1) * TICK_US);
        l.raw = v;
        l.out = add(l.out, step);
        l.ticks = now_ticks;
        l.out
    })
}

/// Milliseconds since the Mac started, wrapping. Main thread without std
/// (any thread with std).
pub fn now_ms() -> u32 {
    if source() == 1 {
        let (hi, lo) = micros();
        // The low 32 bits of (hi:lo) / 1000, by 16-bit digits.
        let mut rem = 0u32;
        let mut q = 0u32;
        for digit in [hi >> 16, hi & 0xFFFF, lo >> 16, lo & 0xFFFF] {
            let cur = (rem << 16) | digit;
            q = (q << 16) | (cur / 1000);
            rem = cur % 1000;
        }
        q
    } else {
        let ticks = super::irq::ticks_now();
        (ticks / 3).wrapping_mul(50).wrapping_add((ticks % 3) * 50 / 3)
    }
}

/// `a` is before `b` on the wrapping clock.
#[inline]
pub fn before(a: u32, b: u32) -> bool {
    (a.wrapping_sub(b) as i32) < 0
}

/// Ticks (1/60 s, rounded up) from `now` to `deadline`; 0 when it is due.
#[inline]
pub fn ticks_until(now: u32, deadline: u32) -> u32 {
    if !before(now, deadline) {
        return 0;
    }
    let ms = deadline.wrapping_sub(now).min(0x0100_0000);
    (ms * 3).div_ceil(50)
}
