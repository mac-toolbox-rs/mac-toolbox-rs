//! Async Feed: a small app written the way a Rust programmer writes one today
//! (`async`/`await`, `?`, `String`, `format!`, a declarative window, work off
//! the main thread), built for Mac OS 9 with `mac-toolbox` and nothing else.
//!
//! It connects to a server, reads its greeting line, pings it with a note
//! 20 times at 100 ms (each echo timed), counts words and the slowest round
//! trip in `spawn_blocking` (a thread), and saves the result to a file, all
//! with time limits, while the window stays live. Fetch runs it again;
//! Cancel (or File > Stop, Command-period, or quitting) stops it at whatever
//! `await` it is in.
//!
//! The server here is the std port's test runner (`run-std-test.py --net`):
//! 10.0.2.2:47652 from a QEMU guest, a greeting line then an echo. The file
//! goes to the runner's second volume, `std-test`.
//!
//! Build: `cargo +classic-mac-proto build --release --target
//! powerpc-unknown-macos9` in this folder.

#![forbid(unsafe_code)]

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod app;

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
fn main() {
    app::main()
}

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {
    println!("Async Feed runs on a classic Mac");
}
