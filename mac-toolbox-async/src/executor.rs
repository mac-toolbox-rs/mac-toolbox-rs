//! The executors and the runtime's pass.
//!
//! A pass ([`runtime::poll`](crate::runtime::poll)): the reactor's turn
//! (completed calls wake their futures, orphaned operations are freed), the
//! timer queue's turn (expired sleeps wake), then each task whose waker was
//! called is polled once, on the main thread. Tasks may therefore use the
//! Toolbox between two awaits. A pass stops polling after 2 ticks, leaving
//! the rest ready for the next pass, so an event loop keeps getting events.
//!
//! Passes nest: a task that calls `block_on` (or runs an `Executor`, or a
//! modal dialog whose filter polls) starts a pass inside its own poll. That
//! pass turns the reactor and the timers, polls its own future(s), and
//! polls the other woken tasks of `spawn_local`; the task whose poll is
//! under way further up the stack is skipped (it is borrowed) and kept for
//! a later pass. So each level of nesting is a different task, and the depth
//! is at most the number of tasks that call `block_on` at once: there is no
//! fixed limit (until 2026-12-19 there was one, 4, past which a pass polled
//! only its own future, and a fifth nested `block_on` waiting on another
//! task hung silently). What bounds it is the stack: on 68k a nested pass
//! with less than `NEST_STACK` bytes of stack left panics with a message
//! saying so, rather than run into the heap (system error 28).

use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use core::task::{Context, Poll};

use crate::platform::{self, Flag};
use crate::timer;
use crate::waker::{self, Slot};

/// Passes polling `spawn_local` tasks now (nested ones included).
static DEPTH: AtomicU32 = AtomicU32::new(0);
/// The stack a nested pass wants left below it (68k): a task's poll, the
/// reactor's turn and the system's traps and interrupts.
#[cfg_attr(not(feature = "alloc"), allow(dead_code))]
pub(crate) const NEST_STACK: usize = 1536;
/// A turn ran inside a pass (see `turn`).
static NESTED_TURN: Flag = Flag::new();

pub(crate) static PASSES: AtomicU32 = AtomicU32::new(0);
pub(crate) static POLLS: AtomicU32 = AtomicU32::new(0);
/// Passes that stopped at the 2-tick budget with tasks still ready.
pub(crate) static BUDGET_STOPS: AtomicU32 = AtomicU32::new(0);

fn bump(c: &AtomicU32) {
    c.store(c.load(Relaxed).wrapping_add(1), Relaxed);
}

/// The ticks a pass may poll tasks for.
const PASS_TICKS: u32 = 2;

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
fn ticks() -> u32 {
    // SAFETY: TickCount has no arguments (the low-memory Ticks).
    unsafe { mac_toolbox_sys::TickCount() }
}

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn ticks() -> u32 {
    (platform::now_ms() / 50).wrapping_mul(3)
}

/// The reactor's and the timers' turn. Clears `PENDING` first, so a wake
/// that comes during the pass shows on the next one.
pub(crate) fn turn() {
    platform::init();
    bump(&PASSES);
    // Takes PENDING, then looks at the calls in flight. PENDING must not be
    // cleared after that look: a completion between the two would be lost
    // (its future never woken; seen on the Plus, where calls really are
    // asynchronous).
    platform::turn_io();
    timer::turn();
    if DEPTH.load(Relaxed) > 0 {
        // A nested pass (block_on in a task, a modal filter) took PENDING:
        // the outer pass's loop must not sleep past what it woke
        // (`Polling`'s drop says so).
        NESTED_TURN.set();
    }
}

/// Polls one task with a fresh cooperative budget. Gives true when done.
pub(crate) fn poll_task(fut: Pin<&mut dyn Future<Output = ()>>, slot: &'static Slot) -> bool {
    bump(&POLLS);
    platform::coop_reset();
    let w = slot.waker();
    let mut cx = Context::from_waker(&w);
    fut.poll(&mut cx).is_ready()
}

/// A guard for a pass's polling of `spawn_local` tasks (counts the nesting).
#[cfg_attr(not(feature = "alloc"), allow(dead_code))]
pub(crate) struct Polling(());

#[cfg_attr(not(feature = "alloc"), allow(dead_code))]
impl Polling {
    pub(crate) fn enter() -> Polling {
        let d = DEPTH.load(Relaxed);
        if d > 0 {
            platform::check_nest_stack(d, NEST_STACK);
        }
        DEPTH.store(d + 1, Relaxed);
        Polling(())
    }
}

impl Drop for Polling {
    fn drop(&mut self) {
        let d = DEPTH.load(Relaxed) - 1;
        DEPTH.store(d, Relaxed);
        if d == 0 && NESTED_TURN.take() {
            platform::pending().set();
        }
    }
}

/// A pass's time budget: true while it may poll another task.
pub(crate) struct PassClock {
    start: u32,
}

impl PassClock {
    pub(crate) fn start() -> Self {
        PassClock { start: ticks() }
    }
    pub(crate) fn left(&self) -> bool {
        ticks().wrapping_sub(self.start) < PASS_TICKS
    }
    /// Stopped with work left: the next sleep must be 0.
    pub(crate) fn stopped() {
        bump(&BUDGET_STOPS);
        platform::pending().set();
    }
}

/// How long the loop may sleep: 0 when something is ready, else until the
/// next timer or a cap while calls are in flight, at most `max` ticks.
pub(crate) fn sleep_ticks(max: u32) -> u32 {
    if platform::pending().get() {
        return 0;
    }
    #[cfg(feature = "alloc")]
    if waker::any_ready() {
        return 0;
    }
    let t = timer::sleep_ticks(max);
    platform::io_sleep_cap(t)
}

/// [`Executor::spawn`] found every place taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Full;

/// An executor for up to `N` tasks that the program pins itself
/// (`core::pin::pin!`), so it needs no allocator: the Macintosh 128K and
/// Plus without std. Not `Send`: it and its tasks stay on the main thread.
/// With `alloc`, its passes also run the tasks of
/// [`spawn_local`](crate::spawn_local).
pub struct Executor<'a, const N: usize> {
    tasks: [Option<(Pin<&'a mut dyn Future<Output = ()>>, &'static Slot)>; N],
    max_sleep: u32,
    _main: PhantomData<*const ()>,
}

impl<const N: usize> Default for Executor<'_, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, const N: usize> Executor<'a, N> {
    pub fn new() -> Self {
        platform::init();
        Executor { tasks: [const { None }; N], max_sleep: 30, _main: PhantomData }
    }

    /// The longest sleep of [`Executor::run`] between passes (ticks; 30).
    pub fn set_max_sleep(&mut self, ticks: u32) {
        self.max_sleep = ticks;
    }

    /// Adds a task. `Err(Full)` when the `N` places (or, without `alloc`,
    /// the 32 wakers) are taken.
    pub fn spawn(&mut self, task: Pin<&'a mut dyn Future<Output = ()>>) -> Result<(), Full> {
        let Some(place) = self.tasks.iter_mut().find(|t| t.is_none()) else {
            return Err(Full);
        };
        let slot = waker::take().ok_or(Full)?;
        waker::wake_slot(slot);
        *place = Some((task, slot));
        Ok(())
    }

    /// Tasks not finished.
    pub fn len(&self) -> usize {
        self.tasks.iter().filter(|t| t.is_some()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// One pass: the reactor, the timers, then each woken task once. Gives
    /// true while tasks remain. For a program's own event loop, with
    /// [`Executor::sleep_ticks`].
    pub fn poll_once(&mut self) -> bool {
        turn();
        let clock = PassClock::start();
        {
            for place in self.tasks.iter_mut() {
                let Some((task, slot)) = place else { continue };
                if !slot.ready.get() {
                    continue;
                }
                if !clock.left() {
                    PassClock::stopped();
                    break;
                }
                slot.ready.clear();
                if poll_task(task.as_mut(), slot) {
                    let s = *slot;
                    *place = None;
                    waker::give(s);
                }
            }
        }
        #[cfg(feature = "alloc")]
        {
            let _p = Polling::enter();
            crate::local::poll_ready(&clock);
        }
        !self.is_empty()
    }

    /// How long a loop may sleep before the next pass (ticks, at most `max`).
    pub fn sleep_ticks(&self, max: u32) -> u32 {
        sleep_ticks(max)
    }

    /// Runs until every task has finished, sleeping between passes.
    pub fn run(&mut self) {
        while self.poll_once() {
            platform::idle_wait(self.sleep_ticks(self.max_sleep));
        }
    }
}

impl<const N: usize> Drop for Executor<'_, N> {
    fn drop(&mut self) {
        for place in self.tasks.iter_mut() {
            if let Some((_, slot)) = place.take() {
                waker::give(slot);
            }
        }
    }
}

/// Runs `fut` to its end on the main thread, sleeping between passes. The
/// tasks of [`spawn_local`](crate::spawn_local) run meanwhile, also when
/// `block_on` is called from inside a task (all but that task, whose poll
/// is waiting for this call: see the module).
pub fn block_on<F: Future>(mut fut: F) -> F::Output {
    platform::init();
    // Pinned where it is (the argument's own place), not moved into a
    // second copy: one copy of the future on the stack, not two (`pin!`
    // would move it; on a 68k without an allocator every byte of the stack
    // counts).
    // SAFETY: `fut` is this function's own by-value argument and is shadowed
    // here, so it is never moved again; it is dropped in place when the
    // function returns or unwinds.
    let mut fut = unsafe { Pin::new_unchecked(&mut fut) };
    let slot = waker::take().expect("aio: no waker slot for block_on");
    struct Give(&'static Slot);
    impl Drop for Give {
        fn drop(&mut self) {
            waker::give(self.0);
        }
    }
    let _give = Give(slot);
    slot.ready.set();
    let w = slot.waker();
    loop {
        turn();
        if slot.ready.take() {
            platform::coop_reset();
            bump(&POLLS);
            if let Poll::Ready(v) = fut.as_mut().poll(&mut Context::from_waker(&w)) {
                return v;
            }
        }
        #[cfg(feature = "alloc")]
        {
            let _p = Polling::enter();
            crate::local::poll_ready(&PassClock::start());
        }
        if !slot.ready.get() {
            platform::idle_wait(sleep_ticks(30));
        }
    }
}
