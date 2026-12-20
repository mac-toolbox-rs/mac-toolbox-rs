//! aio_tasks: tasks on the heap (`spawn_local`, an allocator without std:
//! `#[mac_main(with_alloc)]`). No `unsafe`.
//!
//! Checks: 40 tasks at once (more than the 32 static waker slots); abort
//! (the task's sleep leaves the queue, the handle gives `Cancelled`);
//! detach (a dropped handle's task runs on); a channel between tasks;
//! `block_on` called from inside a task; `join_all` of 20 sleeps; fairness:
//! a 50 ms interval keeps its time while another task makes 64 file writes
//! (which complete inside their trap on QEMU and so take from the
//! cooperative budget); the counters at the end.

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
use mac_toolbox_async::fs::File;
use mac_toolbox_async::sync::channel;
use mac_toolbox_async::time::{interval, sleep, Instant};
use mac_toolbox_async::{block_on, join_all, runtime, spawn_local, tasks, Cancelled};
use mac_toolbox_macros::mac_main;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[mac_main(with_alloc)]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut r = Report::new(mac_toolbox_core::p!("aio_tasks"));
    let st = runtime::stats();
    r.line(format_args!("env tm {} wne {} wake {}", st.time_manager as u8, st.wait_next_event as u8, st.wakes_process as u8));
    let mut nb = [0u8; 64];
    let data = r.path("AIO Tasks", &mut nb);
    block_on(sleep(Duration::from_secs(3)));

    // 40 tasks.
    let sum = Rc::new(Cell::new(0u32));
    let t = Instant::now();
    let handles: Vec<_> = (0..40u32)
        .map(|i| {
            let sum = sum.clone();
            spawn_local(async move {
                sleep(ms(20 * (i as u64 % 5))).await;
                sum.set(sum.get() + i);
                i
            })
        })
        .collect();
    let peak = runtime::stats().slots;
    let outs = block_on(async {
        let mut v = Vec::new();
        for h in handles {
            v.push(h.await);
        }
        v
    });
    let took = t.elapsed().as_millis() as u32;
    let all = outs.iter().enumerate().all(|(i, o)| *o == Ok(i as u32));
    r.check(
        all && sum.get() == 780 && peak >= 40 && tasks() == 0,
        "40 tasks",
        format_args!("sum {} slots at peak {} {} ms tasks left {}", sum.get(), peak, took, tasks()),
    );

    // Abort.
    let ran = Rc::new(Cell::new(false));
    let r2 = ran.clone();
    let h = spawn_local(async move {
        sleep(ms(2000)).await;
        r2.set(true);
    });
    let got = block_on(async {
        sleep(ms(50)).await;
        let queued = runtime::stats().timers;
        h.abort();
        let after = runtime::stats().timers;
        (h.await, queued, after)
    });
    r.check(
        got.0 == Err(Cancelled) && got.1 >= 1 && got.2 == 0 && !ran.get(),
        "abort",
        format_args!("{:?} timers {} -> {}", got.0, got.1, got.2),
    );

    // Detach.
    let ran = Rc::new(Cell::new(false));
    let r2 = ran.clone();
    drop(spawn_local(async move {
        sleep(ms(30)).await;
        r2.set(true);
    }));
    block_on(sleep(ms(100)));
    r.check(ran.get(), "detach", format_args!("ran {}", ran.get()));

    // Channel.
    let (tx, mut rx) = channel::<u32>();
    let producer = spawn_local(async move {
        for i in 0..10 {
            sleep(ms(10)).await;
            let _ = tx.send(i);
        }
    });
    let got = block_on(async {
        let mut v = Vec::new();
        while let Some(x) = rx.recv().await {
            v.push(x);
        }
        v
    });
    drop(producer);
    r.check(got == (0..10).collect::<Vec<_>>(), "channel", format_args!("{} messages", got.len()));

    // block_on inside a task: its own future runs, the other tasks wait.
    let other = Rc::new(Cell::new(0u32));
    let o2 = other.clone();
    let ticker = spawn_local(async move {
        for _ in 0..5 {
            sleep(ms(20)).await;
            o2.set(o2.get() + 1);
        }
    });
    let inner = block_on(spawn_local(async {
        let t = Instant::now();
        block_on(sleep(ms(60)));
        t.elapsed().as_millis() as u32
    }));
    block_on(ticker).ok();
    r.check(
        matches!(inner, Ok(ms) if ms >= 60) && other.get() == 5,
        "nested block_on",
        format_args!("{:?} ms, other task ticked {}", inner, other.get()),
    );

    // join_all of 20 sleeps.
    let os0 = runtime::stats().long_oversleeps;
    let t = Instant::now();
    let v = block_on(join_all((0..20u64).map(|i| async move {
        sleep(ms(100 + i)).await;
        i
    })));
    let took = t.elapsed().as_millis() as u32;
    let bound = if runtime::stats().time_manager { 250 } else { 300 };
    let over = runtime::stats().long_oversleeps > os0;
    r.check(
        v.len() == 20 && took >= 119 && (took <= bound || over),
        "join_all 20",
        format_args!("{} ms (bound {}){}", took, bound, if took > bound { " OVERSLEPT" } else { "" }),
    );

    // Fairness: an interval while another task writes.
    let late_max = Rc::new(Cell::new(0u32));
    let ticks_seen = Rc::new(Cell::new(0u32));
    let stop = Rc::new(Cell::new(false));
    let (lm, ts, sp) = (late_max.clone(), ticks_seen.clone(), stop.clone());
    let ticker = spawn_local(async move {
        let mut iv = interval(ms(50));
        while !sp.get() {
            let at = iv.tick().await;
            let late = (Instant::now() - at).as_millis() as u32;
            lm.set(lm.get().max(late));
            ts.set(ts.get() + 1);
        }
    });
    let b0 = runtime::stats();
    let t = Instant::now();
    let owned = alloc::string::String::from(data);
    let big = runtime::stats().time_manager;
    let expect = if big { 64 * 8192 } else { 64 * 512 };
    let writes = block_on(spawn_local(async move {
        let mut f = File::create(owned.as_str()).await?;
        // 512 B on a floppy (tick timers), 8 KB where calls complete inside
        // the trap (QEMU), so the writes outlast a few intervals.
        let size = if big { 8192 } else { 512 };
        let block = vec![0x5Au8; size];
        let mut n = 0;
        for i in 0..64u32 {
            n += f.write_at(i * size as u32, &block).await?;
        }
        f.close().await?;
        Ok::<_, mac_toolbox_async::io::Error>(n)
    }));
    let took = t.elapsed().as_millis() as u32;
    stop.set(true);
    block_on(ticker).ok();
    let b1 = runtime::stats();
    let os = b1.long_oversleeps > b0.long_oversleeps;
    let bound_ms = 34; // 2 ticks
    r.check(
        matches!(writes, Ok(Ok(n)) if n == expect) && (late_max.get() <= bound_ms || os || !b1.time_manager),
        "fairness",
        format_args!(
            "64 writes {} ms, interval ticked {} late max {} ms, inline {} budget stops {}, longest in a trap {}t{}",
            took,
            ticks_seen.get(),
            late_max.get(),
            b1.io.inline - b0.io.inline,
            b1.budget_stops - b0.budget_stops,
            b1.io.max_trap_ticks,
            if late_max.get() > bound_ms { " LATE" } else { "" }
        ),
    );
    let mut name = mac_toolbox_core::strings::Pstr255::new();
    name.push_bytes(data.as_bytes());
    let _ = mac_toolbox_core::files::delete(&name, 0);

    let st = runtime::stats();
    r.check(
        st.io.in_flight == 0 && st.slots == 0 && tasks() == 0 && st.timers == 0 && st.io.suspect == 0,
        "counters",
        format_args!(
            "slots {} tasks {} timers {} issued {} completed {} polls {} passes {} waits {} oversleep max {}t long {}",
            st.slots, tasks(), st.timers, st.io.issued, st.io.completed, st.polls, st.passes, st.waits, st.max_oversleep, st.long_oversleeps
        ),
    );
    r.finish("AIO-TASKS");
}
