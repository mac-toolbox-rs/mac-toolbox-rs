//! async_fetch: a window that downloads from a TCP server into a file, with
//! progress, time limits and a clean cancel, all with `async`/`await` over
//! the Mac's own asynchronous calls (Open Transport or MacTCP, the File
//! Manager), and no `unsafe`.
//!
//! The server is the test runner's (run-std-test.py `--net`, at
//! 10.0.2.2:47652 from a QEMU guest): it sends a greeting line, then echoes
//! what it gets. "Downloading" N bytes is sending N bytes of a known pattern
//! in 2 KB chunks and taking back the echo, which is written to the file as
//! it comes, so the file can be checked against the pattern.
//!
//! At start (`App::start`) one task: connect (5 s limit), the greeting
//! (10 s), a 64 KB download into `Fetched` with the event loop's longest
//! gap measured, the file read back and compared, 8 KB of echo left to
//! arrive while the main thread computes for a second, and (with std) a
//! checksum in `spawn_blocking`. It writes `std-result.txt` with the checks
//! and the marker `ASYNC-FETCH k/k PASS`. Then `Fetch` (Return) downloads
//! 8 MB into `Fetched 2`; `Cancel` (Escape) or Quit (Command-Q) stops it:
//! the task is dropped, the connection ended, the file closed. The window's
//! `Drop` appends what the quit left (calls in flight, tasks, the bytes of
//! the big download) to the result file.
//!
//! With std (Mac OS 9, PowerPC) `std::net` stays the blocking networking
//! API; `aio::net` is the asynchronous one. The same source builds without
//! std (`run_app!(App, with_alloc)`), as the 68k build for the Quadra 800 is.
#![cfg_attr(all(any(target_arch = "m68k", target_arch = "powerpc"), not(feature = "std")), no_std, no_main)]
#![forbid(unsafe_code)]

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
include!("app.rs");

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {
    println!("async_fetch runs on a classic Mac only (m68k or PowerPC)");
}
