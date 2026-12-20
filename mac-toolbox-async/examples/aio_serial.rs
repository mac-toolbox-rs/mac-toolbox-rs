//! aio_serial: the Serial Driver asynchronously, on the modem port with the
//! SCC's local loop-back on (what is sent comes back). No allocator, no
//! `unsafe`.
//!
//! Checks: open and configure; a second open of the port refused
//! (ResourceBusy); 64 bytes written and read back (the read
//! waits for its completion routine); a 500 ms `timeout` on a read that gets nothing (TimedOut:
//! the read in flight is ended with `KillIO` when the timeout drops it);
//! the next read works; a 1 KB round trip in 128-byte pieces joined with a
//! ticker that keeps its time; the port dropped with a read in
//! flight; the counters (nothing in flight, every operation freed).

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

mod common;

use core::cell::Cell;
use core::future::poll_fn;
use core::time::Duration;

use common::{ticks, Report};
use mac_toolbox_async::io::{self, ErrorKind};
use mac_toolbox_async::serial::{Config, Port, Serial};
use mac_toolbox_async::time::{sleep, timeout, Elapsed};
use mac_toolbox_async::{block_on, join, runtime, select};
use mac_toolbox_macros::mac_main;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Reads until `buf` is full or `limit` passes.
async fn read_full(s: &mut Serial, buf: &mut [u8], limit: Duration) -> io::Result<usize> {
    let mut n = 0;
    let got = timeout(limit, async {
        while n < buf.len() {
            n += s.read(&mut buf[n..]).await?;
        }
        Ok::<_, io::Error>(())
    })
    .await;
    match got {
        Ok(Ok(())) | Err(Elapsed) => Ok(n),
        Ok(Err(e)) => Err(e),
    }
}

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut r = Report::new(mac_toolbox_core::p!("aio_serial"));
    let st = runtime::stats();
    r.line(format_args!("env tm {} wne {} wake {}", st.time_manager as u8, st.wait_next_event as u8, st.wakes_process as u8));

    let opened = block_on(Serial::open(Port::Modem, Config::new(9600)));
    let mut s = match opened {
        Ok(s) => s,
        Err(e) => {
            r.check(false, "open", format_args!("{:?}", e));
            r.finish("AIO-SERIAL");
            return;
        }
    };
    let looped = s.port().set_local_loopback(true);
    let _ = s.port().set_input_buffer(2048);
    r.check(looped.is_ok(), "open+loopback", format_args!("{:?}", looped));

    // A second open of the same port is refused (the two would share one
    // driver, and the first one's drop would close it under the second).
    let second = block_on(Serial::open(Port::Modem, Config::new(9600)));
    r.check(
        matches!(&second, Err(e) if e.kind() == ErrorKind::ResourceBusy),
        "second open refused",
        format_args!("{:?}", second.as_ref().map(|_| ()).map_err(|e| *e)),
    );
    drop(second);

    // 64 bytes: a write and a read joined.
    let mut msg = [0u8; 64];
    msg.iter_mut().enumerate().for_each(|(i, b)| *b = (i * 7 + 3) as u8);
    let t = ticks();
    let sent = block_on(s.write_all(&msg));
    let mut buf = [0u8; 64];
    let got = block_on(read_full(&mut s, &mut buf, Duration::from_secs(3)));
    let took = ticks().wrapping_sub(t);
    r.check(
        sent.is_ok() && matches!(got, Ok(64)) && buf == msg,
        "64 bytes back",
        format_args!("{:?} {:?} in {}t, equal {}", sent, got, took, buf == msg),
    );

    // Timeout on a silent port; the read in flight is killed.
    let i0 = runtime::stats().io;
    let t = ticks();
    let mut b = [0u8; 8];
    let to = block_on(timeout(ms(500), s.read(&mut b)));
    let took = ticks().wrapping_sub(t);
    block_on(sleep(ms(50)));
    let i1 = runtime::stats().io;
    r.check(
        matches!(to, Err(Elapsed)) && i1.in_flight == 0 && !s.__read_in_flight(),
        "read timeout",
        format_args!(
            "{:?} after {}t ({:?}); in flight after {}, orphaned {} reaped {}",
            to.map(|x| x.ok()),
            took,
            io::Error::from(Elapsed).kind() == ErrorKind::TimedOut,
            i1.in_flight,
            i1.orphaned - i0.orphaned,
            i1.reaped - i0.reaped
        ),
    );

    // The next read works.
    let next = block_on(async {
        s.write_all(b"again").await?;
        let mut b = [0u8; 5];
        let n = read_full(&mut s, &mut b, Duration::from_secs(2)).await?;
        Ok::<_, io::Error>((n, b))
    });
    r.check(matches!(next, Ok((5, ref b)) if b == b"again"), "read after kill", format_args!("{:?}", next.map(|x| x.0)));

    // 1 KB while a ticker runs, the write and the read joined.
    let mut big = [0u8; 1024];
    big.iter_mut().enumerate().for_each(|(i, b)| *b = (i * 13 + 1) as u8);
    let ticked = Cell::new(0u32);
    let mut back = [0u8; 1024];
    let t = ticks();
    let ((w, n), ()) = block_on(join(
        async {
            // Write in 128-byte pieces, each read back as it goes (the
            // driver's input buffer is 2 KB, so this is generous).
            let mut done = 0;
            let mut w = Ok(());
            while done < 1024 && w.is_ok() {
                w = s.write_all(&big[done..done + 128]).await;
                let m = read_full(&mut s, &mut back[done..done + 128], Duration::from_secs(2)).await.unwrap_or(0);
                if m < 128 {
                    break;
                }
                done += 128;
            }
            (w, done)
        },
        async {
            for _ in 0..10 {
                sleep(ms(30)).await;
                ticked.set(ticked.get() + 1);
            }
        },
    ));
    let took = ticks().wrapping_sub(t);
    r.check(
        w.is_ok() && n == 1024 && back == big && ticked.get() == 10,
        "1 KB + ticker",
        format_args!("{:?} {} bytes in {}t, equal {}, ticker {}", w, n, took, back == big, ticked.get()),
    );

    // Drop the port with a read in flight.
    let i0 = runtime::stats().io;
    let mut b = [0u8; 4];
    // `poll_read` (the `AsyncRead` form) leaves its one-byte request with
    // the port when it is not polled again; `read` would kill it at once.
    let _ = block_on(select(poll_fn(|cx| s.poll_read(cx, &mut b)), sleep(ms(50))));
    let pending = s.__read_in_flight();
    let _ = s.port().set_local_loopback(false);
    drop(s);
    block_on(sleep(ms(100)));
    let i1 = runtime::stats().io;
    r.check(
        pending && i1.in_flight == 0,
        "drop port",
        format_args!(
            "read in flight at the drop {}, in flight after {}, orphaned {} reaped {}",
            pending,
            i1.in_flight,
            i1.orphaned - i0.orphaned,
            i1.reaped - i0.reaped
        ),
    );

    let io = runtime::stats().io;
    r.check(
        io.in_flight == 0 && io.suspect == 0 && io.orphaned == io.reaped,
        "counters",
        format_args!(
            "issued {} completed {} inline {} orphaned {} reaped {} suspect {} max wake {}t",
            io.issued, io.completed, io.inline, io.orphaned, io.reaped, io.suspect, io.max_wake_ticks
        ),
    );
    r.finish("AIO-SERIAL");
}
