//! aio_files: the asynchronous File Manager calls (`mac_toolbox_async::fs`),
//! with an allocator (`#[mac_main(with_alloc)]`). No `unsafe`.
//!
//! Checks: create (type and creator) and metadata; create again gives
//! AlreadyExists; `fs::write` and `fs::read`; `File` read_at / write_at /
//! len / set_len; sequential `AsyncReadExt` / `AsyncWriteExt`; the owned
//! forms with a `Vec` and a `Box<[u8]>`; rename and remove; a listing; a
//! 128 KB copy with the longest gap between two polls of a task that only
//! yields (the event loop's liveness); a write dropped in flight (reaped
//! after its completion); an open dropped in flight (the file it opened is
//! closed in the background: deleting it works); a `File` dropped without
//! `close` (closed in the background: deleting it works); the counters.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

mod common;

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::Cell;
use core::time::Duration;

use common::Report;
use mac_toolbox_async::fs::{self, File};
use mac_toolbox_async::io::{AsyncReadExt, AsyncWriteExt, ErrorKind};
use mac_toolbox_async::time::{sleep, Instant};
use mac_toolbox_async::{block_on, runtime, select, spawn_local, yield_now, Either};
use mac_toolbox_macros::mac_main;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

const COPY: usize = 128 * 1024;
const CHUNK: usize = 8 * 1024;

/// A task that only yields: the longest time between two of its polls is
/// the longest the program went without a pass of its loop.
fn liveness() -> (Rc<Cell<bool>>, Rc<Cell<u32>>, Rc<Cell<u32>>, mac_toolbox_async::JoinHandle<()>) {
    let stop = Rc::new(Cell::new(false));
    let gap = Rc::new(Cell::new(0u32));
    let polls = Rc::new(Cell::new(0u32));
    let (s, g, p) = (stop.clone(), gap.clone(), polls.clone());
    let h = spawn_local(async move {
        let mut last = common::ticks();
        while !s.get() {
            yield_now().await;
            let now = common::ticks();
            g.set(g.get().max(now.wrapping_sub(last)));
            p.set(p.get() + 1);
            last = now;
        }
    });
    (stop, gap, polls, h)
}

#[mac_main(with_alloc)]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut r = Report::new(mac_toolbox_core::p!("aio_files"));
    let st = runtime::stats();
    r.line(format_args!("env tm {} wne {} wake {}", st.time_manager as u8, st.wait_next_event as u8, st.wakes_process as u8));
    let (mut b1, mut b2, mut b3, mut b4) = ([0u8; 64], [0u8; 64], [0u8; 64], [0u8; 64]);
    let a = r.path("AIO A", &mut b1);
    let b = r.path("AIO B", &mut b2);
    let c = r.path("AIO C", &mut b3);
    let vol = r.path("", &mut b4);
    block_on(sleep(Duration::from_secs(2)));
    for p in [a, b, c] {
        let _ = block_on(fs::remove_file(p));
    }

    // create, metadata, create again.
    let m = block_on(async {
        fs::create(a, *b"MTBA", *b"TEST").await?;
        let m = fs::metadata(a).await?;
        let again = fs::create(a, *b"MTBA", *b"TEST").await.err().map(|e| e.kind());
        Ok::<_, mac_toolbox_async::io::Error>((m, again))
    });
    r.check(
        matches!(&m, Ok((m, Some(ErrorKind::AlreadyExists))) if m.file_type == *b"TEST" && m.creator == *b"MTBA" && m.len == 0),
        "create+metadata",
        format_args!("{:?}", m.as_ref().map(|(m, e)| (m.len, m.file_type, e))),
    );

    // fs::write / fs::read.
    let text = b"The quick brown fox jumps over the lazy dog.\r";
    let rw = block_on(async {
        fs::write(b, text).await?;
        fs::read(b).await
    });
    r.check(matches!(&rw, Ok(v) if v.as_slice() == text), "write+read", format_args!("{:?}", rw.as_ref().map(|v| v.len())));

    // File calls.
    let fc = block_on(async {
        let mut f = File::open(a).await?;
        let n = f.write_at(0, b"0123456789").await?;
        let n2 = f.write_at(100, b"tail").await?;
        let len = f.len().await?;
        let mut buf = [0u8; 4];
        let got = f.read_at(100, &mut buf).await?;
        let end = f.read_at(104, &mut buf).await?;
        f.set_len(5).await?;
        let len2 = f.len().await?;
        f.close().await?;
        Ok::<_, mac_toolbox_async::io::Error>((n, n2, len, got, buf, end, len2))
    });
    r.check(
        matches!(fc, Ok((10, 4, 104, 4, ref t, 0, 5)) if t == b"tail"),
        "file calls",
        format_args!("{:?}", fc),
    );

    // Sequential AsyncRead / AsyncWrite.
    let seq = block_on(async {
        let mut f = File::create(c).await?;
        for i in 0..20u8 {
            f.write_all(&[b'a' + i; 100]).await?;
        }
        f.close().await?;
        let mut f = File::open_read(c).await?;
        let mut v = Vec::new();
        let n = f.read_to_end(&mut v).await?;
        let mut exact = [0u8; 10];
        f.set_position(195);
        f.read_exact(&mut exact).await?;
        f.close().await?;
        Ok::<_, mac_toolbox_async::io::Error>((n, v.iter().filter(|b| **b == b'k').count(), exact))
    });
    r.check(
        matches!(seq, Ok((2000, 100, ref e)) if e == b"bbbbbccccc"),
        "AsyncRead+Write",
        format_args!("{:?}", seq.as_ref().map(|s| (s.0, s.1))),
    );

    // Owned buffers.
    let own = block_on(async {
        let mut f = File::open(c).await?;
        let data: Vec<u8> = (0..3000u32).map(|i| (i % 251) as u8).collect();
        let (n, data) = f.write_owned(0, data).await;
        let n = n?;
        let (m, back) = f.read_owned(0, Vec::with_capacity(4000)).await;
        let m = m?;
        let boxed: Box<[u8]> = vec![7u8; 100].into_boxed_slice();
        let (k, _boxed) = f.write_owned(3000, boxed).await;
        let k = k?;
        f.close().await?;
        Ok::<_, mac_toolbox_async::io::Error>((n, m, back[..3000] == data[..], k))
    });
    r.check(matches!(own, Ok((3000, 3000, true, 100))), "owned buffers", format_args!("{:?}", own));

    // Rename, remove, NotFound.
    let mut db = [0u8; 64];
    let d = r.path("AIO D", &mut db);
    let rn = block_on(async {
        fs::rename(c, d).await?;
        let m = fs::metadata(d).await?;
        fs::remove_file(d).await?;
        let gone = fs::metadata(d).await.err().map(|e| e.kind());
        Ok::<_, mac_toolbox_async::io::Error>((m.len, gone))
    });
    r.check(matches!(rn, Ok((3100, Some(ErrorKind::NotFound)))), "rename+remove", format_args!("{:?}", rn));

    // Listing.
    let names = block_on(async {
        let mut rd = fs::read_dir(vol);
        let mut n = 0;
        let (mut seen_a, mut seen_b) = (false, false);
        while let Some(e) = rd.next().await {
            let e = e?;
            n += 1;
            seen_a |= e.name().as_bytes() == b"AIO A";
            seen_b |= e.name().as_bytes() == b"AIO B";
        }
        Ok::<_, mac_toolbox_async::io::Error>((n, seen_a, seen_b))
    });
    r.check(matches!(names, Ok((n, true, true)) if n >= 2), "read_dir", format_args!("{:?}", names));

    // 128 KB copy while a task only yields.
    // The data is made first: 8192 divisions take the 68000 about 12 ticks.
    let chunk: Vec<u8> = (0..CHUNK).map(|i| (i % 253) as u8).collect();
    let (stop, gap, polls, h) = liveness();
    let t = Instant::now();
    let b0 = runtime::stats();
    let copy = block_on(async {
        let mut src = File::create(a).await?;
        let mut pos = 0u32;
        while (pos as usize) < COPY {
            src.write_all_at(pos, &chunk).await?;
            pos += CHUNK as u32;
        }
        src.close().await?;
        let mut src = File::open_read(a).await?;
        let mut dst = File::create(b).await?;
        let mut buf = vec![0u8; CHUNK];
        let mut pos = 0u32;
        loop {
            let n = src.read_at(pos, &mut buf).await?;
            if n == 0 {
                break;
            }
            dst.write_all_at(pos, &buf[..n]).await?;
            pos += n as u32;
        }
        src.close().await?;
        let len = dst.len().await?;
        dst.close().await?;
        Ok::<_, mac_toolbox_async::io::Error>(len)
    });
    let took = t.elapsed().as_millis() as u32;
    stop.set(true);
    block_on(h).ok();
    let b1s = runtime::stats();
    // QEMU completes the calls inside their traps: the cooperative budget
    // makes the yields. The Plus's floppy is really asynchronous.
    let bound = if b1s.time_manager { 2 } else { 6 };
    r.check(
        matches!(copy, Ok(n) if n as usize == COPY) && gap.get() <= bound,
        "copy 128K",
        format_args!(
            "{:?} {} ms, longest gap {}t (bound {}t), longest in a trap {}t, yields {}, inline {} budget stops {}",
            copy,
            took,
            gap.get(),
            bound,
            b1s.io.max_trap_ticks,
            polls.get(),
            b1s.io.inline - b0.io.inline,
            b1s.budget_stops - b0.budget_stops
        ),
    );

    // A 4 KB write and read with the loop's passes counted (the Plus's
    // floppy: really asynchronous).
    let (stop, gap, polls, h) = liveness();
    let t0 = common::ticks();
    let small = block_on(async {
        let mut f = File::create(c).await?;
        let n = f.write_at(0, &[0x33u8; 4096]).await?;
        let mut back = [0u8; 4096];
        let m = f.read_at(0, &mut back).await?;
        f.close().await?;
        Ok::<_, mac_toolbox_async::io::Error>((n, m, back.iter().all(|b| *b == 0x33)))
    });
    let took = common::ticks().wrapping_sub(t0);
    stop.set(true);
    block_on(h).ok();
    r.check(
        matches!(small, Ok((4096, 4096, true))) && gap.get() <= 6,
        "4K write+read",
        format_args!("{}t, yields {}, longest gap {}t", took, polls.get(), gap.get()),
    );

    // A copy-form write dropped in flight: the File keeps the call (its
    // data is in the operation's own buffer) and finishes it before its
    // next call.
    let dropped = block_on(async {
        let mut f = File::open(c).await?;
        let r = select(f.write_at(0, &[1u8; 4096]), sleep(ms(1))).await;
        let was_pending = matches!(r, Either::Right(()));
        let in_flight = runtime::stats().io.in_flight;
        let mut back = [0u8; 16];
        let n = f.read_at(4080, &mut back).await?;
        f.close().await?;
        Ok::<_, mac_toolbox_async::io::Error>((was_pending, in_flight, n, back == [1u8; 16]))
    });
    let io = runtime::stats().io;
    r.check(
        matches!(dropped, Ok((_, _, 16, true))) && io.in_flight == 0,
        "drop write",
        format_args!("{:?} (pending at the drop, in flight then, read after, data right)", dropped),
    );

    // An owned write dropped in flight: the operation is orphaned and freed
    // after its completion.
    let o0 = runtime::stats().io;
    let dropped = block_on(async {
        let mut f = File::open(c).await?;
        let r = select(f.write_owned(0, vec![2u8; 8192]), sleep(ms(1))).await;
        let was_pending = matches!(r, Either::Right(()));
        // Just after the drop: an operation still in flight is orphaned now; one that is not
        // finished between the timer's wake-up and the drop (QEMU's disks finish at once).
        let at_drop = runtime::stats().io;
        let finished_first = at_drop.in_flight == 0 && at_drop.orphaned == o0.orphaned;
        let t = Instant::now();
        while runtime::stats().io.in_flight > 0 && t.elapsed() < Duration::from_secs(5) {
            sleep(ms(10)).await;
        }
        let reap = (t.elapsed().as_millis() as u32 * 3) / 50;
        f.close().await?;
        Ok::<_, mac_toolbox_async::io::Error>((was_pending, reap, finished_first))
    });
    let o1 = runtime::stats().io;
    match dropped {
        Ok((true, _, true)) => r.check(
            o1.orphaned == o0.orphaned && o1.reaped == o1.orphaned && o1.in_flight == 0,
            "drop owned write",
            format_args!("finished before the drop: nothing to orphan (orphaned {} reaped {})", o1.orphaned, o1.reaped),
        ),
        Ok((true, reap, false)) => r.check(
            o1.orphaned > o0.orphaned && o1.reaped == o1.orphaned && o1.in_flight == 0,
            "drop owned write",
            format_args!("reaped {}t after the drop (orphaned {} reaped {})", reap, o1.orphaned, o1.reaped),
        ),
        Ok((false, _, _)) => r.check(true, "drop owned write", format_args!("completed inside its trap: nothing in flight to drop")),
        Err(e) => r.check(false, "drop owned write", format_args!("{:?}", e)),
    }

    // An open dropped in flight (queued behind a long write on another
    // file, where calls are really asynchronous): what it opened is closed
    // in the background.
    let o0 = runtime::stats().io;
    let dropped_open = block_on(async {
        let long = spawn_local({
            let mut ab = [0u8; 64];
            let a = alloc::string::String::from(r_path(&mut ab, "AIO A"));
            async move {
                let mut f = File::open(a.as_str()).await?;
                let (n, _) = f.write_owned(0, vec![3u8; 32 * 1024]).await;
                f.close().await?;
                n
            }
        });
        yield_now().await;
        let r = select(File::open(c), yield_now()).await;
        let was_pending = matches!(r, Either::Right(()));
        drop(r);
        let _ = long.await;
        let t = Instant::now();
        while runtime::stats().io.in_flight > 0 && t.elapsed() < Duration::from_secs(5) {
            sleep(ms(10)).await;
        }
        // Closed: it can be deleted (an open file cannot: fBsyErr).
        let removed = fs::remove_file(c).await;
        Ok::<_, mac_toolbox_async::io::Error>((was_pending, removed))
    });
    let o1 = runtime::stats().io;
    r.check(
        matches!(dropped_open, Ok((_, Ok(())))),
        "drop open",
        format_args!(
            "{:?} (pending at the drop, removed after) orphaned {}",
            dropped_open,
            o1.orphaned - o0.orphaned
        ),
    );

    // A File dropped without close.
    let dropped_file = block_on(async {
        let mut f = File::open(b).await?;
        let mut x = [0u8; 16];
        f.read_at(0, &mut x).await?;
        drop(f);
        let t = Instant::now();
        while runtime::stats().io.in_flight > 0 && t.elapsed() < Duration::from_secs(5) {
            sleep(ms(10)).await;
        }
        fs::remove_file(b).await
    });
    r.check(dropped_file.is_ok(), "drop File", format_args!("{:?}", dropped_file));
    let _ = block_on(fs::remove_file(a));

    let st = runtime::stats();
    let io = st.io;
    r.check(
        io.in_flight == 0 && io.issued == io.completed && io.orphaned == io.reaped && io.suspect == 0,
        "counters",
        format_args!(
            "issued {} completed {} inline {} orphaned {} reaped {} suspect {} max wake {}t passes {}",
            io.issued, io.completed, io.inline, io.orphaned, io.reaped, io.suspect, io.max_wake_ticks, st.passes
        ),
    );
    r.finish("AIO-FILES");
}

/// `std-test:NAME` when that volume is there (as `Report::path`).
fn r_path<'a>(buf: &'a mut [u8; 64], name: &'a str) -> &'a str {
    let std_test = mac_toolbox_core::files::file_info(mac_toolbox_core::p!("std-test:"), 0)
        .map_or_else(|e| e.code() != -35, |_| true);
    if !std_test {
        return name;
    }
    let pre = b"std-test:";
    buf[..pre.len()].copy_from_slice(pre);
    buf[pre.len()..pre.len() + name.len()].copy_from_slice(name.as_bytes());
    core::str::from_utf8(&buf[..pre.len() + name.len()]).unwrap_or(name)
}
