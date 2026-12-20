//! aio_exit: the program ends while a timer is armed and a 32 KB write is in
//! flight. No allocator, no `unsafe`.
//!
//! A task quits the program (`processes::exit_to_shell`, what a Quit command
//! does) as soon as the write has been handed to the File Manager, while
//! another task sleeps 20 s (the Time Manager task armed where there is
//! one). Built with `AIO_EXIT_PANIC=1` the task panics there instead (the
//! panic handler without the alert ends the program the same way).
//!
//! The layer's exit hook (`aio::shutdown`, registered at its start) must
//! take the Time Manager task out and wait for the write before the
//! application heap goes. This program's own exit hook, registered before
//! the layer's and so run after it, writes `std-result.txt`: the task
//! removed, nothing in flight, nothing given up, the file either complete
//! or a valid prefix, then the marker `AIO-EXIT passed/checks PASS`. The
//! runner's screenshot shows the Finder back (no system error).

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

mod common;

use core::pin::pin;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use core::time::Duration;

use common::Report;
use mac_toolbox_async::fs::File;
use mac_toolbox_async::io::IoBuffer;
use mac_toolbox_async::time::sleep;
use mac_toolbox_async::{block_on, runtime, yield_now, Executor};
use mac_toolbox_core::{files, p, processes};
use mac_toolbox_macros::mac_main;

const LEN: usize = 32 * 1024;
const PANIC: bool = option_env!("AIO_EXIT_PANIC").is_some();

fn pattern(i: usize) -> u8 {
    (i as u8) ^ ((i >> 9) as u8)
}

/// What the program saw before it ended: the write in flight (1) or done
/// inside its trap (2); the timer queued (1).
static IN_FLIGHT_AT_EXIT: AtomicU32 = AtomicU32::new(0);
static TIMER_AT_EXIT: AtomicU32 = AtomicU32::new(0);
static TM_AT_EXIT: AtomicU32 = AtomicU32::new(0);

fn after_exit() {
    let mut r = Report::new(p!("aio_exit"));
    let st = runtime::stats();
    r.line(format_args!("ended by {}", if PANIC { "a panic" } else { "exit_to_shell" }));
    r.line(format_args!(
        "before: write {} timer queued {} Time Manager task {}",
        match IN_FLIGHT_AT_EXIT.load(Relaxed) {
            1 => "in flight",
            2 => "done inside its trap",
            _ => "not started",
        },
        TIMER_AT_EXIT.load(Relaxed),
        TM_AT_EXIT.load(Relaxed)
    ));
    r.check(!st.time_manager_task, "Time Manager task removed", format_args!("installed {}", st.time_manager_task as u8));
    r.check(
        st.io.in_flight == 0 && mac_toolbox_base_left() == 0,
        "io drained",
        format_args!("in flight {} given up {} issued {} completed {}", st.io.in_flight, mac_toolbox_base_left(), st.io.issued, st.io.completed),
    );
    // The file: complete, or a prefix of whole writes.
    let mut name = mac_toolbox_core::strings::Pstr255::new();
    let mut nb = [0u8; 64];
    name.push_bytes(r.path("AIO Exit", &mut nb).as_bytes());
    let got = files::File::open(&name, 0).and_then(|mut f| {
        let len = f.len()?;
        let mut buf = [0u8; 512];
        let mut bad = 0u32;
        let mut pos = 0usize;
        while pos < len as usize {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            bad += buf[..n].iter().enumerate().filter(|(i, b)| **b != pattern(pos + i)).count() as u32;
            pos += n;
        }
        let _ = f.close();
        Ok((len, bad))
    });
    r.check(
        matches!(got, Ok((len, 0)) if len as usize == LEN || (len as usize) < LEN),
        "file",
        format_args!("{:?} (length, wrong bytes)", got.map_err(|e| e.code())),
    );
    let _ = files::delete(&name, 0);
    r.finish("AIO-EXIT");
}

/// The count of calls `aio::shutdown` gave up on.
fn mac_toolbox_base_left() -> u32 {
    runtime::shutdown_left()
}

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    // Before the layer starts: hooks run last first, so this one runs after
    // the layer's `shutdown`.
    processes::at_exit(after_exit);
    let std_test = files::file_info(p!("std-test:"), 0).map_or_else(|e| e.code() != -35, |_| true);
    let path = if std_test { "std-test:AIO Exit" } else { "AIO Exit" };
    let mut buf = IoBuffer::new(LEN);
    if let Some(b) = buf.as_mut() {
        b.as_mut_slice().iter_mut().enumerate().for_each(|(i, x)| *x = pattern(i));
    }
    let file = block_on(File::create(path));

    let sleeper = pin!(async {
        sleep(Duration::from_secs(20)).await;
    });
    let quitter = pin!(async {
        let (Some(buf), Ok(mut f)) = (buf.take(), file) else { return };
        let write = f.write_owned(0, buf);
        let mut write = pin!(write);
        // Poll it once (it starts the call), then end the program.
        let started = core::future::poll_fn(|cx| core::task::Poll::Ready(write.as_mut().poll(cx).is_ready())).await;
        IN_FLIGHT_AT_EXIT.store(if started { 2 } else { 1 }, Relaxed);
        yield_now().await;
        let st = runtime::stats();
        TIMER_AT_EXIT.store(st.timers, Relaxed);
        TM_AT_EXIT.store(st.time_manager_task as u32, Relaxed);
        if PANIC {
            panic!("aio_exit: a panic with a write in flight");
        }
        processes::exit_to_shell();
    });
    let mut ex = Executor::<2>::new();
    let _ = ex.spawn(sleeper);
    let _ = ex.spawn(quitter);
    ex.run();
}

use core::future::Future;
