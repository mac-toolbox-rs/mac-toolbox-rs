//! [`join_all`] and [`select_all`]: many futures in one, each child polled
//! with a waker of its own, so a wake polls only the child it was for (a
//! pass over a join_all of 1000 sleeps polls the one that ended, not all
//! 1000). Each child takes a waker slot (see `waker`) for the group's life;
//! the slots go back to the free list after it, and their memory stays (a
//! high-water mark, as for tasks: see `waker`). Groups of fewer than 8
//! children, groups whose slots cannot be had (memory short), and groups
//! polled through a waker that is not this crate's poll every pending child
//! on each poll, as a plain `join_all` does.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};

use crate::waker::{self, Slot};

/// The children's wakers and which of them were woken.
struct Group {
    /// The group's slot and the children's; `None`: poll every child.
    slots: Option<(&'static Slot, Vec<&'static Slot>)>,
    /// Polled before (the first poll polls every child).
    started: bool,
}

/// Groups of fewer children poll them all on each wake (cheap), and take
/// no waker slots.
const PER_CHILD_FROM: usize = 8;

impl Group {
    fn new(n: usize) -> Group {
        let slots = if n >= PER_CHILD_FROM && n <= u16::MAX as usize { waker::take_group(n) } else { None };
        Group { slots, started: false }
    }

    /// Polls the children that need it: `poll(i, cx)` for child `i`, which
    /// returns whether the group is done (it then stops).
    fn poll(&mut self, cx: &mut Context<'_>, n: usize, mut poll: impl FnMut(usize, &mut Context<'_>) -> bool) {
        let poller = waker::slot_of(cx.waker());
        let (g, kids) = match (&self.slots, poller) {
            (Some((g, kids)), Some(_)) => (*g, kids),
            (Some((g, _)), None) => {
                // A waker not ours: the children's wakes cannot reach it.
                g.set_poller(None);
                for i in 0..n {
                    if poll(i, cx) {
                        return;
                    }
                }
                return;
            }
            (None, _) => {
                for i in 0..n {
                    if poll(i, cx) {
                        return;
                    }
                }
                return;
            }
        };
        g.set_poller(poller);
        let everyone = !self.started || g.take_foreign();
        if everyone {
            // The first poll, or a wake from another thread: look at every
            // child (those not woken are skipped after the first poll).
            let first = !self.started;
            self.started = true;
            let mut woken = g.take_children();
            while woken.pop().is_some() {}
            for (i, s) in kids.iter().enumerate() {
                if first || s.ready.take() {
                    s.ready.clear();
                    let w = s.waker();
                    let mut c = Context::from_waker(&w);
                    if poll(i, &mut c) {
                        return;
                    }
                }
            }
            return;
        }
        let mut woken = g.take_children();
        while let Some(s) = woken.pop() {
            if !s.ready.take() {
                continue;
            }
            let w = s.waker();
            let mut c = Context::from_waker(&w);
            if poll(s.tag(), &mut c) {
                // Done: the rest of the list is dropped with the group (the
                // slots are given back, unlisted, in `Drop`).
                return;
            }
        }
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        if let Some((g, kids)) = self.slots.take() {
            for s in kids {
                waker::give_grouped(s);
            }
            waker::give_grouped(g);
        }
    }
}

/// A child of a [`JoinAll`]: the future, then its output.
enum Child<F: Future> {
    Running(F),
    Done(F::Output),
    Taken,
}

/// The future of [`join_all`].
pub struct JoinAll<F: Future> {
    /// All the children in one block (one allocation, not one per child:
    /// the Memory Manager's `NewPtr` takes longer the more blocks the heap
    /// has, so a thousand small blocks cost seconds on a 68000). Pinned
    /// there: an element is never moved while it is `Running`.
    kids: Pin<Box<[Child<F>]>>,
    left: usize,
    group: Group,
}

/// Runs every future at once; gives their outputs in order. Each future is
/// polled only when it was woken (a waker per future: see the module). The
/// futures live in one allocation.
pub fn join_all<F: Future>(futs: impl IntoIterator<Item = F>) -> JoinAll<F> {
    let kids: Vec<Child<F>> = futs.into_iter().map(Child::Running).collect();
    let n = kids.len();
    JoinAll { kids: Box::into_pin(kids.into_boxed_slice()), left: n, group: Group::new(n) }
}

// The children are pinned in their own block: the JoinAll itself moves freely.
impl<F: Future> Unpin for JoinAll<F> {}

impl<F: Future> Future for JoinAll<F> {
    type Output = Vec<F::Output>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<F::Output>> {
        let this = self.get_mut();
        let n = this.kids.len();
        // SAFETY: the slice is pinned; its elements are never moved while
        // `Running` (a finished child is replaced in place, which drops the
        // future where it is), and the slice is never resized.
        let kids = unsafe { this.kids.as_mut().get_unchecked_mut() };
        let left = &mut this.left;
        this.group.poll(cx, n, |i, c| {
            let k = &mut kids[i];
            if let Child::Running(f) = k {
                // SAFETY: as above: `f` stays where it is until dropped.
                if let Poll::Ready(v) = unsafe { Pin::new_unchecked(f) }.poll(c) {
                    // The future is dropped at once, in place (its memory
                    // is the block's; its timers leave the queue).
                    *k = Child::Done(v);
                    *left -= 1;
                }
            }
            false
        });
        if this.left == 0 {
            // SAFETY: as above; no child is `Running` any more, so moving
            // the outputs out moves no future.
            let kids = unsafe { this.kids.as_mut().get_unchecked_mut() };
            Poll::Ready(
                kids.iter_mut()
                    .map(|k| match core::mem::replace(k, Child::Taken) {
                        Child::Done(v) => v,
                        _ => unreachable!("join_all: polled after it ended"),
                    })
                    .collect(),
            )
        } else {
            Poll::Pending
        }
    }
}

/// The future of [`select_all`].
pub struct SelectAll<F: Future> {
    /// All the futures in one block, pinned there.
    futs: Pin<Box<[F]>>,
    group: Group,
}

/// Runs every future at once; gives the output of the first to finish and
/// its index (of several ready in one poll, the one woken first; on the
/// first poll, the lowest index). The others are dropped with the
/// `SelectAll`. Each future is polled only when it was woken. Panics when
/// polled with no futures.
pub fn select_all<F: Future>(futs: impl IntoIterator<Item = F>) -> SelectAll<F> {
    let futs: Vec<F> = futs.into_iter().collect();
    let n = futs.len();
    SelectAll { futs: Box::into_pin(futs.into_boxed_slice()), group: Group::new(n) }
}

impl<F: Future> Unpin for SelectAll<F> {}

impl<F: Future> Future for SelectAll<F> {
    type Output = (F::Output, usize);
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<(F::Output, usize)> {
        let this = self.get_mut();
        assert!(!this.futs.is_empty(), "select_all of no futures");
        let n = this.futs.len();
        // SAFETY: the slice is pinned and never resized; no element moves.
        let futs = unsafe { this.futs.as_mut().get_unchecked_mut() };
        let mut out = None;
        this.group.poll(cx, n, |i, c| {
            // SAFETY: as above.
            if let Poll::Ready(v) = unsafe { Pin::new_unchecked(&mut futs[i]) }.poll(c) {
                out = Some((v, i));
                true
            } else {
                false
            }
        });
        match out {
            Some(o) => Poll::Ready(o),
            None => Poll::Pending,
        }
    }
}
