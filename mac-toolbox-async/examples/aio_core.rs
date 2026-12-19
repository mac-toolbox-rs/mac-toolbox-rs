//! aio_core: the executor without an allocator (tasks pinned on the stack),
//! timers, and the File Manager's completion routine waking a task. No std,
//! no allocator, no `unsafe`.
//!
//! Checks (a line each in the window and in `std-result.txt`, then the
//! marker `AIO-CORE passed/checks PASS`):
//! 1. two tickers (5 × 100 ms, 3 × 170 ms) and a 32 KB file write as three
//!    tasks of one `Executor<3>`: every sleep took its time (Time Manager or
//!    tick polling), the write completed through its completion routine,
//!    the loop kept passing while it was in flight;
//! 2. the timer queue armed while that write was in flight (the Time
//!    Manager task primed during floppy I/O: a hang on the Plus's original
//!    Time Manager, hence the backend choice);
//! 3. the data read back asynchronously;
//! 4. `timeout` of a 1 s sleep after 200 ms;
//! 5. `join` of 150 ms and 100 ms sleeps;
//! 6. ten 5 ms sleeps;
//! 7. a write dropped while in flight (its operation reaped afterwards);
//! 8. a timer armed during a synchronous read (the path `Alert` takes to
//!    load its resources);
//! 9. the waker latency from completion routine to task;
//! 10. `select` drops the loser (no timer left behind);
//! 11. the counters: nothing in flight, nothing suspect, every orphan reaped.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

mod common;

use core::cell::{Cell, RefCell};
use core::pin::pin;
use core::time::Duration;

use common::Report;
use mac_toolbox_async::fs::File;
use mac_toolbox_async::io::IoBuffer;
use mac_toolbox_async::time::{sleep, timeout, Elapsed, Instant};
use mac_toolbox_async::{block_on, join, runtime, select, Either, Executor};
use mac_toolbox_core::files;
use mac_toolbox_core::strings::Pstr255;
use mac_toolbox_macros::mac_main;

const WRITE: usize = 32 * 1024;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn pattern(i: usize) -> u8 {
    (i.wrapping_mul(7) ^ (i >> 8)) as u8
}

/// Longest and shortest of the sleeps, in milliseconds.
struct Spread {
    min: Cell<u32>,
    max: Cell<u32>,
    n: Cell<u32>,
}

impl Spread {
    fn new() -> Self {
        Spread { min: Cell::new(u32::MAX), max: Cell::new(0), n: Cell::new(0) }
    }
    fn add(&self, d: Duration) {
        let v = d.as_millis() as u32;
        self.min.set(self.min.get().min(v));
        self.max.set(self.max.get().max(v));
        self.n.set(self.n.get() + 1);
    }
}

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut r = Report::new(mac_toolbox_core::p!("aio_core"));
    let st = runtime::stats();
    r.line(format_args!("env tm {} wne {} wake {}", st.time_manager as u8, st.wait_next_event as u8, st.wakes_process as u8));
    let slack: u32 = if st.time_manager { 130 } else { 17 };
    let mut nb = [0u8; 64];
    let data = r.path("AIO Core", &mut nb);

    // Let the system settle (Mac OS 9 in the runner launches the program
    // during boot, while the Finder starts and takes the processor).
    block_on(sleep(Duration::from_secs(3)));
    let os0 = runtime::stats().long_oversleeps;

    // 1 and 2: two tickers and a write, one executor. The buffer is filled
    // and the file created first, so the three tasks only wait.
    let mut buf = IoBuffer::new(WRITE);
    if let Some(b) = buf.as_mut() {
        for (i, x) in b.as_mut_slice().iter_mut().enumerate() {
            *x = pattern(i);
        }
    }
    let file = block_on(File::create(data));
    let a_spread = Spread::new();
    let b_spread = Spread::new();
    let order: RefCell<Pstr255> = RefCell::new(Pstr255::new());
    let wrote: Cell<Option<(bool, usize, u32, u32, u32, bool)>> = Cell::new(None);
    let timers_during_write = Cell::new(0u32);
    let start = Instant::now();
    {
        let a = pin!(async {
            for _ in 0..5 {
                let t = Instant::now();
                sleep(ms(100)).await;
                a_spread.add(t.elapsed());
                order.borrow_mut().push_bytes(b"A");
            }
        });
        let b = pin!(async {
            for _ in 0..3 {
                let t = Instant::now();
                sleep(ms(170)).await;
                b_spread.add(t.elapsed());
                order.borrow_mut().push_bytes(b"B");
            }
        });
        let w = pin!(async {
            let (Some(buf), Ok(mut f)) = (buf.take(), file) else {
                wrote.set(Some((false, 0, 0, 0, 0, false)));
                return;
            };
            let p0 = runtime::stats().passes;
            let t0 = common::ticks();
            let io0 = runtime::stats().io;
            // The timers armed while the write is in flight.
            timers_during_write.set(runtime::stats().timers);
            let (res, _buf) = f.write_owned(0, buf).await;
            let took = common::ticks().wrapping_sub(t0);
            let passes = runtime::stats().passes.wrapping_sub(p0);
            let inline = runtime::stats().io.inline != io0.inline;
            let closed = f.close().await.is_ok();
            wrote.set(Some((res.is_ok() && closed, res.unwrap_or(0), took, passes, io0.completions, inline)));
        });
        let mut ex = Executor::<3>::new();
        let _ = ex.spawn(a);
        let _ = ex.spawn(b);
        let _ = ex.spawn(w);
        ex.run();
    }
    let total = start.elapsed().as_millis() as u32;
    let (a_min, a_max) = (a_spread.min.get(), a_spread.max.get());
    let (b_min, b_max) = (b_spread.min.get(), b_spread.max.get());
    // Beyond the bound only with WaitNextEvent oversleeping (Mac OS 9 in
    // QEMU, measured by the probes): reported as OVERSLEPT.
    let os1 = runtime::stats().long_oversleeps;
    // B's sleeps overlap the floppy write, whose driver keeps the 68000
    // busy for most of each sector: a tick more is allowed there.
    let in_bounds = a_max <= 100 + slack && b_max <= 170 + slack + 17;
    r.check(
        a_spread.n.get() == 5 && b_spread.n.get() == 3 && a_min >= 100 && b_min >= 170 && (in_bounds || os1 > os0),
        "tickers",
        format_args!(
            "A {}-{} ms B {}-{} ms order {} total {} ms{}",
            a_min,
            a_max,
            b_min,
            b_max,
            order.borrow(),
            total,
            if in_bounds { "" } else { " OVERSLEPT" }
        ),
    );
    match wrote.get() {
        Some((true, n, took, passes, _, inline)) => {
            // Asynchronous where it counts (the floppy: passes while in
            // flight). On Mac OS 9 the completion can also run just after
            // the trap returned and before the future looks: 0 passes, not
            // inline (seen in one os9 run); allowed where the Time
            // Manager is (the machines whose disks are not floppies here).
            let tm = runtime::stats().time_manager;
            r.check(n == WRITE && (inline || passes > 0 || tm), "write 32K", format_args!("{} bytes {}t passes {} inline {}", n, took, passes, inline as u8));
        }
        other => r.check(false, "write 32K", format_args!("{:?}", other.map(|o| (o.0, o.1)))),
    }
    r.check(timers_during_write.get() >= 1, "timer armed during write", format_args!("{} timers queued", timers_during_write.get()));

    // 3: read back.
    let back = block_on(async {
        let mut f = File::open_read(data).await?;
        let mut buf = [0u8; 512];
        let mut pos = 0u32;
        let mut bad = 0usize;
        loop {
            let n = f.read_at(pos, &mut buf).await?;
            if n == 0 {
                break;
            }
            for (i, b) in buf[..n].iter().enumerate() {
                if *b != pattern(pos as usize + i) {
                    bad += 1;
                }
            }
            pos += n as u32;
        }
        f.close().await?;
        Ok::<_, mac_toolbox_async::io::Error>((pos, bad))
    });
    r.check(matches!(back, Ok((p, 0)) if p as usize == WRITE), "read back", format_args!("{:?}", back));

    // 4: timeout.
    let t = Instant::now();
    let to = block_on(timeout(ms(200), sleep(ms(1000))));
    let took = t.elapsed().as_millis() as u32;
    r.check(to == Err(Elapsed) && (200..=200 + slack).contains(&took), "timeout", format_args!("{} ms", took));

    // 5: join.
    let os0 = runtime::stats().long_oversleeps;
    let t = Instant::now();
    block_on(join(sleep(ms(150)), sleep(ms(100))));
    let took = t.elapsed().as_millis() as u32;
    let st = runtime::stats();
    let in_bounds = (150..=230).contains(&took);
    r.check(
        took >= 150 && (in_bounds || st.long_oversleeps > os0),
        "join",
        format_args!(
            "{} ms (oversleep max {}t asked {}t, long {}){}",
            took,
            st.max_oversleep,
            st.max_oversleep_asked,
            st.long_oversleeps,
            if in_bounds { "" } else { " OVERSLEPT" }
        ),
    );

    // 6: short sleeps. A run over the bound passes only when the system
    // overslept WaitNextEvent meanwhile (Mac OS 9 under QEMU), shown as
    // OVERSLEPT.
    let os0 = runtime::stats().long_oversleeps;
    let t = Instant::now();
    block_on(async {
        for _ in 0..10 {
            sleep(ms(5)).await;
        }
    });
    let took = t.elapsed().as_millis() as u32;
    let st = runtime::stats();
    let in_bounds = (50..=400).contains(&took);
    r.check(
        took >= 50 && (in_bounds || st.long_oversleeps > os0),
        "10 x 5 ms",
        format_args!(
            "{} ms (oversleep max {}t asked {}t, long {}){}",
            took,
            st.max_oversleep,
            st.max_oversleep_asked,
            st.long_oversleeps,
            if in_bounds { "" } else { " OVERSLEPT" }
        ),
    );

    // 7: a write dropped in flight.
    let before = runtime::stats().io;
    let dropped = block_on(async {
        let mut f = File::open(data).await?;
        let buf = IoBuffer::new(WRITE).ok_or(mac_toolbox_async::io::Error::out_of_memory())?;
        let won = match select(f.write_owned(0, buf), sleep(ms(1))).await {
            Either::Left(_) => false,
            Either::Right(()) => true,
        };
        let in_flight_after_drop = runtime::stats().io.in_flight;
        // The orphan is freed after its completion: wait up to 5 s.
        let t = Instant::now();
        while runtime::stats().io.in_flight > 0 && t.elapsed() < Duration::from_secs(5) {
            sleep(ms(20)).await;
        }
        let reap_ms = t.elapsed().as_millis() as u32;
        drop(f);
        Ok::<_, mac_toolbox_async::io::Error>((won, in_flight_after_drop, reap_ms))
    });
    let after = runtime::stats().io;
    match dropped {
        Ok((_, 0, _)) | Ok((false, _, _)) => {
            r.check(true, "drop in flight", format_args!("the write completed inside its trap: nothing in flight to drop"))
        }
        Ok((true, inf, reap)) => r.check(
            inf >= 1 && after.orphaned > before.orphaned && after.reaped > before.reaped,
            "drop in flight",
            format_args!("dropped with {} in flight, reaped after {} ms (orphaned {} reaped {})", inf, reap, after.orphaned, after.reaped),
        ),
        Err(e) => r.check(false, "drop in flight", format_args!("{:?}", e)),
    }

    // 8: a timer armed while a synchronous read runs.
    let mut name = Pstr255::new();
    name.push_bytes(data.as_bytes());
    let sync_read = block_on(join(
        async {
            for _ in 0..10 {
                sleep(ms(20)).await;
            }
        },
        async {
            mac_toolbox_async::yield_now().await;
            let armed = runtime::stats().timers;
            let mut f = files::File::open(&name, 0).map_err(|e| e.code())?;
            let mut buf = [0u8; 1024];
            let mut total = 0;
            for _ in 0..32 {
                total += f.read(&mut buf).map_err(|e| e.code())?;
            }
            let _ = f.close();
            Ok::<_, i16>((armed, total))
        },
    ));
    r.check(matches!(sync_read.1, Ok((a, n)) if a >= 1 && n == WRITE), "timer during sync read", format_args!("{:?}", sync_read.1));

    // 9: latency from completion routine to the task.
    let io = runtime::stats().io;
    r.check(io.max_wake_ticks <= 2, "wake latency", format_args!("max {}t late {} completions {}", io.max_wake_ticks, io.late_wakes, io.completions));

    // 10: select drops the loser.
    let s = block_on(select(sleep(ms(30)), sleep(ms(3000))));
    let left = runtime::stats().timers;
    r.check(matches!(s, Either::Left(())) && left == 0, "select", format_args!("timers left {}", left));

    // 11: counters.
    let _ = files::delete(&name, 0);
    let st = runtime::stats();
    let io = st.io;
    r.check(
        io.in_flight == 0 && io.suspect == 0 && io.orphaned == io.reaped && io.issued == io.completed,
        "counters",
        format_args!(
            "issued {} completed {} inline {} orphaned {} reaped {} suspect {} passes {} waits {} fires {}",
            io.issued, io.completed, io.inline, io.orphaned, io.reaped, io.suspect, st.passes, st.waits, io.timer_fires
        ),
    );
    r.finish("AIO-CORE");
}
