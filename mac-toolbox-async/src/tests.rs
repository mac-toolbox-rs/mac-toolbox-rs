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
use crate::waker;

/// The executor's state is global: one test at a time.
static LOCK: Mutex<()> = Mutex::new(());

fn lock() -> std::sync::MutexGuard<'static, ()> {
    let g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    USE_TIMER.store(true, SeqCst);
    // A timer the last test left primed (its last sleep dropped after the
    // last turn) is taken out now, as the next turn would: a test that
    // turns the timer off would find it still primed.
    crate::timer::turn();
    // Stale wakes of the last test's slots (block_on's, ended tasks') leave
    // those slots on the ready list; a slot taken again while there keeps
    // its place, which changes the order tests of order see. A pass takes
    // them off.
    let _ = runtime::poll();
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

/// A source whose reads and writes take a whole pass (Pending once, then
/// Ready), counting the abandon calls.
struct Slow {
    data: Vec<u8>,
    at: usize,
    pending: bool,
    abandoned_r: u32,
    abandoned_w: u32,
    written: Vec<u8>,
}

impl Slow {
    fn new(data: &[u8]) -> Self {
        Slow { data: data.to_vec(), at: 0, pending: false, abandoned_r: 0, abandoned_w: 0, written: Vec::new() }
    }
}

impl io::AsyncRead for Slow {
    fn poll_read(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>, buf: &mut [u8]) -> core::task::Poll<io::Result<usize>> {
        if !self.pending {
            self.pending = true;
            cx.waker().wake_by_ref();
            return core::task::Poll::Pending;
        }
        self.pending = false;
        let n = buf.len().min(4).min(self.data.len() - self.at);
        let at = self.at;
        buf[..n].copy_from_slice(&self.data[at..at + n]);
        self.at += n;
        core::task::Poll::Ready(Ok(n))
    }
    fn abandon_read(mut self: core::pin::Pin<&mut Self>) {
        self.abandoned_r += 1;
        self.pending = false;
    }
}

impl io::AsyncWrite for Slow {
    fn poll_write(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>, data: &[u8]) -> core::task::Poll<io::Result<usize>> {
        if !self.pending {
            self.pending = true;
            cx.waker().wake_by_ref();
            return core::task::Poll::Pending;
        }
        self.pending = false;
        let n = data.len().min(4);
        self.written.extend_from_slice(&data[..n]);
        core::task::Poll::Ready(Ok(n))
    }
    fn poll_flush(self: core::pin::Pin<&mut Self>, _cx: &mut core::task::Context<'_>) -> core::task::Poll<io::Result<()>> {
        core::task::Poll::Ready(Ok(()))
    }
    fn poll_close(self: core::pin::Pin<&mut Self>, _cx: &mut core::task::Context<'_>) -> core::task::Poll<io::Result<()>> {
        core::task::Poll::Ready(Ok(()))
    }
    fn abandon_write(mut self: core::pin::Pin<&mut Self>) {
        self.abandoned_w += 1;
        self.pending = false;
    }
}

#[test]
fn ext_futures_abandon_their_call_when_dropped_in_flight() {
    use io::{AsyncReadExt, AsyncWriteExt};
    let _g = lock();
    let mut s = Slow::new(b"abcdefghijkl\nmnop");
    let mut buf = [0u8; 8];
    // Each form, cancelled after its first Pending: one abandon each, and a
    // completed one none.
    block_on(async {
        let _ = select(s.read(&mut buf), core::future::ready(())).await;
        assert_eq!(s.abandoned_r, 1);
        let _ = select(s.read_exact(&mut buf), core::future::ready(())).await;
        assert_eq!(s.abandoned_r, 2);
        let mut v = Vec::new();
        let _ = select(s.read_until(b'\n', &mut v), core::future::ready(())).await;
        assert_eq!(s.abandoned_r, 3);
        let mut v = std::vec![1u8, 2];
        let _ = select(s.read_to_end(&mut v), core::future::ready(())).await;
        assert_eq!(s.abandoned_r, 4);
        assert_eq!(v, [1, 2], "read_to_end cut back what a cancelled read left");
        let _ = select(s.write(b"xyz"), core::future::ready(())).await;
        let _ = select(s.write_all(b"xyz"), core::future::ready(())).await;
        assert_eq!(s.abandoned_w, 2);
        s.read_exact(&mut buf).await.unwrap();
        assert_eq!(&buf, b"abcdefgh");
        s.write_all(b"123456").await.unwrap();
        assert_eq!(s.written, b"123456");
        assert_eq!((s.abandoned_r, s.abandoned_w), (4, 2));
    });
    // Through a BufReader: its own read_until and the trait's forward it.
    let mut r: io::BufReader<Slow, 8> = io::BufReader::new(Slow::new(b"one\ntwo\n"));
    block_on(async {
        let mut v = Vec::new();
        let _ = select(r.read_until(b'\n', &mut v), core::future::ready(())).await;
        assert_eq!(r.get_ref().abandoned_r, 1);
        let _ = select(AsyncReadExt::read(&mut r, &mut buf), core::future::ready(())).await;
        assert_eq!(r.get_ref().abandoned_r, 2);
        let mut v = Vec::new();
        r.read_until(b'\n', &mut v).await.unwrap();
        assert_eq!(v, b"one\n");
    });
}

#[test]
fn block_on_nests_past_four() {
    let _g = lock();
    fn nest(level: u32, max: u32) -> core::pin::Pin<std::boxed::Box<dyn core::future::Future<Output = u32>>> {
        std::boxed::Box::pin(async move {
            if level == max {
                sleep(Duration::from_millis(50)).await;
                return level;
            }
            let child = spawn_local(nest(level + 1, max));
            block_on(timeout(Duration::from_secs(2), child)).expect("in time").expect("child")
        })
    }
    assert_eq!(block_on(nest(0, 8)), 8);
    assert_eq!(tasks(), 0);
}

/// A future that counts its polls.
struct Counted<F>(F, Rc<Cell<u32>>);

impl<F: core::future::Future + Unpin> core::future::Future for Counted<F> {
    type Output = F::Output;
    fn poll(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> core::task::Poll<F::Output> {
        self.1.set(self.1.get() + 1);
        core::pin::Pin::new(&mut self.0).poll(cx)
    }
}

#[test]
fn join_all_polls_only_the_woken_child() {
    let _g = lock();
    let polls = Rc::new(Cell::new(0u32));
    let n = 200u32;
    let futs: Vec<_> = (0..n)
        .map(|i| Counted(std::boxed::Box::pin(async move {
            sleep(Duration::from_millis(5 + 3 * i as u64)).await;
            i
        }), polls.clone()))
        .collect();
    let out = block_on(join_all(futs));
    assert_eq!(out, (0..n).collect::<Vec<_>>());
    // Each child: its first poll and the one after its wake (a few more
    // when sleeps share a tick), not n per wake.
    assert!(polls.get() <= 3 * n, "polls {}", polls.get());
    assert_eq!(waker::used(), 0, "slots given back");
    // Nested: a join_all of join_alls, inside a task.
    let polls2 = Rc::new(Cell::new(0u32));
    let p2 = polls2.clone();
    let out = block_on(spawn_local(async move {
        let outer: Vec<_> = (0..10u32)
            .map(|k| {
                let p = p2.clone();
                join_all((0..10u32).map(move |i| Counted(std::boxed::Box::pin(async move {
                    sleep(Duration::from_millis(2 + (k * 10 + i) as u64)).await;
                    k * 10 + i
                }), p.clone())))
            })
            .collect();
        join_all(outer).await
    }))
    .unwrap();
    assert_eq!(out.concat(), (0..100).collect::<Vec<_>>());
    assert!(polls2.get() <= 300, "nested polls {}", polls2.get());
    assert_eq!(tasks(), 0);
}

#[test]
fn select_all_gives_the_first_and_drops_the_rest() {
    let _g = lock();
    let futs: Vec<_> = [300u64, 40, 120, 40]
        .iter()
        .map(|&d| std::boxed::Box::pin(async move {
            sleep(Duration::from_millis(d)).await;
            d
        }))
        .collect();
    let t0 = now();
    let (v, i) = block_on(select_all(futs));
    assert_eq!((v, i), (40, 1));
    assert!(now() - t0 < 100);
    assert_eq!(runtime::stats().timers, 0, "the losers' sleeps left the queue");
    assert_eq!(waker::used(), 0);
}

#[test]
fn try_spawn_local_gives_a_handle() {
    let _g = lock();
    let h = try_spawn_local(async { 5u8 }).ok().expect("room");
    assert_eq!(block_on(h), Ok(5));
    assert_eq!(tasks(), 0);
}

#[test]
fn a_nested_pass_polls_the_tasks_an_outer_pass_had_not_reached() {
    let _g = lock();
    // `nested` is spawned (and so queued) before `other`: the outer pass
    // polls `nested` first, whose block_on waits for `other`, which the
    // outer pass had not polled yet.
    let cell: Rc<RefCell<Option<JoinHandle<u32>>>> = Rc::new(RefCell::new(None));
    let c2 = cell.clone();
    let nested = spawn_local(async move {
        let h = c2.borrow_mut().take().expect("handle");
        block_on(timeout(Duration::from_secs(1), h))
    });
    let other = spawn_local(async {
        sleep(Duration::from_millis(100)).await;
        7u32
    });
    *cell.borrow_mut() = Some(other);
    let r = block_on(nested).expect("nested");
    assert_eq!(r, Ok(Ok(7)));
    assert_eq!(tasks(), 0);
}

#[cfg(feature = "alloc")]
#[test]
fn a_dropped_task_ends_and_a_detached_one_does_not() {
    let _g = lock();
    let ran = Rc::new(Cell::new(0));
    let count = |ran: &Rc<Cell<i32>>| {
        let ran = ran.clone();
        async move {
            sleep(Duration::from_millis(20)).await;
            ran.set(ran.get() + 1);
            7
        }
    };
    drop(Task::spawn(count(&ran)));
    Task::spawn(count(&ran)).detach();
    let held = Task::spawn(count(&ran));
    assert!(held.running());
    assert_eq!(block_on(held), Ok(7), "a task is a future of its result");
    assert_eq!(ran.get(), 2);
    assert_eq!(block_on(Task::<()>::none()), Err(Cancelled));
}

#[cfg(feature = "std")]
mod pool_tests {
    use super::*;
    use crate::platform::{is_main, MODE};
    use std::string::String;
    use std::sync::atomic::{AtomicBool, AtomicUsize};
    use std::sync::{mpsc, Arc, Barrier};

    /// The pretend Mac's threads (`thread_mode`) and the pool's size, put
    /// back when the test ends.
    struct Mac(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);
    fn mac(mode: u8, threads: usize) -> Mac {
        let g = lock();
        MODE.store(mode, SeqCst);
        pool::set_threads(threads);
        Mac(g)
    }
    impl Drop for Mac {
        fn drop(&mut self) {
            MODE.store(2, SeqCst);
            pool::set_threads(0);
        }
    }

    #[test]
    fn a_closure_runs_off_the_main_thread() {
        let _m = mac(2, 2);
        assert_eq!(block_on(pool::run(|| (is_main(), 6 * 7))), (false, 42));
        assert_eq!(block_on(spawn_blocking(is_main)), Ok(false));
    }

    #[test]
    fn map_works_at_once_and_keeps_the_order() {
        let _m = mac(2, 3);
        // Ends only if three items are under way at the same time.
        let meet = Arc::new(Barrier::new(3));
        let got = block_on(pool::map(0..30u32, move |i| {
            meet.wait();
            i * i
        }));
        assert_eq!(got, (0..30u32).map(|i| i * i).collect::<Vec<_>>());
        assert_eq!(block_on(pool::map(Vec::<u8>::new(), |x| x)), Vec::<u8>::new());
    }

    /// A result nobody takes whose destructor panics: the pool's one thread
    /// lives on (or is counted out), so the next closure still runs.
    #[test]
    fn a_panic_in_a_destructor_does_not_cost_the_pool_its_thread() {
        struct Bomb;
        impl Drop for Bomb {
            fn drop(&mut self) {
                panic!("in a destructor (expected in the test's output)");
            }
        }
        let _m = mac(2, 1);
        let (begun, has_begun) = mpsc::channel();
        let (go, wait) = mpsc::channel::<()>();
        let run = pool::run(move || {
            begun.send(()).unwrap();
            wait.recv().unwrap();
            Bomb
        });
        has_begun.recv().unwrap();
        drop(run);
        go.send(()).unwrap();
        assert_eq!(block_on(pool::run(is_main)), false);
        assert_eq!(block_on(pool::run(|| 7)), 7);
    }

    #[test]
    fn no_more_at_once_than_threads() {
        let _m = mac(2, 2);
        let (now, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let (now2, most2) = (now.clone(), most.clone());
        block_on(pool::map(0..40, move |_| {
            most2.fetch_max(now2.fetch_add(1, SeqCst) + 1, SeqCst);
            std::thread::sleep(Duration::from_millis(1));
            now2.fetch_sub(1, SeqCst);
        }));
        assert_eq!((now.load(SeqCst), most.load(SeqCst)), (0, 2));
    }

    #[test]
    fn dropping_the_future_takes_a_queued_closure_back() {
        let _m = mac(2, 1);
        let (go, wait) = mpsc::channel::<()>();
        let first = pool::run(move || wait.recv().is_ok());
        let ran = Arc::new(AtomicBool::new(false));
        let ran2 = ran.clone();
        let second = pool::run(move || ran2.store(true, SeqCst));
        drop(second);
        assert_eq!(Arc::strong_count(&ran), 1, "the closure is dropped at once");
        go.send(()).unwrap();
        assert!(block_on(first));
        assert!(!ran.load(SeqCst));
    }

    #[test]
    fn a_running_closure_learns_that_nobody_waits() {
        let _m = mac(2, 1);
        let (started, has_started) = mpsc::channel();
        let (ended, has_ended) = mpsc::channel();
        let job = pool::run_with(move |job| {
            started.send(job.cancelled()).unwrap();
            while !job.cancelled() {
                std::thread::yield_now();
            }
            ended.send(()).unwrap();
        });
        assert!(!has_started.recv().unwrap());
        drop(job);
        has_ended.recv_timeout(Duration::from_secs(10)).expect("the closure ends");
    }

    #[test]
    fn a_timeout_cancels_the_rest_of_a_map() {
        let _m = mac(2, 1);
        let ran = Arc::new(AtomicUsize::new(0));
        let ran2 = ran.clone();
        let (go, wait) = mpsc::channel::<()>();
        let wait = Mutex::new(wait);
        let r = block_on(timeout(
            Duration::from_millis(50),
            pool::map(0..10, move |_| {
                ran2.fetch_add(1, SeqCst);
                let _ = wait.lock().unwrap().recv();
            }),
        ));
        assert_eq!(r.err(), Some(Elapsed));
        drop(go);
        // The one thread takes this when it has left the map.
        block_on(pool::run(|| ()));
        assert!(ran.load(SeqCst) <= 1);
    }

    #[test]
    fn a_panic_goes_on_in_the_task_and_the_pool_lives() {
        let _m = mac(2, 1);
        let caught = |f: &mut dyn FnMut()| {
            let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_err();
            *e.downcast::<&str>().unwrap()
        };
        assert_eq!(caught(&mut || block_on(pool::run(|| panic!("one")))), "one");
        let in_map = &mut || {
            block_on(pool::map(0..5, |i| if i == 1 { panic!("two") }));
        };
        assert_eq!(caught(in_map), "two");
        assert_eq!(block_on(pool::run(|| 3)), 3);
    }

    #[test]
    fn without_threads_the_main_thread_does_it_an_item_per_pass() {
        let _m = mac(0, 0);
        assert_eq!(pool::threads(), 0);
        assert!(block_on(pool::run(is_main)));
        assert!(block_on(spawn_blocking(is_main)).unwrap());
        // Another task gets a turn between two items.
        let log = Arc::new(Mutex::new(String::new()));
        let (a, b) = (log.clone(), log.clone());
        let ticker = async move {
            for _ in 0..3 {
                b.lock().unwrap().push('t');
                yield_now().await;
            }
        };
        block_on(join(pool::map(0..3, move |_| a.lock().unwrap().push('m')), ticker));
        assert_eq!(*log.lock().unwrap(), "mtmtmt");
    }

    /// Many closures awaited by one task, without threads: other tasks get
    /// their turns between them, not after the last.
    #[test]
    fn without_threads_a_join_of_closures_leaves_turns() {
        let _m = mac(0, 0);
        let log = Arc::new(Mutex::new(String::new()));
        let (a, b) = (log.clone(), log.clone());
        let ticker = spawn_local(async move {
            for _ in 0..4 {
                b.lock().unwrap().push('t');
                yield_now().await;
            }
        });
        let runs = (0..10).map(|_| {
            let a = a.clone();
            pool::run(move || {
                std::thread::sleep(std::time::Duration::from_millis(18));
                a.lock().unwrap().push('r');
            })
        });
        block_on(join_all(runs.collect::<Vec<_>>()));
        drop(ticker);
        let log = log.lock().unwrap().clone();
        assert_eq!(log.matches('r').count(), 10);
        assert!(!log.contains("rr") || log.find("rr") > log.rfind('t'), "{log}");
    }

    #[test]
    fn cooperative_threads_are_one() {
        let _m = mac(1, 0);
        assert_eq!(pool::threads(), 1);
        assert_eq!(block_on(pool::map(0..4, |i| (is_main(), i))), [(false, 0), (false, 1), (false, 2), (false, 3)]);
    }

    #[test]
    fn many_wakes_from_threads_all_arrive() {
        let _m = mac(2, 4);
        let done = Rc::new(Cell::new(0u32));
        let tasks: Vec<_> = (0..200u32)
            .map(|i| {
                let done = done.clone();
                spawn_local(async move {
                    for j in 0..5 {
                        assert_eq!(pool::run(move || i + j).await, i + j);
                    }
                    done.set(done.get() + 1);
                })
            })
            .collect();
        for r in block_on(join_all(tasks)) {
            r.unwrap();
        }
        assert_eq!(done.get(), 200);
    }
}
