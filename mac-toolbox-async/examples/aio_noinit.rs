//! aio_noinit: `block_on` and sleeps in a program that never starts the
//! Toolbox (no `init::init_all`), as a port of a command-line program would
//! be. It used to stop with error type 1 on System 7.6.1 (68k), where the
//! runtime's wait called `WaitNextEvent` before `InitWindows`. With no
//! window, the result goes to the result file only. No `unsafe`.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::vec::Vec;
use core::fmt::Write;
use core::time::Duration;

use mac_toolbox_async::time::{sleep, Instant};
use mac_toolbox_async::{block_on, join, runtime, spawn_local};
use mac_toolbox_core::files::{self, File};
use mac_toolbox_core::strings::{pstr, Pstr255};
use mac_toolbox_core::p;
use mac_toolbox_macros::mac_main;

#[mac_main(with_alloc)]
fn main() {
    let start = Instant::now();
    let one = block_on(async {
        sleep(Duration::from_millis(50)).await;
        start.elapsed().as_millis() as u32
    });
    let t = Instant::now();
    let h = spawn_local(async {
        sleep(Duration::from_millis(100)).await;
        2u32
    });
    let (a, b) = block_on(join(sleep(Duration::from_millis(150)), h));
    let both = t.elapsed().as_millis() as u32;
    let _ = a;
    let ok = (50..=84).contains(&one) && b == Ok(2) && (150..=200).contains(&both);
    let mut line = Pstr255::new();
    let _ = write!(
        line,
        "{} noinit sleep 50 ms took {} ms; join 150/100 took {} ms; waits {}\rAIO-NOINIT {}/1 {}\r",
        if ok { "PASS" } else { "FAIL" },
        one,
        both,
        runtime::stats().waits,
        ok as u8,
        if ok { "PASS" } else { "FAIL" }
    );
    // The result file: std-test: under Mac OS 9 in the runner, else the default volume.
    let std_test = files::file_info(p!("std-test:"), 0).map_or_else(|e| e.code() != -35, |_| true);
    let name: &pstr = if std_test { p!("std-test:std-result.txt") } else { p!("std-result.txt") };
    let _ = files::delete(name, 0);
    let _ = files::create(name, 0, *b"ttxt", *b"TEXT");
    if let Ok(mut f) = File::open(name, 0) {
        let _ = f.write(line.as_bytes());
        let _ = f.close();
    }
    let _ = files::flush_volume(0);
    let _: Vec<u8> = Vec::new();
}
