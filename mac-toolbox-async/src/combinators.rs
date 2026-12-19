//! Combinators: [`join`], [`join3`], [`select`], [`race`], [`yield_now`],
//! and with `alloc` [`join_all`]. Dropping a combinator drops the futures
//! in it, which is how the loser of a `select` is cancelled.

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};

/// Gives the other tasks a turn: Pending once, waking itself.
pub fn yield_now() -> YieldNow {
    YieldNow(false)
}

pub struct YieldNow(bool);

impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// The future of [`join`].
pub struct Join<A: Future, B: Future> {
    a: A,
    b: B,
    ra: Option<A::Output>,
    rb: Option<B::Output>,
}

/// Runs both futures at once; gives both outputs.
pub fn join<A: Future, B: Future>(a: A, b: B) -> Join<A, B> {
    Join { a, b, ra: None, rb: None }
}

impl<A: Future, B: Future> Future for Join<A, B> {
    type Output = (A::Output, B::Output);
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // SAFETY: structural pinning of `a` and `b` (never moved out of a
        // pinned Join; no Drop impl); the outputs are not pinned.
        let this = unsafe { self.get_unchecked_mut() };
        if this.ra.is_none() {
            // SAFETY: as above.
            if let Poll::Ready(v) = unsafe { Pin::new_unchecked(&mut this.a) }.poll(cx) {
                this.ra = Some(v);
            }
        }
        if this.rb.is_none() {
            // SAFETY: as above.
            if let Poll::Ready(v) = unsafe { Pin::new_unchecked(&mut this.b) }.poll(cx) {
                this.rb = Some(v);
            }
        }
        if this.ra.is_some() && this.rb.is_some() {
            Poll::Ready((this.ra.take().unwrap(), this.rb.take().unwrap()))
        } else {
            Poll::Pending
        }
    }
}

/// Runs three futures at once.
pub async fn join3<A: Future, B: Future, C: Future>(a: A, b: B, c: C) -> (A::Output, B::Output, C::Output) {
    let ((x, y), z) = join(join(a, b), c).await;
    (x, y, z)
}

/// One of two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

/// The future of [`select`].
pub struct Select<A, B> {
    a: A,
    b: B,
}

/// Runs both; gives the output of the first to finish (`a` is polled first).
/// The other is dropped with the `Select`.
pub fn select<A: Future, B: Future>(a: A, b: B) -> Select<A, B> {
    Select { a, b }
}

impl<A: Future, B: Future> Future for Select<A, B> {
    type Output = Either<A::Output, B::Output>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // SAFETY: structural pinning of `a` and `b` (never moved out of a
        // pinned Select; no Drop impl).
        let (a, b) = unsafe {
            let this = self.get_unchecked_mut();
            (Pin::new_unchecked(&mut this.a), Pin::new_unchecked(&mut this.b))
        };
        if let Poll::Ready(v) = a.poll(cx) {
            return Poll::Ready(Either::Left(v));
        }
        if let Poll::Ready(v) = b.poll(cx) {
            return Poll::Ready(Either::Right(v));
        }
        Poll::Pending
    }
}

/// [`select`] of two futures with one output type.
pub async fn race<T>(a: impl Future<Output = T>, b: impl Future<Output = T>) -> T {
    match select(a, b).await {
        Either::Left(v) | Either::Right(v) => v,
    }
}

/// Runs every future at once; gives their outputs in order.
#[cfg(feature = "alloc")]
pub async fn join_all<F: Future>(futs: impl IntoIterator<Item = F>) -> alloc::vec::Vec<F::Output> {
    use alloc::boxed::Box;
    use alloc::vec::Vec;
    let mut futs: Vec<Pin<Box<F>>> = futs.into_iter().map(Box::pin).collect();
    let mut outs: Vec<Option<F::Output>> = futs.iter().map(|_| None).collect();
    core::future::poll_fn(|cx| {
        let mut all = true;
        for (f, o) in futs.iter_mut().zip(outs.iter_mut()) {
            if o.is_none() {
                match f.as_mut().poll(cx) {
                    Poll::Ready(v) => *o = Some(v),
                    Poll::Pending => all = false,
                }
            }
        }
        if all {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
    outs.into_iter().map(|o| o.unwrap()).collect()
}
