//! Host tests: the executor, wakers, timers and combinators over the fake
//! clock of `platform::host` (`cargo test -p mac-toolbox-async --features alloc`).

extern crate std;

use core::pin::pin;
use core::sync::atomic::Ordering::SeqCst;
use core::time::Duration;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Mutex;
use std::vec::Vec;

use crate::platform::{ARMED, NOW, USE_TIMER};
use crate::time::{interval, sleep, timeout, Elapsed, Instant};
use crate::*;

/// The executor's state is global: one test at a time.
static LOCK: Mutex<()> = Mutex::new(());

fn lock() -> std::sync::MutexGuard<'static, ()> {
    let g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    USE_TIMER.store(true, SeqCst);
    g
}

fn now() -> u32 {
    NOW.load(SeqCst)
}

#[test]
fn block_on_sleep_takes_its_time() {
    let _g = lock();
    let t0 = now();
    block_on(sleep(Duration::from_millis(100)));
    let took = now() - t0;
    assert!((100..=117).contains(&took), "took {took}");
    assert_eq!(runtime::stats().timers, 0);
    assert_eq!(ARMED.load(SeqCst), 0, "timer left armed");
}

#[test]
fn join_runs_both_at_once() {
    let _g = lock();
    let t0 = now();
    block_on(join(sleep(Duration::from_millis(150)), sleep(Duration::from_millis(100))));
    let took = now() - t0;
    assert!((150..=167).contains(&took), "took {took}");
}

#[test]
fn timeout_elapses_and_passes() {
    let _g = lock();
    let r = block_on(timeout(Duration::from_millis(50), sleep(Duration::from_millis(1000))));
    assert_eq!(r, Err(Elapsed));
    // The dropped 1 s sleep left the queue.
    assert_eq!(runtime::stats().timers, 0);
    let r = block_on(timeout(Duration::from_millis(500), async { 7 }));
    assert_eq!(r, Ok(7));
}

#[test]
fn select_drops_the_loser() {
    let _g = lock();
    let r = block_on(select(sleep(Duration::from_millis(30)), sleep(Duration::from_millis(300))));
    assert!(matches!(r, Either::Left(())));
    assert_eq!(runtime::stats().timers, 0);
}

#[test]
fn timers_fire_in_deadline_order_with_polling_backend() {
    let _g = lock();
    USE_TIMER.store(false, SeqCst);
    let order = RefCell::new(Vec::new());
    let a = pin!(async {
        sleep(Duration::from_millis(300)).await;
        order.borrow_mut().push(3)
    });
    let b = pin!(async {
        sleep(Duration::from_millis(100)).await;
        order.borrow_mut().push(1)
    });
    let c = pin!(async {
        sleep(Duration::from_millis(200)).await;
        order.borrow_mut().push(2)
    });
    let mut ex = Executor::<3>::new();
    ex.spawn(a).unwrap();
    ex.spawn(b).unwrap();
    ex.spawn(c).unwrap();
    ex.run();
    assert_eq!(*order.borrow(), [1, 2, 3]);
    assert_eq!(ARMED.load(SeqCst), 0);
}

#[test]
fn deadlines_across_the_wrap() {
    let _g = lock();
    NOW.store(u32::MAX - 40, SeqCst);
    let t0 = Instant::now();
    block_on(sleep(Duration::from_millis(100)));
    let took = Instant::now() - t0;
    assert!(took >= Duration::from_millis(100) && took <= Duration::from_millis(117), "{took:?}");
    NOW.store(1000, SeqCst);
}

#[test]
fn executor_without_allocator_is_bounded() {
    let _g = lock();
    let mut futs: Vec<_> = (0..40).map(|_| std::boxed::Box::pin(async {})).collect();
    let mut ex = Executor::<40>::new();
    let mut ok = 0;
    for f in futs.iter_mut() {
        // Box::pin futures as pinned references: the executor holds borrows.
        if ex.spawn(f.as_mut()).is_ok() {
            ok += 1;
        }
    }
    // 32 slots in the static chunk, more with alloc (this build has alloc).
    assert_eq!(ok, 40);
    ex.run();
    assert_eq!(runtime::stats().slots, 0);
}

#[test]
fn spawn_local_many_tasks_and_join_handles() {
    let _g = lock();
    let sum = Rc::new(Cell::new(0u32));
    let handles: Vec<_> = (0..40u32)
        .map(|i| {
            let sum = sum.clone();
            spawn_local(async move {
                sleep(Duration::from_millis(10 * (i as u64 % 5))).await;
                sum.set(sum.get() + i);
                i * 2
            })
        })
        .collect();
    let outs = block_on(async {
        let mut v = Vec::new();
        for h in handles {
            v.push(h.await.unwrap());
        }
        v
    });
    assert_eq!(sum.get(), (0..40).sum::<u32>());
    assert_eq!(outs[39], 78);
    assert_eq!(tasks(), 0);
    assert_eq!(runtime::stats().slots, 0);
}

#[test]
fn abort_and_detach() {
    let _g = lock();
    let ran = Rc::new(Cell::new(0));
    let r2 = ran.clone();
    let h = spawn_local(async move {
        sleep(Duration::from_millis(1000)).await;
        r2.set(1);
    });
    let r3 = ran.clone();
    // Detached: the handle is dropped at once, the task runs on.
    drop(spawn_local(async move {
        sleep(Duration::from_millis(20)).await;
        r3.set(r3.get() + 10);
    }));
    let got = block_on(async {
        sleep(Duration::from_millis(50)).await;
        h.abort();
        h.await
    });
    assert_eq!(got, Err(Cancelled));
    assert_eq!(ran.get(), 10);
    // The aborted task's sleep left the queue at once.
    assert_eq!(runtime::stats().timers, 0);
    block_on(yield_now());
    assert_eq!(tasks(), 0);
}

#[test]
fn join_all_of_twenty_sleeps() {
    let _g = lock();
    let t0 = now();
    let v = block_on(join_all((0..20u64).map(|i| async move {
        sleep(Duration::from_millis(100 + i)).await;
        i
    })));
    assert_eq!(v.len(), 20);
    let took = now() - t0;
    assert!(took <= 250, "took {took}");
}

#[test]
fn channel_between_tasks() {
    let _g = lock();
    let (tx, mut rx) = sync::channel::<u32>();
    let h = spawn_local(async move {
        for i in 0..5 {
            sleep(Duration::from_millis(10)).await;
            tx.send(i).unwrap();
        }
    });
    let got = block_on(async {
        let mut v = Vec::new();
        while let Some(x) = rx.recv().await {
            v.push(x);
        }
        v
    });
    assert_eq!(got, [0, 1, 2, 3, 4]);
    drop(h);
}

#[test]
fn interval_keeps_its_period() {
    let _g = lock();
    let t0 = now();
    block_on(async {
        let mut iv = interval(Duration::from_millis(100));
        for _ in 0..5 {
            iv.tick().await;
        }
    });
    let took = now() - t0;
    // Ticks at 0, 100, 200, 300, 400.
    assert!((400..=420).contains(&took), "took {took}");
}

#[test]
fn yield_now_lets_others_run_in_one_pass() {
    let _g = lock();
    let log = Rc::new(RefCell::new(Vec::new()));
    let (l1, l2) = (log.clone(), log.clone());
    let a = spawn_local(async move {
        for i in 0..3 {
            l1.borrow_mut().push(('a', i));
            yield_now().await;
        }
    });
    let b = spawn_local(async move {
        for i in 0..3 {
            l2.borrow_mut().push(('b', i));
            yield_now().await;
        }
    });
    block_on(async {
        a.await.unwrap();
        b.await.unwrap();
    });
    let v = log.borrow();
    assert_eq!(v[0], ('a', 0));
    assert_eq!(v[1], ('b', 0));
    assert_eq!(v[2], ('a', 1));
}

#[test]
fn a_waker_kept_past_its_task_only_causes_a_spurious_poll() {
    let _g = lock();
    let kept: Rc<RefCell<Option<core::task::Waker>>> = Rc::new(RefCell::new(None));
    let k = kept.clone();
    block_on(spawn_local(async move {
        core::future::poll_fn(|cx| {
            *k.borrow_mut() = Some(cx.waker().clone());
            core::task::Poll::Ready(())
        })
        .await
    }))
    .unwrap();
    // The slot went back; waking it now is harmless.
    kept.borrow_mut().take().unwrap().wake();
    let polls = Rc::new(Cell::new(0));
    let p = polls.clone();
    block_on(spawn_local(async move {
        p.set(p.get() + 1);
        sleep(Duration::from_millis(10)).await;
    }))
    .unwrap();
    assert!(polls.get() >= 1);
}

#[test]
fn block_on_inside_a_task_runs_the_other_tasks() {
    let _g = lock();
    let other = spawn_local(async {
        sleep(Duration::from_millis(200)).await;
        7u32
    });
    let nested = spawn_local(async move { block_on(timeout(Duration::from_secs(1), other)) });
    let r = block_on(nested).expect("nested");
    assert_eq!(r, Ok(Ok(7)));
    assert_eq!(tasks(), 0);
}

#[test]
fn an_executor_inside_a_task_runs_its_own_task() {
    let _g = lock();
    let done = Rc::new(Cell::new(false));
    let d = done.clone();
    let passes = block_on(spawn_local(async move {
        let d2 = d.clone();
        let t = pin!(async move {
            sleep(Duration::from_millis(50)).await;
            d2.set(true);
        });
        let mut ex = Executor::<1>::new();
        ex.spawn(t).ok();
        let mut passes = 0;
        while ex.poll_once() && passes < 100 {
            runtime::idle_wait(ex.sleep_ticks(30));
            passes += 1;
        }
        passes
    }))
    .unwrap();
    assert!(done.get(), "inner task never finished ({passes} passes)");
}

#[test]
fn zero_sleeps_give_other_tasks_a_turn() {
    let _g = lock();
    let count = Rc::new(Cell::new(0u32));
    let c = count.clone();
    let stop = Rc::new(Cell::new(false));
    let s = stop.clone();
    let other = spawn_local(async move {
        while !s.get() {
            yield_now().await;
            c.set(c.get() + 1);
        }
    });
    block_on(async {
        let mut iv = interval(Duration::ZERO);
        for _ in 0..200 {
            sleep(Duration::ZERO).await;
            iv.tick().await;
        }
    });
    stop.set(true);
    block_on(other).unwrap();
    // 400 ready sleeps at 8 per poll: about 50 yields, each a turn for the other task.
    assert!(count.get() >= 20, "the other task ran {} times", count.get());
}

#[test]
fn a_pass_polls_only_the_woken_tasks() {
    let _g = lock();
    let mut hs = Vec::new();
    for _ in 0..300 {
        hs.push(spawn_local(sleep(Duration::from_secs(10))));
    }
    // First polls: each sleeps.
    runtime::poll();
    let before = runtime::stats().polls;
    for _ in 0..50 {
        runtime::poll();
    }
    assert_eq!(runtime::stats().polls, before, "idle passes polled tasks");
    let one = spawn_local(async { 1 });
    runtime::poll();
    assert_eq!(runtime::stats().polls, before + 1);
    for h in &hs {
        h.abort();
    }
    runtime::poll();
    assert_eq!(tasks(), 0);
    assert_eq!(block_on(one), Ok(1));
    assert_eq!(runtime::stats().timers, 0);
}

#[test]
fn timers_inserted_out_of_order_and_dropped_midway() {
    let _g = lock();
    USE_TIMER.store(false, SeqCst);
    let order = Rc::new(RefCell::new(Vec::new()));
    let mut hs = Vec::new();
    for (i, ms) in [500u64, 100, 300, 300, 50, 400, 200].into_iter().enumerate() {
        let o = order.clone();
        hs.push(spawn_local(async move {
            sleep(Duration::from_millis(ms)).await;
            o.borrow_mut().push(i);
        }));
    }
    runtime::poll();
    assert_eq!(runtime::stats().timers, 7);
    // Drop the 300 ms one queued first, and the last (500 ms).
    hs[2].abort();
    hs[0].abort();
    runtime::poll();
    assert_eq!(runtime::stats().timers, 5);
    block_on(sleep(Duration::from_millis(600)));
    assert_eq!(*order.borrow(), [4, 1, 6, 3, 5]);
    assert_eq!(runtime::stats().timers, 0);
}

#[test]
fn notify_one_and_waiters() {
    let _g = lock();
    let n = Rc::new(sync::Notify::new());
    let hits = Rc::new(Cell::new(0u32));
    let mut hs = Vec::new();
    for _ in 0..3 {
        let (n, h) = (n.clone(), hits.clone());
        hs.push(spawn_local(async move {
            n.notified().await;
            h.set(h.get() + 1);
        }));
    }
    runtime::poll();
    n.notify_one();
    runtime::poll();
    runtime::poll();
    assert_eq!(hits.get(), 1);
    n.notify_waiters();
    runtime::poll();
    runtime::poll();
    assert_eq!(hits.get(), 3);
    // A permit for the next waiter.
    n.notify_one();
    block_on(n.notified());
    assert_eq!(tasks(), 0);
}

#[test]
fn bufreader_reads_lines() {
    let _g = lock();
    struct Src(Vec<u8>, usize, u32);
    impl io::AsyncRead for Src {
        fn poll_read(mut self: core::pin::Pin<&mut Self>, _cx: &mut core::task::Context<'_>, buf: &mut [u8]) -> core::task::Poll<io::Result<usize>> {
            // Three bytes a call, like a slow stream.
            let n = buf.len().min(3).min(self.0.len() - self.1);
            let at = self.1;
            buf[..n].copy_from_slice(&self.0[at..at + n]);
            self.1 += n;
            self.2 += 1;
            core::task::Poll::Ready(Ok(n))
        }
    }
    let mut r: io::BufReader<Src, 16> = io::BufReader::new(Src(b"one\ntwo two\nthree".to_vec(), 0, 0));
    let lines = block_on(async {
        let mut out = Vec::new();
        loop {
            let mut s = std::string::String::new();
            if r.read_line(&mut s).await.unwrap() == 0 {
                break;
            }
            out.push(s);
        }
        out
    });
    assert_eq!(lines, ["one\n", "two two\n", "three"]);
}
