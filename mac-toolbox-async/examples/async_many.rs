//! async_many: many things at once on one thread, with timings. An
//! allocator (`#[mac_main(with_alloc)]`); no `unsafe`.
//!
//! At the same moment: 8 TCP connections to the runner's host server
//! (10.0.2.2:47652: a greeting line, then an echo), each with 4 round trips
//! of 1 KB; 2 file copies of 128 KB in 8 KB steps; a 50 ms ticker; a pulse
//! that measures the event loop's longest gap. Every connection's start and
//! end are kept: the run shows they overlap (all 8 started before the first
//! ended) and how the time spent compares with the sum of the parts.
//!
//! Then I/O progress while the main thread computes: 8 × 4 KB sent, a
//! second of computing with no `await`, and how much of the echo was
//! already there at the first read after (the stack received it meanwhile).
//! A file write started before the computing shows whether its completion
//! routine ran during it (the interrupt-level count of the reactor).
//!
//! Without TCP/IP (the Quadra 800's CD system) the connections report
//! NetworkDown and the rest goes on. Writes `std-result.txt` and the marker
//! `ASYNC-MANY passed/checks PASS`.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

mod common;

use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::Cell;
use core::time::Duration;

use common::Report;
use mac_toolbox_async::fs::{self, File};
use mac_toolbox_async::io::{self, ErrorKind};
use mac_toolbox_async::net::{self, TcpStream};
use mac_toolbox_async::time::{interval, sleep, timeout, Instant};
use mac_toolbox_async::{block_on, join_all, runtime, spawn_local};
use mac_toolbox_macros::mac_main;

const SERVER: &str = "10.0.2.2:47652";
const CONNECTIONS: usize = 8;
const ROUNDS: usize = 4;
const COPY: usize = 128 * 1024;
const STEP: usize = 8 * 1024;

fn now() -> u32 {
    Instant::now().as_millis()
}
fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}
fn pattern(seed: u32, pos: usize) -> u8 {
    (pos as u32).wrapping_mul(seed | 1).wrapping_add(pos as u32 >> 8) as u8
}

/// One connection's times (ms on the clock) and what it got.
#[derive(Default, Clone, Copy)]
struct Conn {
    start: u32,
    connected: u32,
    greeted: u32,
    end: u32,
    ok: bool,
    down: bool,
}

async fn read_exactly(s: &mut TcpStream, buf: &mut [u8]) -> io::Result<()> {
    let mut got = 0;
    while got < buf.len() {
        let n = timeout(Duration::from_secs(10), s.read(&mut buf[got..]))
            .await
            .map_err(io::Error::from)??;
        if n == 0 {
            return Err(io::Error::new(ErrorKind::UnexpectedEof));
        }
        got += n;
    }
    Ok(())
}

async fn connection(i: usize) -> Conn {
    let mut c = Conn {
        start: now(),
        ..Conn::default()
    };
    let r: io::Result<()> = async {
        let mut s = timeout(Duration::from_secs(10), TcpStream::connect(SERVER))
            .await
            .map_err(io::Error::from)??;
        c.connected = now();
        let mut g = [0u8; 21];
        read_exactly(&mut s, &mut g).await?;
        if &g != b"hello from the host\r\n" {
            return Err(io::Error::new(ErrorKind::Other));
        }
        c.greeted = now();
        let out: Vec<u8> = (0..1024).map(|k| pattern(i as u32 + 3, k)).collect();
        let mut back = vec![0u8; 1024];
        for _ in 0..ROUNDS {
            s.write_all(&out).await?;
            read_exactly(&mut s, &mut back).await?;
            if back != out {
                return Err(io::Error::new(ErrorKind::Other));
            }
        }
        let _ = s.shutdown().await;
        Ok(())
    }
    .await;
    c.end = now();
    c.ok = r.is_ok();
    c.down = matches!(&r, Err(e) if e.kind() == ErrorKind::NetworkDown);
    c
}

/// Copies `from` to `to` in 8 KB steps; gives (ms, same).
async fn copy(from: alloc::string::String, to: alloc::string::String, seed: u32) -> io::Result<(u32, bool)> {
    let t = now();
    let mut src = File::open_read(&*from).await?;
    let mut dst = File::create(&*to).await?;
    let mut buf = vec![0u8; STEP];
    let mut pos = 0;
    while pos < COPY {
        let n = src.read_at(pos as u32, &mut buf).await?;
        if n == 0 {
            break;
        }
        dst.write_all_at(pos as u32, &buf[..n]).await?;
        pos += n;
    }
    src.close().await?;
    dst.close().await?;
    let took = now().wrapping_sub(t);
    let back = fs::read(&*to).await?;
    let same = back.len() == COPY && back.iter().enumerate().all(|(k, b)| *b == pattern(seed, k));
    Ok((took, same))
}

fn compute(ms_: u32) -> u32 {
    let end = now().wrapping_add(ms_);
    let mut x: u32 = 1;
    while (now().wrapping_sub(end) as i32) < 0 {
        for _ in 0..256 {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        }
    }
    x
}

#[derive(Default)]
struct Live {
    stop: Cell<bool>,
    ticks: Cell<u32>,
    tick_late: Cell<u32>,
    gap: Cell<u32>,
}

fn path(r: &Report, name: &str) -> alloc::string::String {
    let mut b = [0u8; 64];
    alloc::string::String::from(r.path(name, &mut b))
}

fn run(r: &mut Report) {
    let live = Rc::new(Live::default());
    let st = runtime::stats();
    r.line(format_args!(
        "env tm {} wne {} wake {} net {} stack {:?}",
        st.time_manager as u8,
        st.wait_next_event as u8,
        st.wakes_process as u8,
        net::available() as u8,
        net::stack()
    ));

    // The ticker and the pulse run all through.
    let l = live.clone();
    let ticker = spawn_local(async move {
        let mut every = interval(ms(50));
        every.tick().await;
        while !l.stop.get() {
            let at = every.tick().await;
            let late = now().wrapping_sub(at.as_millis());
            l.ticks.set(l.ticks.get() + 1);
            if late > l.tick_late.get() {
                l.tick_late.set(late);
            }
        }
    });
    let l = live.clone();
    let pulse = spawn_local(async move {
        while !l.stop.get() {
            let t = now();
            sleep(ms(17)).await;
            let late = now().wrapping_sub(t).saturating_sub(17);
            if late > l.gap.get() {
                l.gap.set(late);
            }
        }
    });

    // The copies' sources (before the clock starts).
    let names: Vec<_> = ["Many A", "Many B", "Many A copy", "Many B copy"]
        .iter()
        .map(|n| path(r, n))
        .collect();
    let made = block_on(async {
        for (k, seed) in [(0, 5u32), (1, 7)] {
            let data: Vec<u8> = (0..COPY).map(|p| pattern(seed, p)).collect();
            fs::write(&*names[k], &data).await?;
        }
        Ok::<_, io::Error>(())
    });
    r.check(made.is_ok(), "sources", format_args!("2 x {} bytes {:?}", COPY, made.err()));

    // Everything at once.
    live.gap.set(0);
    live.tick_late.set(0);
    let ticks0 = live.ticks.get();
    let p0 = runtime::stats().passes;
    let os0 = runtime::stats().long_oversleeps;
    let t0 = now();
    let conns: Vec<_> = (0..CONNECTIONS).map(|i| spawn_local(connection(i))).collect();
    let copies = vec![
        spawn_local(copy(names[0].clone(), names[2].clone(), 5)),
        spawn_local(copy(names[1].clone(), names[3].clone(), 7)),
    ];
    let conns: Vec<Conn> = block_on(join_all(conns)).into_iter().map(|c| c.unwrap_or_default()).collect();
    let copies: Vec<_> = block_on(join_all(copies));
    let wall = now().wrapping_sub(t0);
    let passes = runtime::stats().passes - p0;
    let (gap, tick_late, ticks) = (live.gap.get(), live.tick_late.get(), live.ticks.get() - ticks0);

    let down = conns.iter().all(|c| c.down);
    if down {
        r.check(
            !net::available(),
            "connections",
            format_args!("NetworkDown x {} (no TCP/IP here)", CONNECTIONS),
        );
    } else {
        for (i, c) in conns.iter().enumerate() {
            r.line(format_args!(
                "conn {} ok {} start +{} connect {} greeting {} rounds {} end +{} ms",
                i,
                c.ok as u8,
                c.start.wrapping_sub(t0),
                c.connected.wrapping_sub(c.start),
                c.greeted.wrapping_sub(c.connected),
                c.end.wrapping_sub(c.greeted),
                c.end.wrapping_sub(t0)
            ));
        }
        let all = conns.iter().all(|c| c.ok);
        r.check(
            all,
            "connections",
            format_args!(
                "{} of {} with greeting and {} x 1 KB echoes",
                conns.iter().filter(|c| c.ok).count(),
                CONNECTIONS,
                ROUNDS
            ),
        );
        let last_start = conns.iter().map(|c| c.start.wrapping_sub(t0)).max().unwrap_or(0);
        let first_end = conns.iter().map(|c| c.end.wrapping_sub(t0)).min().unwrap_or(0);
        let sum: u32 = conns.iter().map(|c| c.end.wrapping_sub(c.start)).sum();
        r.check(
            all && last_start < first_end,
            "overlap",
            format_args!(
                "all started by +{} ms, the first ended at +{} ms; the connections' times add up to {} ms in {} ms",
                last_start, first_end, sum, wall
            ),
        );
    }
    for (k, c) in copies.iter().enumerate() {
        match c {
            Ok(Ok((took, same))) => r.check(*same, "copy", format_args!("{} {} bytes in {} ms, same {}", k, COPY, took, same)),
            other => r.check(false, "copy", format_args!("{} {:?}", k, other.as_ref().map(|x| x.as_ref().err()))),
        }
    }
    // Over 100 ms passes only when WaitNextEvent overslept meanwhile (Mac OS
    // 9 under QEMU: it can return well after the time asked and after our
    // WakeUpProcess), by no more than it overslept: shown as OVERSLEPT.
    let st = runtime::stats();
    let overslept = st.long_oversleeps > os0;
    let allowed = 100 + if overslept { st.max_oversleep * 50 / 3 } else { 0 };
    let note = |late: u32| if late > 100 && overslept { " OVERSLEPT" } else { "" };
    r.check(
        // (A tick later than its period skips the ticks it missed, as
        // tokio's `MissedTickBehavior::Skip` does: the count is shown, the
        // lateness judged.)
        ticks > 0 && tick_late <= allowed,
        "ticker",
        format_args!("{} ticks of 50 ms in {} ms, latest {} ms late{}", ticks, wall, tick_late, note(tick_late)),
    );
    r.check(
        gap <= allowed,
        "liveness",
        format_args!(
            "{} ms all at once, {} loop passes, longest loop gap {} ms{} (oversleeps of 10+ ticks {}, longest {}t asked {}t)",
            wall, passes, gap, note(gap), st.long_oversleeps - os0, st.max_oversleep, st.max_oversleep_asked
        ),
    );

    // I/O progress while the main thread computes.
    let progress = block_on(async {
        let mut streams = Vec::new();
        if !down {
            for _ in 0..CONNECTIONS {
                let mut s = timeout(Duration::from_secs(10), TcpStream::connect(SERVER))
                    .await
                    .map_err(io::Error::from)??;
                let mut g = [0u8; 21];
                read_exactly(&mut s, &mut g).await?;
                streams.push(s);
            }
        }
        let blob: Vec<u8> = (0..4096).map(|k| pattern(11, k)).collect();
        for s in streams.iter_mut() {
            s.write_all(&blob).await?;
        }
        // A write handed to the File Manager just before the computing: its
        // future is polled once (so the call is issued), then left.
        let mut f = File::create(&*names[2]).await?;
        let got = {
            let mut write = core::pin::pin!(f.write_all_at(0, &blob));
            let first = futures_poll_once(write.as_mut()).await;
            let in_flight = runtime::stats().io.in_flight;
            let c0 = runtime::stats().io.completions;
            let t = now();
            let x = compute(1000);
            let computed = now().wrapping_sub(t);
            let during = runtime::stats().io.completions - c0;
            // One read on each stream first, timed: what the stack took in
            // while the main thread computed is there at once.
            let mut at_once = Vec::new();
            let mut backs = Vec::new();
            let st_r = runtime::stats();
            let t1 = now();
            // Each read timed apart, with the passes and idle waits between
            // (where a slow first read spent its time).
            let mut each = Vec::new();
            for s in streams.iter_mut() {
                let mut back = vec![0u8; 4096];
                let tr = now();
                let n = s.read(&mut back).await?;
                each.push(now().wrapping_sub(tr));
                at_once.push(n);
                backs.push(back);
            }
            let first_reads = now().wrapping_sub(t1);
            let st_r1 = runtime::stats();
            let trace = alloc::format!(
                "first reads took {:?} ms: {} passes, {} idle waits, {} polls; longest oversleep so far {}t",
                each,
                st_r1.passes - st_r.passes,
                st_r1.waits - st_r.waits,
                st_r1.polls - st_r.polls,
                st_r1.max_oversleep
            );
            for ((s, back), n) in streams.iter_mut().zip(backs.iter_mut()).zip(at_once.iter()) {
                if *n < 4096 {
                    read_exactly(s, &mut back[*n..]).await?;
                }
                if *back != blob {
                    return Err(io::Error::new(ErrorKind::Other));
                }
            }
            match first {
                Some(r) => r?,
                None => write.await?,
            }
            (computed, x, at_once, first_reads, in_flight, during, trace)
        };
        f.close().await?;
        Ok::<_, io::Error>(got)
    });
    match progress {
        Ok((computed, x, at_once, first_reads, in_flight, during, trace)) => {
            // Every stream had echo waiting when the computing ended (how
            // much depends on TCP's pace on the host side), and the 8 reads
            // took no longer than a couple of ticks (nothing waited for).
            let full = at_once.iter().filter(|n| **n == 4096).count();
            let total: usize = at_once.iter().sum();
            let all = at_once.iter().all(|n| *n > 0) && first_reads <= 50;
            r.check(down || all, "progress-while-computing", format_args!(
                "{} ms of computing (x {}): the first read of each stream after it {:?} in {} ms ({} of {} bytes; all 4096 on {} of {}); file write in flight {} at the start, completion routines during it {}",
                computed, x & 1, at_once, first_reads, total, 4096 * at_once.len(), full, at_once.len(), in_flight, during));
            r.line(format_args!("{}", trace));
        }
        Err(e) => r.check(false, "progress-while-computing", format_args!("{:?}", e)),
    }

    live.stop.set(true);
    let _ = block_on(async { (ticker.await, pulse.await) });
    let st = runtime::stats();
    r.line(format_args!(
        "stats passes {} polls {} waits {} issued {} completed {} inline {} orphaned {} reaped {} in flight {} max wake {}t long oversleeps {}",
        st.passes, st.polls, st.waits, st.io.issued, st.io.completed, st.io.inline, st.io.orphaned, st.io.reaped, st.io.in_flight,
        st.io.max_wake_ticks, st.long_oversleeps
    ));
    for n in &names {
        let _ = block_on(fs::remove_file(&**n));
    }
}

/// Polls `f` once: its output if it is ready at once.
async fn futures_poll_once<F: core::future::Future + Unpin>(mut f: F) -> Option<F::Output> {
    let mut out = None;
    core::future::poll_fn(|cx| {
        if let core::task::Poll::Ready(v) = core::pin::Pin::new(&mut f).poll(cx) {
            out = Some(v);
        }
        core::task::Poll::Ready(())
    })
    .await;
    out
}

#[mac_main(with_alloc)]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut r = Report::new(mac_toolbox_core::p!("async_many"));
    run(&mut r);
    r.finish("ASYNC-MANY");
}
