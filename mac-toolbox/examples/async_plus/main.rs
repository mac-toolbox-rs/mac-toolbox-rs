//! async_plus: a window whose work is all `async`, for the oldest Macs
//! (Macintosh Plus, 512Ke), without std and without `unsafe`.
//!
//! - A countdown (`aio::time::interval`, 1 s) that never stops while the rest runs.
//! - Save and Load of a file with the File Manager's asynchronous calls: on a
//!   floppy the call is really in flight while the window keeps going.
//! - Send: the modem port (Serial Driver, asynchronously) with the SCC's
//!   loop-back on, so what is sent comes back ("Echoed"), with a timeout.
//! - A "pulse" task that measures how late a 1-tick sleep wakes: the longest
//!   gap in the event loop while the I/O runs.
//!
//! At start (`App::start`) a task runs every step once, measures it and
//! writes `std-result.txt` (checks and the marker `ASYNC-PLUS k/k PASS`).
//! Quitting (File > Quit, Command-Q) drops the tasks; the window's `Drop`
//! then appends what the quit left behind (calls in flight, the Time
//! Manager task) and the buttons used, with the synchronous File Manager.
//!
//! No `core::fmt`: numbers are written by hand. Even so the program (57 KB
//! of 68k CODE with the self-test, 46 KB without) does not fit a 128K: tried
//! with System 2.0, it went back to the MiniFinder.
//!
//! Build: CARGO_PROFILE_RELEASE_LTO=fat cargo build -p mac-toolbox --features gui,async \
//!        --example async_plus --release --target m68k-unknown-macosclassic
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]
#![allow(unexpected_cfgs)] // async_plus_no_test (app.rs)

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
include!("app.rs");

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {
    println!("async_plus runs on a classic Mac only (m68k or PowerPC)");
}
