//! aio_net: asynchronous TCP over Open Transport and over MacTCP (the
//! runner's host server at 10.0.2.2:47652 sends "hello from the host\r\n",
//! then echoes). An allocator (`#[mac_main(with_alloc)]`); no `unsafe`.
//!
//! For each stack the Mac has (forced in turn with the hidden
//! `net::__use_stack`; a program does not name the stack):
//! connect and greeting (`read_until`); 50 echo round trips (each timed);
//! a read dropped while in flight, then the next read gets the data;
//! a stream dropped while its read is in flight (nothing left in flight);
//! `timeout` on a read that gets nothing (TimedOut, and the stream still
//! works after); a connection to a closed port (ConnectionRefused); an
//! orderly `shutdown`; a `timeout` on a connect to an address that does not
//! answer (it ends on time, and another task keeps running meanwhile: Open
//! Transport's connect used to block the program for 75 s); 8 KB of echoed
//! lines read a byte at a time while another task ticks (the cooperative
//! budget keeps it ticking). Without TCP/IP (the Quadra's CD system):
//! NetworkDown and the program goes on.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

mod common;

use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::Cell;
use core::time::Duration;

use common::{ticks, Report};
use mac_toolbox_async::io::{self, AsyncReadExt, ErrorKind};
use mac_toolbox_async::net::{self, Stack, TcpStream};
use mac_toolbox_async::time::{sleep, timeout, Elapsed};
use mac_toolbox_async::{block_on, runtime, select, spawn_local, Either};
use mac_toolbox_macros::mac_main;

const SERVER: &str = "10.0.2.2:47652";
const CLOSED: &str = "10.0.2.2:47653";
const ROUNDS: u32 = 50;
/// An address that does not answer (TEST-NET-1).
const SILENT: &str = "192.0.2.1:80";

/// A task that sleeps 17 ms at a time and keeps the longest gap (ticks)
/// between its wake-ups, until `stop`.
fn gap_ticker() -> (Rc<Cell<bool>>, Rc<Cell<u32>>, mac_toolbox_async::JoinHandle<()>) {
    let stop = Rc::new(Cell::new(false));
    let gap = Rc::new(Cell::new(0u32));
    let (s, g) = (stop.clone(), gap.clone());
    let h = spawn_local(async move {
        let mut last = ticks();
        while !s.get() {
            sleep(ms(17)).await;
            let now = ticks();
            g.set(g.get().max(now.wrapping_sub(last)));
            last = now;
        }
    });
    (stop, gap, h)
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

async fn line(s: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut v = Vec::new();
    timeout(Duration::from_secs(10), s.read_until(b'\n', &mut v)).await.map_err(io::Error::from)??;
    Ok(v)
}

fn run(r: &mut Report, stack: Stack) {
    let tag = match stack {
        Stack::OpenTransport => "OT",
        Stack::MacTcp => "MacTCP",
    };
    r.line(format_args!("-- {}", tag));

    // Connect and greeting.
    let t0 = ticks();
    let conn = block_on(timeout(Duration::from_secs(10), TcpStream::connect(SERVER)));
    let connect_t = ticks().wrapping_sub(t0);
    let mut s = match conn {
        Ok(Ok(s)) => s,
        other => {
            r.check(false, tag, format_args!("connect {:?}", other.map(|x| x.err())));
            return;
        }
    };
    let t1 = ticks();
    let g = block_on(line(&mut s));
    let greet_t = ticks().wrapping_sub(t1);
    r.check(
        s.stack() == stack && matches!(&g, Ok(v) if v.as_slice() == b"hello from the host\r\n") && connect_t <= 30,
        "connect+greeting",
        format_args!("{} connect {}t greeting {}t {:?}", tag, connect_t, greet_t, g.as_ref().map(|v| v.len())),
    );

    // 50 echo round trips. A late one passes only when the system overslept
    // WaitNextEvent meanwhile (Mac OS 9 under QEMU: it can return well after
    // both its timeout and our WakeUpProcess), shown as OVERSLEPT.
    let os0 = runtime::stats().long_oversleeps;
    let w0 = runtime::stats().io;
    let mut late = 0u32;
    let mut max_rt = 0u32;
    let mut ok = 0u32;
    for i in 0..ROUNDS {
        let msg = [b'a' + (i % 26) as u8, b'0' + (i % 10) as u8, b'\r', b'\n'];
        let t = ticks();
        let echoed = block_on(async {
            s.write_all(&msg).await?;
            let mut back = [0u8; 4];
            timeout(Duration::from_secs(5), s.read_exact(&mut back)).await.map_err(io::Error::from)??;
            Ok::<_, io::Error>(back)
        });
        let rt = ticks().wrapping_sub(t);
        max_rt = max_rt.max(rt);
        if rt > 2 {
            late += 1;
        }
        if echoed == Ok(msg) {
            ok += 1;
        }
    }
    let st = runtime::stats();
    let w1 = st.io;
    let overslept = st.long_oversleeps - os0;
    r.check(
        ok == ROUNDS && (late == 0 || overslept >= late),
        "echo x50",
        format_args!(
            "{} {}/{} right, slowest {}t, over 2t {}, completion-to-task max {}t late {}, oversleeps {} (max {}t asked {}t){}",
            tag,
            ok,
            ROUNDS,
            max_rt,
            late,
            w1.max_wake_ticks,
            w1.late_wakes - w0.late_wakes,
            overslept,
            st.max_oversleep,
            st.max_oversleep_asked,
            if late > 0 && overslept >= late { " OVERSLEPT" } else { "" }
        ),
    );

    // 8 KB of echoed lines, read a byte at a time once they have all come
    // (they wait in the stack's buffer), while another task ticks: the
    // reads take from the cooperative budget, so the ticker keeps running.
    let line64 = {
        let mut l = [b'x'; 64];
        l[62] = b'\r';
        l[63] = b'\n';
        l
    };
    let os0 = runtime::stats().long_oversleeps;
    let drained = block_on(async {
        for _ in 0..128 {
            s.write_all(&line64).await?;
        }
        sleep(ms(1500)).await;
        let (stop, gap, h) = gap_ticker();
        let t = ticks();
        let mut lines = 0u32;
        while lines < 128 {
            let mut v = Vec::new();
            timeout(Duration::from_secs(10), s.read_until(b'\n', &mut v)).await.map_err(io::Error::from)??;
            if v.as_slice() != line64 {
                break;
            }
            lines += 1;
        }
        let took = ticks().wrapping_sub(t);
        stop.set(true);
        let _ = h.await;
        Ok::<_, io::Error>((lines, took, gap.get()))
    });
    let overslept = runtime::stats().long_oversleeps - os0;
    r.check(
        matches!(drained, Ok((128, _, g)) if g <= 6 || overslept > 0),
        "8 KB bytewise + ticker",
        format_args!("{} {:?} (lines, ticks, ticker's longest gap); oversleeps {}", tag, drained, overslept),
    );

    // A read dropped while in flight; the data comes with the next read.
    let kept = block_on(async {
        let mut b = [0u8; 16];
        let first = select(s.read(&mut b), sleep(ms(50))).await;
        let pending = matches!(first, Either::Right(()));
        let in_flight = s.__read_in_flight();
        s.write_all(b"ping\r\n").await?;
        let got = line(&mut s).await?;
        Ok::<_, io::Error>((pending, in_flight, got))
    });
    r.check(
        matches!(&kept, Ok((true, _, v)) if v.as_slice() == b"ping\r\n"),
        "dropped read",
        format_args!("{} {:?}", tag, kept.as_ref().map(|k| (k.0, k.1, k.2.len()))),
    );

    // A connect to an address that does not answer, under an 800 ms
    // timeout, while another task ticks.
    let os0 = runtime::stats().long_oversleeps;
    let (stop, gap, h) = gap_ticker();
    let t = ticks();
    let silent = block_on(timeout(ms(800), TcpStream::connect(SILENT)));
    let took = ticks().wrapping_sub(t);
    stop.set(true);
    let _ = block_on(h);
    let overslept = runtime::stats().long_oversleeps - os0;
    let in_flight = runtime::stats().io.in_flight;
    r.check(
        matches!(silent, Err(Elapsed)) && took <= 72 && (gap.get() <= 6 || overslept > 0),
        "connect timeout",
        format_args!(
            "{} {:?} after {}t, ticker's longest gap {}t, oversleeps {}, in flight {}",
            tag,
            silent.as_ref().map(|c| c.as_ref().err().copied()),
            took,
            gap.get(),
            overslept,
            in_flight
        ),
    );

    // Timeout on a read that gets nothing; the stream works after.
    let to = block_on(async {
        let mut b = [0u8; 8];
        let r = timeout(ms(500), s.read(&mut b)).await;
        s.write_all(b"after\r\n").await?;
        let got = line(&mut s).await?;
        Ok::<_, io::Error>((r.map(|x| x.ok()), got))
    });
    r.check(
        matches!(&to, Ok((Err(Elapsed), v)) if v.as_slice() == b"after\r\n"),
        "read timeout",
        format_args!(
            "{} {:?} then {:?}; as io::Error: {:?}",
            tag,
            to.as_ref().map(|t| t.0.is_err()),
            to.as_ref().map(|t| t.1.len()),
            io::Error::from(Elapsed).kind()
        ),
    );

    // Orderly shutdown.
    let sd = block_on(async {
        s.shutdown().await?;
        let mut b = [0u8; 8];
        // The host closes in turn: end of stream.
        timeout(Duration::from_secs(5), s.read(&mut b)).await.map_err(io::Error::from)?
    });
    drop(s);
    r.check(matches!(sd, Ok(0)), "shutdown", format_args!("{} {:?}", tag, sd));

    // A stream dropped while its read is in flight.
    let dropped = block_on(async {
        let mut s = TcpStream::connect(SERVER).await?;
        let _ = line(&mut s).await?;
        let mut b = [0u8; 16];
        let _ = select(s.read(&mut b), sleep(ms(50))).await;
        let in_flight = s.__read_in_flight();
        drop(s);
        sleep(ms(100)).await;
        Ok::<_, io::Error>((in_flight, runtime::stats().io.in_flight))
    });
    r.check(
        matches!(dropped, Ok((_, 0))),
        "drop stream",
        format_args!("{} {:?} (read in flight at the drop, calls in flight after)", tag, dropped),
    );

    // A closed port.
    let t = ticks();
    let refused = block_on(timeout(Duration::from_secs(20), TcpStream::connect(CLOSED)));
    let took = ticks().wrapping_sub(t);
    let kind = match &refused {
        Ok(Err(e)) => Some(e.kind()),
        _ => None,
    };
    r.check(
        kind == Some(ErrorKind::ConnectionRefused),
        "refused",
        format_args!("{} {:?} code {:?} after {}t", tag, kind, refused.as_ref().ok().and_then(|x| x.as_ref().err()).and_then(|e| e.os_error()), took),
    );
}

#[mac_main(with_alloc)]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut r = Report::new(mac_toolbox_core::p!("aio_net"));
    let st = runtime::stats();
    r.line(format_args!("env tm {} wne {} wake {}", st.time_manager as u8, st.wait_next_event as u8, st.wakes_process as u8));
    block_on(sleep(Duration::from_secs(2)));

    let chosen = net::stack();
    r.line(format_args!("chosen stack {:?}", chosen));
    let mut ran = 0;
    for stack in [Stack::OpenTransport, Stack::MacTcp] {
        if net::__use_stack(Some(stack)) {
            run(&mut r, stack);
            ran += 1;
        } else {
            r.line(format_args!("{:?}: not on this Mac", stack));
        }
    }
    net::__use_stack(None);
    if ran == 0 {
        let e = block_on(TcpStream::connect(SERVER)).err().map(|e| e.kind());
        r.check(e == Some(ErrorKind::NetworkDown) && chosen.is_none(), "no TCP/IP", format_args!("{:?}", e));
    }
    let io = runtime::stats().io;
    r.check(
        io.in_flight == 0 && io.suspect == 0 && io.orphaned == io.reaped,
        "counters",
        format_args!(
            "issued {} completed {} inline {} orphaned {} reaped {} suspect {} max wake {}t late {}",
            io.issued, io.completed, io.inline, io.orphaned, io.reaped, io.suspect, io.max_wake_ticks, io.late_wakes
        ),
    );
    r.finish("AIO-NET");
}
