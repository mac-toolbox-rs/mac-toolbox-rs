//! `spawn_blocking` (std): a closure on a std thread (an MP task where the
//! C library makes threads MP tasks, a cooperative thread elsewhere), its
//! result back in a task. Where std cannot start a thread (`WouldBlock`:
//! the Macintosh Plus), the closure runs on the main thread at the task's
//! first poll.
//!
//! The closures share at most [`BLOCKING_THREADS`] threads: a thread takes
//! the queued closures one after another and ends when none is left. Each
//! thread's stack comes from the application heap, so a thread per call ran
//! the heap out: 100 `spawn_blocking`s at once ended a 68k program on Mac OS
//! 9 ("memory allocation of 56 bytes failed", attack program `atk_std`).

use std::boxed::Box;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use crate::local::{spawn_local, JoinHandle};

/// The most threads `spawn_blocking` runs at once; more closures wait for
/// one of them. One processor (or cooperative threads) gains nothing from
/// more, and each thread's stack is taken from the application heap.
pub const BLOCKING_THREADS: usize = 4;

struct Slot<R> {
    result: Option<R>,
    waker: Option<Waker>,
}

type Job = Box<dyn FnOnce() + Send>;

struct Pool {
    queue: VecDeque<Job>,
    /// Threads started and not yet ended.
    threads: usize,
}

static POOL: Mutex<Pool> = Mutex::new(Pool { queue: VecDeque::new(), threads: 0 });

fn pool() -> std::sync::MutexGuard<'static, Pool> {
    POOL.lock().unwrap_or_else(|e| e.into_inner())
}

/// A pool thread: the queued closures in order, until none is left.
fn worker() {
    loop {
        let job = {
            let mut p = pool();
            match p.queue.pop_front() {
                Some(j) => j,
                None => {
                    p.threads -= 1;
                    return;
                }
            }
        };
        job();
    }
}

/// Queues `job`; starts a thread for it when fewer than
/// [`BLOCKING_THREADS`] run. `false`: no thread runs and none could be
/// started (the caller runs the closure itself; the queued job then finds
/// it taken and does nothing).
fn submit(job: Job) -> bool {
    let start = {
        let mut p = pool();
        p.queue.push_back(job);
        if p.threads < BLOCKING_THREADS {
            p.threads += 1;
            true
        } else {
            false
        }
    };
    if !start {
        return true;
    }
    if std::thread::Builder::new().spawn(worker).is_ok() {
        return true;
    }
    let mut p = pool();
    p.threads -= 1;
    if p.threads == 0 {
        // Nobody will take the queue: its closures are run (or were run)
        // by their tasks; the jobs left only find them taken.
        p.queue.clear();
        false
    } else {
        true
    }
}

/// Runs `f` off the main thread; the handle gives its result. `f` must not
/// use the Toolbox (it is `Send`; Toolbox types are not). At most
/// [`BLOCKING_THREADS`] closures run at once; the rest wait in order.
pub fn spawn_blocking<R, F>(f: F) -> JoinHandle<R>
where
    R: Send + 'static,
    F: FnOnce() -> R + Send + 'static,
{
    // The layer starts here, on the main thread, before `f` can run on
    // another one.
    crate::platform::init();
    let slot: Arc<Mutex<Slot<R>>> = Arc::new(Mutex::new(Slot { result: None, waker: None }));
    let theirs = slot.clone();
    let job: Arc<Mutex<Option<F>>> = Arc::new(Mutex::new(Some(f)));
    let job2 = job.clone();
    let threaded = submit(Box::new(move || {
        let f = job2.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(f) = f {
            let r = f();
            let w = {
                let mut s = theirs.lock().unwrap_or_else(|e| e.into_inner());
                s.result = Some(r);
                s.waker.take()
            };
            if let Some(w) = w {
                w.wake();
            }
        }
    }));
    let inline = !threaded;
    spawn_local(async move {
        if inline {
            let f = job.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(f) = f {
                return f();
            }
        }
        std::future::poll_fn(|cx| {
            let mut s = slot.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(r) = s.result.take() {
                return Poll::Ready(r);
            }
            s.waker = Some(cx.waker().clone());
            Poll::Pending
        })
        .await
    })
}
