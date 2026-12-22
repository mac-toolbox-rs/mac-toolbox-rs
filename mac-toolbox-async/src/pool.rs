//! The thread pool (std): closures on std's threads, awaited by tasks.
//!
//! ```ignore
//! use mac_toolbox_async::pool;
//!
//! let total = pool::run(move || samples.iter().map(|&s| s as u64).sum::<u64>()).await;
//! let rows = pool::map(0..height, move |y| render_row(&scene, y)).await;   // in order
//! let found = pool::run_with(move |job| {
//!     for candidate in 0.. {
//!         if job.cancelled() { return None }          // nobody waits any more
//!         if test(candidate) { return Some(candidate) }
//!     }
//!     None
//! }).await;
//! ```
//!
//! What a pool thread is depends on the Mac, and so does what it is good for:
//!
//! | | A pool thread | [`threads`] |
//! |---|---|---|
//! | Mac OS 8.6 and 9 on PowerPC (Multiprocessing Services) | a preemptive task: the window stays live whatever the closure does, and on a Mac with several processors the closures run at the same time | one per processor |
//! | 68k, PowerPC without Multiprocessing Services | a cooperative thread: it holds the Mac until it waits, ends, or asks [`Job::cancelled`] | 1 |
//! | no Thread Manager (a Macintosh Plus) | none: the closure runs on the main thread when the future is polled, one item of a [`map`] per poll, and no further closure in a pass of the event loop that has given them a tick | 0 |
//!
//! So one program works on all of them, and to stay live on all of them a
//! long closure asks [`Job::cancelled`] now and then (or is cut into the
//! items of a [`map`], which does the same between two items).
//!
//! - **Two lanes.** These functions are for work that computes, and run as
//!   many closures at once as there are processors. A closure that *waits*
//!   (`std::net`, `std::fs`, a lock) belongs in
//!   [`spawn_blocking`](crate::spawn_blocking), whose threads
//!   ([`BLOCKING_THREADS`]) are others, so that a slow server cannot keep the
//!   processors idle.
//! - **Cancelling.** Dropping the future (the task was cancelled, a `select`
//!   or `timeout` went the other way) takes a closure off the queue; one
//!   that is running goes on, with [`Job::cancelled`] true, and its result
//!   is dropped.
//! - **Panics.** In a program that unwinds, a closure's panic goes on in the
//!   task that awaits it. (With `panic = "abort"` it ends the program.)
//! - **Threads come and go.** A thread ends when its queue is empty: an
//!   event loop sleeps less while any thread runs, and each stack is taken
//!   from the application's heap. (Under Multiprocessing Services the C
//!   library keeps the ended thread's task for the next one.)
//!
//! The closures must not call the Toolbox: they are `Send`, and the types
//! that reach it are not.

use std::any::Any;
use std::boxed::Box;
use std::cell::Cell;
use std::collections::VecDeque;
use std::future::Future;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};
use std::vec::Vec;

/// The most threads [`spawn_blocking`](crate::spawn_blocking) runs at once;
/// more closures wait for one of them. Each thread's stack is taken from the
/// application's heap: a thread per call ran the heap out (100 at once ended
/// a 68k program on Mac OS 9, "memory allocation of 56 bytes failed", attack
/// program `atk_std`).
pub const BLOCKING_THREADS: usize = 4;

/// How long a cooperative thread computes before [`Job::cancelled`] (and a
/// [`map`] between two items) gives the main thread its turn: two ticks. The
/// turn is a pass of the event loop, which sleeps up to a tick, so a shorter
/// slice would spend most of the time asleep.
const SLICE: Duration = Duration::from_millis(33);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // No user code runs under these locks, so a poisoned one is whole.
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ---------------------------------------------------------------------------
// Lanes: a queue and the threads that empty it
// ---------------------------------------------------------------------------

type Work = Box<dyn FnOnce() + Send>;

struct Queue {
    work: VecDeque<Work>,
    /// Threads started and not yet ended.
    threads: usize,
}

pub(crate) struct Lane {
    queue: Mutex<Queue>,
}

static COMPUTE: Lane = Lane::new();
pub(crate) static BLOCKING: Lane = Lane::new();

/// [`set_threads`]'s and [`set_stack_size`]'s values (0: not set).
static THREADS: AtomicUsize = AtomicUsize::new(0);
static STACK: AtomicUsize = AtomicUsize::new(0);

impl Lane {
    const fn new() -> Lane {
        Lane { queue: Mutex::new(Queue { work: VecDeque::new(), threads: 0 }) }
    }

    fn limit(&self) -> usize {
        if core::ptr::eq(self, &BLOCKING) {
            BLOCKING_THREADS
        } else {
            threads().max(1)
        }
    }

    /// Queues `work`, and starts a thread when fewer than the lane's limit
    /// run. With no thread running and none to be had, `work` is dropped:
    /// [`Lane::stranded`] is then true, and the futures do the work
    /// themselves.
    fn submit(&'static self, work: Work) {
        let limit = self.limit();
        {
            let mut q = lock(&self.queue);
            q.work.push_back(work);
            if q.threads >= limit {
                return;
            }
            q.threads += 1;
        }
        let mut b = std::thread::Builder::new();
        let stack = STACK.load(Relaxed);
        if stack != 0 {
            b = b.stack_size(stack);
        }
        if crate::platform::thread_mode() != 0 && b.spawn(move || self.work()).is_ok() {
            return;
        }
        let left = {
            let mut q = lock(&self.queue);
            q.threads -= 1;
            // Another thread of the lane runs: it takes the queue to its end.
            if q.threads == 0 { core::mem::take(&mut q.work) } else { VecDeque::new() }
        };
        // Outside the lock: a closure's captures may do anything when dropped.
        drop(left);
    }

    /// A pool thread: the queue in order, until it is empty.
    fn work(&self) {
        crate::platform::enter_worker();
        let turn = Turn::start(true);
        loop {
            let work = {
                let mut q = lock(&self.queue);
                match q.work.pop_front() {
                    Some(w) => w,
                    None => {
                        q.threads -= 1;
                        return;
                    }
                }
            };
            // The closure's own panic goes to its future. One from a
            // destructor (of a result nobody took) must not end the thread:
            // the lane counts it until it finds the queue empty.
            let _ = catch_unwind(AssertUnwindSafe(work));
            // Many short closures are one long one to a cooperative Mac.
            turn.give();
        }
    }

    /// No thread of the lane runs. What a future still finds undone then
    /// stays undone, unless it does it itself (a thread ends only when the
    /// queue is empty, and `submit` empties it when no thread starts).
    fn stranded(&self) -> bool {
        lock(&self.queue).threads == 0
    }
}

/// How many closures [`run`], [`run_with`] and [`map`] run at once on this
/// Mac: one per processor under Multiprocessing Services, 1 where threads
/// are cooperative (more would only take turns), 0 where there are none and
/// the main thread runs them. [`set_threads`] changes it.
pub fn threads() -> usize {
    let has = crate::platform::thread_mode();
    match (has, THREADS.load(Relaxed)) {
        (0, _) => 0,
        (1, 0) => 1,
        (_, 0) => std::thread::available_parallelism().map_or(1, |n| n.get()),
        (_, n) => n,
    }
}

/// Sets how many closures run at once (0: what the Mac suggests, see
/// [`threads`]). Threads already running go on.
pub fn set_threads(n: usize) {
    THREADS.store(n, Relaxed);
}

/// Sets the stack of the threads started from now on, [`BLOCKING_THREADS`]'
/// too, in bytes (0: std's own size, 64 KB). It is taken from the
/// application's heap for each thread.
pub fn set_stack_size(bytes: usize) {
    STACK.store(bytes, Relaxed);
}

// ---------------------------------------------------------------------------
// A job, as the closure sees it
// ---------------------------------------------------------------------------

/// The closure's side of [`run_with`].
pub struct Job {
    gone: Arc<AtomicBool>,
    turn: Turn,
}

impl Job {
    /// True once nobody waits for the result (the future was dropped): the
    /// closure may return anything. Asked in the closure's loop, it also
    /// keeps the Mac live where threads are cooperative, giving the main
    /// thread a turn when the closure has computed for two ticks. It is
    /// cheap, but reads the clock there: once a row, not once a pixel.
    pub fn cancelled(&self) -> bool {
        self.turn.give();
        self.gone.load(Relaxed)
    }
}

/// When a cooperative thread last gave the main thread its turn. `None`
/// where that is not needed: a preemptive task, or the main thread itself.
struct Turn(Option<Cell<Instant>>);

impl Turn {
    /// `threaded`: the caller is a pool thread.
    fn start(threaded: bool) -> Turn {
        Turn((threaded && crate::platform::thread_mode() == 1).then(|| Cell::new(Instant::now())))
    }

    fn give(&self) {
        if let Some(since) = &self.0 {
            if since.get().elapsed() >= SLICE {
                std::thread::yield_now();
                since.set(Instant::now());
            }
        }
    }
}

// ---------------------------------------------------------------------------
// run, run_with
// ---------------------------------------------------------------------------

/// Without threads the closures run on the main thread, in its tasks' polls:
/// a `join_all` of thirty would run them all in one, and the window would
/// stand still for all of them. So a pass of the loop begins no further one
/// once they have taken a tick of it; the rest wait for the next pass.
mod inline {
    use super::*;
    use core::sync::atomic::AtomicU32;

    const TICK_US: u32 = 16_667;
    /// The pass that last ran a closure, and what its closures took (main
    /// thread only).
    static PASS: AtomicU32 = AtomicU32::new(u32::MAX);
    static SPENT: AtomicU32 = AtomicU32::new(0);

    /// Whether another one may begin in this pass. An executor that is not
    /// ours has passes we do not see: there always.
    pub(super) fn may_begin(waker: &Waker) -> bool {
        PASS.load(Relaxed) != crate::executor::PASSES.load(Relaxed)
            || SPENT.load(Relaxed) < TICK_US
            || !crate::waker::is_ours(waker)
    }

    pub(super) fn timed(work: impl FnOnce()) {
        let pass = crate::executor::PASSES.load(Relaxed);
        let before = if PASS.load(Relaxed) == pass { SPENT.load(Relaxed) } else { 0 };
        let start = Instant::now();
        work();
        let took = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
        SPENT.store(before.saturating_add(took), Relaxed);
        PASS.store(pass, Relaxed);
    }
}

type Outcome<R> = Result<R, Box<dyn Any + Send>>;

enum State<F, R> {
    /// Not begun: on the queue, or stranded.
    Waiting(F),
    Running,
    Done(Outcome<R>),
    /// The result was taken, or nobody wants it.
    Over,
}

struct Shared<F, R> {
    state: Mutex<(State<F, R>, Option<Waker>)>,
    gone: Arc<AtomicBool>,
}

impl<F: FnOnce(&Job) -> R, R> Shared<F, R> {
    /// Runs the closure, if it still waits.
    fn go(&self, threaded: bool) {
        let f = {
            let mut s = lock(&self.state);
            match core::mem::replace(&mut s.0, State::Running) {
                State::Waiting(f) => f,
                other => {
                    s.0 = other;
                    return;
                }
            }
        };
        let job = Job { gone: self.gone.clone(), turn: Turn::start(threaded) };
        // Unwind safety: what the closure left half done is lost with it, or
        // behind a lock that says it is poisoned.
        let r = catch_unwind(AssertUnwindSafe(|| f(&job)));
        let (unwanted, waker) = {
            let mut s = lock(&self.state);
            if self.gone.load(Relaxed) {
                s.0 = State::Over;
                (Some(r), None)
            } else {
                s.0 = State::Done(r);
                (None, s.1.take())
            }
        };
        drop(unwanted);
        if let Some(w) = waker {
            w.wake();
        }
    }
}

/// The future of [`run`] and [`run_with`]: the closure's result. The closure
/// is queued when this is made, not when it is first polled; dropping it
/// cancels the closure (see the module).
#[must_use = "dropping it cancels the closure: await it"]
pub struct Run<F, R> {
    shared: Arc<Shared<F, R>>,
    lane: &'static Lane,
}

impl<F, R> Run<F, R>
where
    F: FnOnce(&Job) -> R + Send + 'static,
    R: Send + 'static,
{
    pub(crate) fn start(lane: &'static Lane, f: F) -> Self {
        // The layer starts here, on the main thread, before a wake can come
        // from another one.
        crate::platform::init_for_clock();
        let shared = Arc::new(Shared {
            state: Mutex::new((State::Waiting(f), None)),
            gone: Arc::new(AtomicBool::new(false)),
        });
        let theirs = shared.clone();
        lane.submit(Box::new(move || theirs.go(true)));
        Run { shared, lane }
    }
}

impl<F: FnOnce(&Job) -> R, R> Future for Run<F, R> {
    type Output = R;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<R> {
        let mut tried = false;
        loop {
            // Before the state is looked at: a thread that ends after this
            // has done its work by then.
            let stranded = self.lane.stranded();
            {
                let mut s = lock(&self.shared.state);
                match core::mem::replace(&mut s.0, State::Over) {
                    State::Done(r) => {
                        drop(s);
                        return Poll::Ready(r.unwrap_or_else(|p| resume_unwind(p)));
                    }
                    State::Over => panic!("pool: a future polled after it was done"),
                    State::Waiting(f) if stranded && !tried => {
                        s.0 = State::Waiting(f);
                        if !inline::may_begin(cx.waker()) {
                            drop(s);
                            cx.waker().wake_by_ref();
                            return Poll::Pending;
                        }
                    }
                    other => {
                        s.0 = other;
                        s.1 = Some(cx.waker().clone());
                        return Poll::Pending;
                    }
                }
            }
            // No thread will: here and now, on the main thread.
            tried = true;
            inline::timed(|| self.shared.go(false));
        }
    }
}

impl<F, R> Drop for Run<F, R> {
    fn drop(&mut self) {
        let old = {
            let mut s = lock(&self.shared.state);
            self.shared.gone.store(true, Relaxed);
            s.1 = None;
            if matches!(s.0, State::Running) {
                return;
            }
            core::mem::replace(&mut s.0, State::Over)
        };
        // The closure (or a result nobody took), dropped outside the lock.
        drop(old);
    }
}

/// Runs `f` on a pool thread; awaiting the future gives its result. For work
/// that computes; see the module for what a thread is on which Mac, and
/// [`run_with`] for work that takes long.
pub fn run<R, F>(f: F) -> Run<impl FnOnce(&Job) -> R + Send + 'static, R>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    Run::start(&COMPUTE, move |_: &Job| f())
}

/// As [`run`], for a closure that takes long: it gets a [`Job`], which tells
/// it when nobody waits any more and, where threads are cooperative, keeps
/// the window live.
pub fn run_with<R, F>(f: F) -> Run<F, R>
where
    F: FnOnce(&Job) -> R + Send + 'static,
    R: Send + 'static,
{
    Run::start(&COMPUTE, f)
}

// ---------------------------------------------------------------------------
// map
// ---------------------------------------------------------------------------

struct Many<T, R, F> {
    f: F,
    state: Mutex<ManyState<T, R>>,
    gone: AtomicBool,
}

struct ManyState<T, R> {
    /// What is not begun: the items, with their places.
    items: std::iter::Enumerate<std::vec::IntoIter<T>>,
    results: Vec<Option<R>>,
    /// Items without a result yet.
    left: usize,
    panicked: Option<Box<dyn Any + Send>>,
    waker: Option<Waker>,
}

impl<T, R, F: Fn(T) -> R> Many<T, R, F> {
    /// Takes the next item and works on it. `false`: there is none.
    fn step(&self) -> bool {
        let Some((i, item)) = lock(&self.state).items.next() else { return false };
        // Unwind safety: as in `Shared::go`.
        let r = catch_unwind(AssertUnwindSafe(|| (self.f)(item)));
        let mut unwanted = None;
        let (w, rest) = {
            let mut s = lock(&self.state);
            match r {
                Ok(r) if self.gone.load(Relaxed) => unwanted = Some(r),
                Ok(r) => {
                    s.results[i] = Some(r);
                    s.left -= 1;
                }
                Err(p) => {
                    s.panicked = Some(p);
                }
            }
            if s.panicked.is_some() {
                // The rest is not begun.
                (s.waker.take(), Some(core::mem::replace(&mut s.items, Vec::new().into_iter().enumerate())))
            } else if s.left == 0 {
                (s.waker.take(), None)
            } else {
                (None, None)
            }
        };
        drop((unwanted, rest));
        if let Some(w) = w {
            w.wake();
        }
        true
    }
}

/// The future of [`map`]: the results, in the items' order.
#[must_use = "dropping it cancels the items not begun: await it"]
pub struct Map<T, R, F> {
    shared: Arc<Many<T, R, F>>,
}

/// Works on every item, as many at once as [`threads`], and gives the
/// results in the items' order. An item is taken by the next thread that is
/// free, so items may take different times; make each one worth some
/// milliseconds (a band of rows, not a pixel), as each costs two locks.
///
/// Between two items a cooperative thread gives the main thread its turn,
/// and without threads each poll does one item, so the window stays live as
/// long as single items are short. Dropping the future leaves the items not
/// begun.
pub fn map<T, R, F>(items: impl IntoIterator<Item = T>, f: F) -> Map<T, R, F>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> R + Send + Sync + 'static,
{
    crate::platform::init_for_clock();
    let items: Vec<T> = items.into_iter().collect();
    let n = items.len();
    let mut results = Vec::with_capacity(n);
    results.resize_with(n, || None);
    let shared = Arc::new(Many {
        f,
        state: Mutex::new(ManyState {
            items: items.into_iter().enumerate(),
            results,
            left: n,
            panicked: None,
            waker: None,
        }),
        gone: AtomicBool::new(false),
    });
    for _ in 0..threads().max(1).min(n) {
        let theirs = shared.clone();
        COMPUTE.submit(Box::new(move || {
            let turn = Turn::start(true);
            while theirs.step() {
                turn.give();
            }
        }));
    }
    Map { shared }
}

impl<T, R, F: Fn(T) -> R> Future for Map<T, R, F> {
    type Output = Vec<R>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<R>> {
        // First, as in `Run::poll`.
        let stranded = COMPUTE.stranded();
        if stranded && inline::may_begin(cx.waker()) {
            // No thread will: one item now, the next on the next pass, after
            // the event loop has looked at its events.
            inline::timed(|| {
                self.shared.step();
            });
        }
        let mut s = lock(&self.shared.state);
        if let Some(p) = s.panicked.take() {
            drop(s);
            resume_unwind(p);
        }
        if s.left == 0 {
            let results = core::mem::take(&mut s.results);
            drop(s);
            return Poll::Ready(results.into_iter().flatten().collect());
        }
        s.waker = Some(cx.waker().clone());
        drop(s);
        if stranded {
            cx.waker().wake_by_ref();
        }
        Poll::Pending
    }
}

impl<T, R, F> Drop for Map<T, R, F> {
    fn drop(&mut self) {
        let (items, results) = {
            let mut s = lock(&self.shared.state);
            self.shared.gone.store(true, Relaxed);
            s.waker = None;
            (
                core::mem::replace(&mut s.items, Vec::new().into_iter().enumerate()),
                core::mem::take(&mut s.results),
            )
        };
        drop((items, results));
    }
}

// ---------------------------------------------------------------------------
// spawn_blocking: the other lane, as a task
// ---------------------------------------------------------------------------

/// Runs `f`, a closure that waits (`std::fs`, `std::net`, a lock), off the
/// main thread, as a task: the handle gives its result, and dropping the
/// handle lets it run on. At most [`BLOCKING_THREADS`] such closures run at
/// once; the rest wait in order. [`JoinHandle::abort`](crate::JoinHandle::abort)
/// takes one off the queue that has not begun. Where there are no threads
/// (the Macintosh Plus) it runs on the main thread at the task's first poll.
///
/// For work that computes there is [`run`].
pub fn spawn_blocking<R, F>(f: F) -> crate::JoinHandle<R>
where
    R: Send + 'static,
    F: FnOnce() -> R + Send + 'static,
{
    crate::spawn_local(Run::start(&BLOCKING, move |_: &Job| f()))
}
