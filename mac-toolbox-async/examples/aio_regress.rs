//! aio_regress: regression checks for what the attack runs of 2026-12-19
//! found, each written as it was found. An allocator
//! (`#[mac_main(with_alloc)]`); no `unsafe`.
//!
//! - `File::write` cancelled in flight, the buffer refilled and written
//!   again: the new bytes land (they used to be lost, reported as written).
//! - The same through `AsyncWriteExt::write_all` under a timeout.
//! - A read cancelled, another `File` writes, the read again: new bytes.
//! - `block_on` inside a task: the other tasks run (it used to deadlock).
//! - An `Executor` inside a task: its own task runs.
//! - A loop of `sleep(ZERO)` / `interval(ZERO)`: another task gets turns.
//! - 300 sleeping tasks: an idle pass costs about what it costs with none.
//! - 1500 tasks, and 1000 sleeps queued in descending order: the time.
//! - Folders: `create_dir`, `read_dir` of a folder (its own entries, not the
//!   volume's), `is_dir`, `read_dir` of a file (NotADirectory).
//! - A copy-form write with too little memory for a copy of it all: it
//!   writes in smaller pieces (it used to fail with OutOfMemory).
//! - `sync::Notify`, and `io::BufReader` reading lines from a file.
//!
//! The file checks show their bug only where calls are really asynchronous
//! (the Plus's floppy); in QEMU they complete inside the trap and the
//! "cancelled" column says 0.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

mod common;

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::Cell;
use core::future::ready;
use core::pin::pin;
use core::time::Duration;

use common::{ticks, Report};
use mac_toolbox_async::fs::{self, File};
use mac_toolbox_async::io::{AsyncWriteExt, BufReader, ErrorKind, IoBuffer};
use mac_toolbox_async::sync::Notify;
use mac_toolbox_async::time::{interval, sleep, timeout, Instant};
use mac_toolbox_async::{block_on, runtime, select, spawn_local, tasks, yield_now, Either, Executor};
use mac_toolbox_macros::mac_main;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn all(v: &[u8], b: u8) -> bool {
    !v.is_empty() && v.iter().all(|x| *x == b)
}

/// A task that counts 50 ms sleeps until `stop`.
fn ticker() -> (Rc<Cell<bool>>, Rc<Cell<u32>>) {
    let stop = Rc::new(Cell::new(false));
    let count = Rc::new(Cell::new(0u32));
    let (s, c) = (stop.clone(), count.clone());
    spawn_local(async move {
        while !s.get() {
            sleep(ms(50)).await;
            c.set(c.get() + 1);
        }
    });
    (stop, count)
}

/// Passes until one polls no task and no ended task is left (a pass stops
/// after 2 ticks of polling: on a Plus, 300 first polls take several).
fn settle() {
    for _ in 0..2000 {
        let p = runtime::stats().polls;
        runtime::poll();
        if runtime::stats().polls == p && !runtime::poll() {
            break;
        }
    }
}

/// 200 passes of the runtime: ticks taken.
fn idle_passes() -> u32 {
    let t = ticks();
    for _ in 0..200 {
        runtime::poll();
    }
    ticks().wrapping_sub(t)
}

#[mac_main(with_alloc)]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut r = Report::new(mac_toolbox_core::p!("aio_regress"));
    let st = runtime::stats();
    r.line(format_args!("env tm {} wne {} wake {}", st.time_manager as u8, st.wait_next_event as u8, st.wakes_process as u8));
    let (mut b1, mut b2, mut b4) = ([0u8; 64], [0u8; 64], [0u8; 64]);
    let a = r.path("RG A", &mut b1);
    let dir = r.path("RG Dir", &mut b2);
    let lines = r.path("RG Lines", &mut b4);
    let _ = block_on(fs::remove_file(a));

    // 1. File::write cancelled in flight, refilled, written again.
    let (cancelled, n2, content) = block_on(async {
        let mut f = File::create(a).await.expect("create");
        let mut buf = vec![b'A'; 4096];
        let first = select(f.write(&buf), ready(())).await;
        let cancelled = matches!(first, Either::Right(()));
        buf.fill(b'B');
        if !cancelled {
            f.set_position(0);
        }
        let n2 = f.write(&buf).await;
        let _ = f.close().await;
        (cancelled, n2, fs::read(a).await.unwrap_or_default())
    });
    r.check(
        all(&content, b'B') && content.len() == 4096,
        "write-retry",
        format_args!("cancelled {} 2nd {:?} len {} B {}", cancelled as u8, n2, content.len(), content.iter().filter(|x| **x == b'B').count()),
    );

    // 2. The same through write_all under a timeout that runs out at once.
    let (elapsed, n2, content) = block_on(async {
        let mut f = File::create(a).await.expect("create");
        let mut buf = vec![b'C'; 4096];
        let elapsed = timeout(Duration::ZERO, f.write_all(&buf)).await.is_err();
        buf.fill(b'D');
        if !elapsed {
            f.set_position(0);
        }
        let n2 = f.write_all(&buf).await;
        let _ = f.close().await;
        (elapsed, n2, fs::read(a).await.unwrap_or_default())
    });
    r.check(
        all(&content, b'D') && content.len() == 4096,
        "writeall-retry",
        format_args!("elapsed {} 2nd {:?} len {} D {}", elapsed as u8, n2, content.len(), content.iter().filter(|x| **x == b'D').count()),
    );

    // 3. A read cancelled, another File writes, the read again.
    let (cancelled, got) = block_on(async {
        let _ = fs::write(a, vec![b'X'; 4096]).await;
        let mut w = File::open(a).await.expect("open w");
        let mut rd = File::open_read(a).await.expect("open rd");
        let mut rbuf = vec![0u8; 4096];
        let first = select(rd.read(&mut rbuf), ready(())).await;
        let cancelled = matches!(first, Either::Right(()));
        if !cancelled {
            rd.set_position(0);
        }
        let _ = w.write_all_at(0, &[b'Y'; 4096]).await;
        let _ = w.close().await;
        let n = rd.read(&mut rbuf).await;
        let _ = rd.close().await;
        (cancelled, n.map(|n| (n, rbuf[0], rbuf.iter().filter(|x| **x == b'Y').count())))
    });
    r.check(matches!(got, Ok((4096, b'Y', 4096))), "read-after-write", format_args!("cancelled {} got {:?}", cancelled as u8, got));

    // 4. block_on inside a task, waiting for another task.
    let (stop, count) = ticker();
    let other = spawn_local(async {
        sleep(ms(200)).await;
        7u32
    });
    let c2 = count.clone();
    let nested = spawn_local(async move {
        let t0 = c2.get();
        let start = Instant::now();
        let res = block_on(timeout(Duration::from_secs(1), other));
        (res, c2.get() - t0, start.elapsed().as_millis() as u32)
    });
    let (res, ticked, took) = block_on(nested).expect("nested");
    stop.set(true);
    // The other task's 7 is the check (with a deadlock the timeout gives Err); the ticker must have
    // run at least once too. Not twice: under a loaded host QEMU runs few passes in those 200 ms of
    // the host's clock, and a run saw 1 tick (q800).
    r.check(matches!(res, Ok(Ok(7))) && ticked >= 1, "nested block_on", format_args!("{:?} ticker {} in {} ms", res, ticked, took));

    // 5. An Executor inside a task.
    let done = Rc::new(Cell::new(false));
    let d2 = done.clone();
    let passes = block_on(spawn_local(async move {
        let d3 = d2.clone();
        let t = pin!(async move {
            sleep(ms(50)).await;
            d3.set(true);
        });
        let mut ex = Executor::<1>::new();
        ex.spawn(t).ok();
        let t0 = ticks();
        let mut passes = 0u32;
        while ticks().wrapping_sub(t0) < 60 && ex.poll_once() {
            runtime::idle_wait(ex.sleep_ticks(30));
            passes += 1;
        }
        passes
    }))
    .unwrap_or(0);
    r.check(done.get(), "nested Executor", format_args!("inner done {} passes {}", done.get() as u8, passes));

    // 6. Loops of zero sleeps give a ticker turns.
    let (stop, count) = ticker();
    let (spins, ticked) = block_on(spawn_local({
        let count = count.clone();
        async move {
            let t0 = count.get();
            let start = Instant::now();
            let mut spins = 0u32;
            let mut iv = interval(Duration::ZERO);
            while start.elapsed() < ms(500) {
                sleep(Duration::ZERO).await;
                iv.tick().await;
                spins += 1;
            }
            (spins, count.get() - t0)
        }
    }))
    .unwrap_or((0, 0));
    stop.set(true);
    block_on(sleep(ms(60)));
    r.check(ticked >= 5, "zero sleeps yield", format_args!("spins {} ticker {} in 500 ms", spins, ticked));

    // 7. The cost of an idle pass, with no task and with 300 asleep.
    let empty = idle_passes();
    let mut hs = Vec::with_capacity(300);
    for _ in 0..300 {
        hs.push(spawn_local(sleep(Duration::from_secs(60))));
    }
    settle();
    let p0 = runtime::stats().polls;
    let busy = idle_passes();
    let polled = runtime::stats().polls - p0;
    for h in &hs {
        h.abort();
    }
    drop(hs);
    // The aborted tasks are dropped by the next passes (2 ticks of them
    // each).
    for _ in 0..5000 {
        if tasks() == 0 {
            break;
        }
        runtime::poll();
    }
    r.check(
        polled == 0 && busy <= empty * 2 + 2 && tasks() == 0 && runtime::stats().timers == 0,
        "idle pass x300",
        format_args!("200 passes: {}t with no task, {}t with 300 asleep, tasks polled {}; left {} timers {}", empty, busy, polled, tasks(), runtime::stats().timers),
    );

    // 8. 1500 tasks (3 yields and a sleep of 0..300 ms each), then 1000
    // sleeps queued with descending deadlines.
    let slots0 = runtime::stats().slots;
    let start = Instant::now();
    let fin = Rc::new(Cell::new(0u32));
    let mut hs = Vec::with_capacity(1500);
    for i in 0..1500u32 {
        let f = fin.clone();
        hs.push(spawn_local(async move {
            for _ in 0..3 {
                yield_now().await;
            }
            sleep(ms((i % 300) as u64)).await;
            f.set(f.get() + 1);
        }));
    }
    let spawn_ms = start.elapsed().as_millis() as u32;
    block_on(async {
        for h in hs {
            let _ = h.await;
        }
    });
    let many_ms = start.elapsed().as_millis() as u32;
    let start = Instant::now();
    let fired = Rc::new(Cell::new(0u32));
    let mut hs = Vec::with_capacity(1000);
    for i in 0..1000u32 {
        let f = fired.clone();
        hs.push(spawn_local(async move {
            sleep(ms(450 - (i % 250) as u64)).await;
            f.set(f.get() + 1);
        }));
    }
    let spawn2_ms = start.elapsed().as_millis() as u32;
    block_on(async {
        for h in hs {
            let _ = h.await;
        }
    });
    let sleeps_ms = start.elapsed().as_millis() as u32;
    let st = runtime::stats();
    r.check(
        fin.get() == 1500 && fired.get() == 1000 && st.slots == slots0 && st.timers == 0 && tasks() == 0,
        "1500 tasks, 1000 sleeps",
        format_args!(
            "{} tasks in {} ms (spawning {} ms); {} sleeps (200..450 ms) in {} ms (spawning {} ms); slots {} timers {} polls {}",
            fin.get(),
            many_ms,
            spawn_ms,
            fired.get(),
            sleeps_ms,
            spawn2_ms,
            st.slots,
            st.timers,
            st.polls
        ),
    );

    // 9. Folders.
    let mut sub = String::from(dir);
    sub.push(':');
    if !sub.contains(':') || sub.find(':') == Some(sub.len() - 1) {
        // "RG Dir:" alone would name a volume: from the default folder.
        sub.insert(0, ':');
    }
    let mut inner = sub.clone();
    inner.push_str("inner");
    let _ = block_on(fs::remove_file(inner.as_str()));
    let _ = block_on(fs::remove_dir(dir));
    let made = block_on(fs::create_dir(dir));
    match made {
        Err(e) if e.kind() == ErrorKind::Unsupported => {
            // MFS (the 64K ROM, a 400K disk): no folders, and read_dir of a
            // folder path says NotFound.
            let e = block_on(async { fs::read_dir(sub.as_str()).next().await });
            r.check(
                matches!(e, Some(Err(ref e)) if e.kind() == ErrorKind::NotFound),
                "folders (MFS)",
                format_args!("create_dir Unsupported; read_dir {:?}", e.map(|x| x.map(|_| ()))),
            );
        }
        _ => {
            let listed = block_on(async {
                fs::write(inner.as_str(), b"in").await?;
                let mut names = Vec::new();
                let mut rd = fs::read_dir(sub.as_str());
                while let Some(e) = rd.next().await {
                    let e = e?;
                    names.push((String::from_utf8_lossy(e.name().as_bytes()).into_owned(), e.is_dir()));
                }
                // The parent lists the folder as a folder.
                let mut parent = sub.clone();
                parent.truncate(parent.len() - 1);
                let cut = parent.rfind(':').map_or(0, |i| i + 1);
                let dir_name = String::from(&parent[cut..]);
                parent.truncate(cut);
                let mut seen_dir = false;
                let mut rd = fs::read_dir(parent.as_str());
                while let Some(e) = rd.next().await {
                    let e = e?;
                    if e.name().as_bytes() == dir_name.as_bytes() {
                        seen_dir = e.is_dir();
                    }
                }
                let not_dir = fs::read_dir(inner.as_str()).next().await.map(|x| x.map(|_| ()).map_err(|e| e.kind()));
                fs::remove_file(inner.as_str()).await?;
                fs::remove_dir(dir).await?;
                Ok::<_, mac_toolbox_async::io::Error>((names, seen_dir, not_dir))
            });
            let ok = matches!(&listed, Ok((n, true, Some(Err(ErrorKind::NotADirectory)))) if n.len() == 1 && n[0].0 == "inner" && !n[0].1);
            r.check(ok && made.is_ok(), "folders", format_args!("create_dir {:?}; {:?}", made.map(|_| ()), listed));
        }
    }

    // 10. A copy-form write with memory short: take the heap down to 4 to
    // 8 KB in IoBuffers, then write 10 KB with write_at / write_all_at
    // (copies through the call's own buffer).
    // Only where the heap is whole already (PowerPC): on 68k, filling the
    // heap grows it to its limit, and this test's own stack (its report is
    // 5 KB of it) then runs into the heap (system error 28 on the Plus).
    // atk_small runs the same case on the 128K and the Plus.
    if mac_toolbox_core::mem::heap_growth_room() > 0 {
        r.check(true, "copy write, memory short", format_args!("not run: the heap can still grow (68k)"));
    } else {
        let data = vec![b'M'; 10240];
        let mut hold: Vec<IoBuffer> = Vec::with_capacity(4000);
        for size in [65536usize, 16384, 4096] {
            while hold.len() < hold.capacity() {
                match IoBuffer::new(size) {
                    Some(b) => hold.push(b),
                    None => break,
                }
            }
        }
        // One 4 KB block back: room for a smaller copy, not for 10 KB.
        hold.pop();
        let wrote = block_on(async {
            let mut f = File::create(a).await?;
            let mut first = 0;
            let w = f.write_at(0, &data).await;
            if let Ok(n) = w {
                first = n;
            }
            f.write_all_at(0, &data).await?;
            let len = f.len().await?;
            f.close().await?;
            Ok::<_, mac_toolbox_async::io::Error>((first, len))
        });
        let held = hold.len();
        drop(hold);
        r.check(
            matches!(wrote, Ok((n, 10240)) if n > 0),
            "copy write, memory short",
            format_args!("{:?} (first write_at, length) with {} buffers held", wrote, held),
        );
    }

    // 11. Notify and BufReader.
    let n = Rc::new(Notify::new());
    let hit = Rc::new(Cell::new(0u32));
    let mut hs = Vec::new();
    for _ in 0..3 {
        let (n, h) = (n.clone(), hit.clone());
        hs.push(spawn_local(async move {
            n.notified().await;
            h.set(h.get() + 1);
        }));
    }
    let got = block_on(async {
        yield_now().await;
        n.notify_one();
        sleep(ms(20)).await;
        let one = hit.get();
        n.notify_waiters();
        for h in hs {
            let _ = h.await;
        }
        let _ = fs::write(lines, b"one\ntwo two\nthree").await;
        let mut br: BufReader<File, 4> = BufReader::new(File::open_read(lines).await?);
        let mut got = Vec::new();
        loop {
            let mut s = String::new();
            if br.read_line(&mut s).await? == 0 {
                break;
            }
            got.push(s);
        }
        let _ = fs::remove_file(lines).await;
        Ok::<_, mac_toolbox_async::io::Error>((one, hit.get(), got))
    });
    r.check(
        matches!(&got, Ok((1, 3, l)) if l.len() == 3 && l[0] == "one\n" && l[1] == "two two\n" && l[2] == "three"),
        "Notify, BufReader",
        format_args!("{:?}", got),
    );

    let _ = block_on(fs::remove_file(a));
    let io = runtime::stats().io;
    r.check(
        io.in_flight == 0 && io.suspect == 0 && io.orphaned == io.reaped,
        "counters",
        format_args!("issued {} completed {} inline {} orphaned {} reaped {} suspect {}", io.issued, io.completed, io.inline, io.orphaned, io.reaped, io.suspect),
    );
    r.finish("AIO-REGRESS");
}
