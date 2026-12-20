//! Time: [`Instant`], [`sleep`], [`timeout`], [`interval`], on
//! `core::time::Duration`, so code ported from tokio reads the same.
//!
//! The clock is `Microseconds` where the system has it (System 7 on), else
//! `TickCount` (a tick is 1/60 s); with std it is the C library's clock. A
//! sleep ends when the Time Manager task fires (the revised Time Manager:
//! System 6.0.3 on, every PowerPC Mac) or, elsewhere, on the first pass of
//! the loop after its deadline: a tick's resolution. Instants are
//! milliseconds in 32 bits: durations up to 24 days.

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use core::time::Duration;

use crate::platform;
use crate::timer::Node;

/// Milliseconds of a duration, at most about 24 days.
fn ms(d: Duration) -> u32 {
    // Plain divisions, which LLVM works out at compile time for a constant
    // duration (`sleep(Duration::from_millis(300))` costs nothing here); a
    // duration made at run time costs the divisions (and
    // `Duration::from_millis` itself two 64-bit ones): `sleep_ms` has none.
    let secs = d.as_secs().min(2_000_000) as u32;
    let ms = secs * 1000 + d.subsec_millis();
    // A part of a millisecond counts as one (a sleep never ends early).
    if d.subsec_nanos() % 1_000_000 != 0 {
        ms + 1
    } else {
        ms
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instant(u32);

impl Instant {
    pub fn now() -> Instant {
        platform::init_for_clock();
        Instant(platform::now_ms())
    }

    /// The time since `earlier` (zero if `earlier` is later).
    pub fn duration_since(&self, earlier: Instant) -> Duration {
        let d = self.0.wrapping_sub(earlier.0);
        if (d as i32) < 0 {
            Duration::ZERO
        } else {
            Duration::from_millis(d as u64)
        }
    }

    pub fn elapsed(&self) -> Duration {
        Instant::now().duration_since(*self)
    }

    /// The clock's value in milliseconds.
    pub fn as_millis(&self) -> u32 {
        self.0
    }
}

impl core::ops::Add<Duration> for Instant {
    type Output = Instant;
    fn add(self, d: Duration) -> Instant {
        Instant(self.0.wrapping_add(ms(d)))
    }
}

impl core::ops::Sub for Instant {
    type Output = Duration;
    fn sub(self, earlier: Instant) -> Duration {
        self.duration_since(earlier)
    }
}

/// The future of [`sleep`] and [`sleep_until`]. Dropping it takes it off
/// the timer queue.
pub struct Sleep {
    node: Node,
}

/// Waits for `d`.
pub fn sleep(d: Duration) -> Sleep {
    sleep_until(Instant::now() + d)
}

/// [`sleep`] for `ms` milliseconds, without a `Duration`: on a 68000,
/// `Duration::from_millis` costs two 64-bit divisions (library calls of a
/// few thousand cycles each), more than the sleep's own work; a program that
/// starts sleeps by the thousand saves that here.
pub fn sleep_ms(ms: u32) -> Sleep {
    platform::init_for_clock();
    Sleep { node: Node::new(platform::now_ms().wrapping_add(ms.min(2_000_000_000))) }
}

/// Waits until `t`.
pub fn sleep_until(t: Instant) -> Sleep {
    Sleep { node: Node::new(t.0) }
}

impl Sleep {
    pub fn deadline(&self) -> Instant {
        Instant(self.node.deadline())
    }

    /// Moves the deadline (the sleep may then end at once).
    pub fn reset(self: Pin<&mut Self>, t: Instant) {
        self.node().set_deadline(t.0);
    }

    fn node(self: Pin<&mut Self>) -> Pin<&mut Node> {
        // SAFETY: structural pinning: `node` is never moved out of a pinned
        // Sleep, and Sleep has no Unpin impl of its own (Node is !Unpin).
        unsafe { self.map_unchecked_mut(|s| &mut s.node) }
    }
}

impl Future for Sleep {
    type Output = ();
    /// A sleep whose deadline has passed at its first poll (`sleep(ZERO)`,
    /// an `interval` running late) takes a unit of the cooperative budget,
    /// as I/O that completes at once does: a loop of such sleeps gives the
    /// other tasks and the event loop a turn every 8 of them or every tick
    /// (as tokio's budget does).
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let first = self.as_mut().node().first_poll();
        match self.node().poll(cx) {
            Poll::Ready(()) if first && !platform::coop_consume() => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            r => r,
        }
    }
}

/// [`timeout`] ran out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Elapsed;

impl core::fmt::Display for Elapsed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("timed out")
    }
}

impl From<Elapsed> for crate::io::Error {
    fn from(_: Elapsed) -> Self {
        crate::io::Error::new(crate::io::ErrorKind::TimedOut)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Elapsed {}

#[cfg(feature = "std")]
impl From<Elapsed> for std::io::Error {
    fn from(_: Elapsed) -> Self {
        std::io::Error::from(std::io::ErrorKind::TimedOut)
    }
}

/// The future of [`timeout`]. When the time runs out the inner future is
/// dropped with the `Timeout` (which cancels it: see each source).
pub struct Timeout<F> {
    fut: F,
    sleep: Sleep,
}

/// Runs `fut` for at most `d`: `Err(Elapsed)` when the time runs out first.
pub fn timeout<F: Future>(d: Duration, fut: F) -> Timeout<F> {
    Timeout { fut, sleep: sleep(d) }
}

impl<F: Future> Future for Timeout<F> {
    type Output = Result<F::Output, Elapsed>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // SAFETY: structural pinning of both fields: neither is moved out of
        // a pinned Timeout (no Unpin impl beyond the auto one, no Drop).
        let (fut, sleep) = unsafe {
            let this = self.get_unchecked_mut();
            (Pin::new_unchecked(&mut this.fut), Pin::new_unchecked(&mut this.sleep))
        };
        if let Poll::Ready(v) = fut.poll(cx) {
            return Poll::Ready(Ok(v));
        }
        match sleep.poll(cx) {
            Poll::Ready(()) => Poll::Ready(Err(Elapsed)),
            Poll::Pending => Poll::Pending,
        }
    }
}

/// Ticks every `period`: the first `tick` at once, then one per period
/// (a late tick does not make the next ones come sooner: they keep the
/// period from the late one).
pub struct Interval {
    next: Instant,
    period: Duration,
}

/// An [`Interval`] of `period`.
pub fn interval(period: Duration) -> Interval {
    Interval { next: Instant::now(), period }
}

impl Interval {
    /// Waits for the next tick; gives its scheduled time.
    pub async fn tick(&mut self) -> Instant {
        let at = self.next;
        sleep_until(at).await;
        let now = Instant::now();
        // Skip the ticks missed while away.
        self.next = if (now - at) > self.period { now + self.period } else { at + self.period };
        at
    }

    pub fn period(&self) -> Duration {
        self.period
    }
}
