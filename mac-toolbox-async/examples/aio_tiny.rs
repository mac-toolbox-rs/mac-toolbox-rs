//! aio_tiny: the async layer at its smallest, for the Macintosh 128K and
//! 512K (64K ROM, MFS): no allocator, no `core::fmt` in the program's own
//! code (results are put together byte by byte), tasks pinned on the stack.
//! No `unsafe`.
//!
//! Checks: three 100 ms sleeps; a 200 ms `timeout` of a 1 s sleep; a 4 KB
//! asynchronous write while a ticker task runs (the loop's passes while it
//! was in flight are counted: more than 0 means it was asynchronous; a disk
//! that finishes the write inside its trap, as QEMU's do, counts it as
//! inline instead); a write dropped in flight (freed after its completion);
//! the counters. Writes `std-result.txt` and the marker
//! `AIO-TINY passed/checks PASS`, on the test runner's volume `std-test`
//! when there is one (Mac OS 9 in QEMU boots from a read-only CD), else on
//! the default volume.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use core::cell::Cell;
use core::pin::pin;
use core::time::Duration;

use mac_toolbox_async::fs::File;
use mac_toolbox_async::io::IoBuffer;
use mac_toolbox_async::time::{sleep, timeout, Instant};
use mac_toolbox_async::{block_on, runtime, select, Either, Executor};
use mac_toolbox_core::files;
use mac_toolbox_core::{os, p};
use mac_toolbox_macros::mac_main;

const NAME: &str = "AIO Tiny";
const NAME_ON_STD_TEST: &str = "std-test:AIO Tiny";

struct Out {
    buf: [u8; 600],
    len: usize,
    checks: u32,
    passed: u32,
}

impl Out {
    fn bytes(&mut self, b: &[u8]) {
        for &c in b {
            if self.len < self.buf.len() {
                self.buf[self.len] = c;
                self.len += 1;
            }
        }
    }
    fn num(&mut self, mut n: u32) {
        let mut d = [0u8; 10];
        let mut i = d.len();
        loop {
            i -= 1;
            d[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        let mut t = [0u8; 10];
        let k = d.len() - i;
        t[..k].copy_from_slice(&d[i..]);
        self.bytes(&t[..k]);
    }
    fn check(&mut self, ok: bool, name: &[u8], values: &[u32]) {
        self.checks += 1;
        if ok {
            self.passed += 1;
        }
        self.bytes(if ok { b"PASS " } else { b"FAIL " });
        self.bytes(name);
        for v in values {
            self.bytes(b" ");
            self.num(*v);
        }
        self.bytes(b"\r");
    }
}

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut out = Out { buf: [0; 600], len: 0, checks: 0, passed: 0 };
    let st = runtime::stats();
    out.bytes(b"env tm ");
    out.num(st.time_manager as u32);
    out.bytes(b" free ");
    out.num(mac_toolbox_core::mem::free_mem() as u32);
    out.bytes(b"\r");
    let slack = if st.time_manager { 130 } else { 17 };
    // The runner's volume: GetFInfo of a volume's root gives -35 (nsvErr) only when there is no
    // such volume.
    let std_test = files::file_info(p!("std-test:"), 0).map_or_else(|e| e.code() != -35, |_| true);
    let file_name = if std_test { NAME_ON_STD_TEST } else { NAME };

    // Sleeps.
    let mut worst = 0u32;
    let mut least = u32::MAX;
    for _ in 0..3 {
        let t = Instant::now();
        block_on(sleep(Duration::from_millis(100)));
        let e = t.elapsed().as_millis() as u32;
        worst = worst.max(e);
        least = least.min(e);
    }
    out.check(least >= 100 && worst <= 100 + slack, b"sleep", &[least, worst]);

    // Timeout.
    let t = Instant::now();
    let to = block_on(timeout(Duration::from_millis(200), sleep(Duration::from_millis(1000))));
    let e = t.elapsed().as_millis() as u32;
    out.check(to.is_err() && e >= 200 && e <= 200 + slack, b"timeout", &[e]);

    // A 4 KB write with a ticker beside it.
    let ticks_seen = Cell::new(0u32);
    let result = Cell::new((0u32, 0u32, 0u32, 0u32));
    {
        let ticker = pin!(async {
            for _ in 0..6 {
                sleep(Duration::from_millis(50)).await;
                ticks_seen.set(ticks_seen.get() + 1);
            }
        });
        let writer = pin!(async {
            let Some(buf) = IoBuffer::new(4096) else { return };
            let Ok(mut f) = File::create(file_name).await else { return };
            let p0 = runtime::stats().passes;
            let i0 = runtime::stats().io.inline;
            let t0 = os::tick_count();
            let (r, _buf) = f.write_owned(0, buf).await;
            let took = os::tick_count().wrapping_sub(t0);
            let passes = runtime::stats().passes.wrapping_sub(p0);
            let closed = f.close().await.is_ok();
            let n = match r {
                Ok(n) if closed => n as u32,
                _ => 0,
            };
            result.set((n, passes, took, runtime::stats().io.inline.wrapping_sub(i0)));
        });
        let mut ex = Executor::<2>::new();
        let _ = ex.spawn(ticker);
        let _ = ex.spawn(writer);
        ex.run();
    }
    let (n, passes, took, inline) = result.get();
    // Asynchronous (passes of the loop while it was in flight), or finished inside its trap.
    out.check(
        n == 4096 && (passes > 0 || inline > 0) && ticks_seen.get() == 6,
        b"write 4K (bytes passes ticks inline ticker)",
        &[n, passes, took, inline, ticks_seen.get()],
    );

    // A write dropped in flight.
    let o0 = runtime::stats().io;
    let dropped = block_on(async {
        let buf = IoBuffer::new(4096)?;
        let mut f = File::open(file_name).await.ok()?;
        let r = select(f.write_owned(0, buf), sleep(Duration::from_millis(1))).await;
        let pending = matches!(r, Either::Right(()));
        drop(r);
        let in_flight = runtime::stats().io.in_flight;
        let t = Instant::now();
        while runtime::stats().io.in_flight > 0 && t.elapsed() < Duration::from_secs(5) {
            sleep(Duration::from_millis(20)).await;
        }
        let _ = f.close().await;
        Some((pending, in_flight, t.elapsed().as_millis() as u32))
    });
    let o1 = runtime::stats().io;
    let (pending, in_flight, reap) = dropped.unwrap_or((false, 0, 0));
    out.check(
        dropped.is_some() && (in_flight == 0 || (o1.orphaned > o0.orphaned && o1.reaped == o1.orphaned)),
        b"drop write (pending in-flight reap-ms orphaned reaped)",
        &[pending as u32, in_flight, reap, o1.orphaned, o1.reaped],
    );
    let _ = files::delete(p!("AIO Tiny"), 0);

    let io = runtime::stats().io;
    out.check(
        io.in_flight == 0 && io.suspect == 0 && io.issued == io.completed,
        b"counters (issued completed inline suspect)",
        &[io.issued, io.completed, io.inline, io.suspect],
    );

    // The marker, then the file.
    let (p_, c) = (out.passed, out.checks);
    out.bytes(b"AIO-TINY ");
    out.num(p_);
    out.bytes(b"/");
    out.num(c);
    out.bytes(if p_ == c { b" PASS\r" } else { b" FAIL\r" });
    let name = if std_test { p!("std-test:std-result.txt") } else { p!("std-result.txt") };
    let _ = files::delete(name, 0);
    let _ = files::create(name, 0, *b"ttxt", *b"TEXT");
    if let Ok(mut f) = files::File::open(name, 0) {
        let _ = f.write(&out.buf[..out.len]);
        let _ = f.close();
    }
    let _ = files::flush_volume(0);
    os::delay(60);
}
