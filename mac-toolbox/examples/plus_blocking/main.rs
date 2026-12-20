//! plus_blocking: `async_plus`'s window written the plain way, without
//! tasks and without an allocator, to compare the two (code size, and what
//! the window does while a call runs). No `unsafe`.
//!
//! The countdown runs on the window's timer (`every`); Save, Load and Send
//! are the File Manager's and the Serial Driver's synchronous calls, so the
//! window (and the countdown) stop while one runs. The window shows the
//! longest gap between two timer runs; the result file `std-result.txt`
//! gets one line per click with the time it took and that gap.
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
include!("app.rs");

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {
    println!("plus_blocking runs on a classic Mac only");
}
