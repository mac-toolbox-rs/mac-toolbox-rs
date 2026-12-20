//! The timer queue: the pending sleeps, sorted by deadline, in a doubly
//! linked list whose nodes live inside the (pinned) `Sleep` futures
//! themselves, so any number of timers needs no allocator. A new sleep is
//! placed at the front when it ends before all the others, at the end when
//! it ends after them, else searched for from the sleep inserted last (a
//! burst of sleeps lands near the one before it, whatever the order of
//! their deadlines: 1000 sleeps made in descending order, a tick of the
//! clock apart now and then, take a few steps each, not hundreds); a sleep
//! dropped early unlinks itself without a search. One Time Manager task is primed for the
//! earliest deadline where the revised Time Manager is used; elsewhere the
//! loop's sleep is cut to the earliest deadline and the queue polls the
//! clock (a tick's resolution).

use core::marker::PhantomPinned;
use core::pin::Pin;
use core::ptr::null_mut;
use core::task::{Context, Poll, Waker};

use crate::platform::{self, MainCell};

/// `a` is before `b` (wrapping milliseconds: they are less than 24 days apart).
#[inline]
pub(crate) fn before(a: u32, b: u32) -> bool {
    (a.wrapping_sub(b) as i32) < 0
}

pub(crate) struct Node {
    deadline: u32,
    waker: Option<Waker>,
    next: *mut Node,
    prev: *mut Node,
    linked: bool,
    /// Polled before (a first poll that finds the deadline passed takes from
    /// the cooperative budget: see `Sleep`).
    polled: bool,
    _pin: PhantomPinned,
}

impl Node {
    pub(crate) const fn new(deadline: u32) -> Self {
        Node { deadline, waker: None, next: null_mut(), prev: null_mut(), linked: false, polled: false, _pin: PhantomPinned }
    }

    /// Whether this is the node's first poll (and marks it polled).
    pub(crate) fn first_poll(self: Pin<&mut Self>) -> bool {
        // SAFETY: a plain field; the node does not move.
        let n = unsafe { self.get_unchecked_mut() };
        !core::mem::replace(&mut n.polled, true)
    }

    pub(crate) fn deadline(&self) -> u32 {
        self.deadline
    }

    pub(crate) fn set_deadline(self: Pin<&mut Self>, deadline: u32) {
        let linked = self.linked;
        if linked {
            unlink(self.as_ref().get_ref() as *const Node as *mut Node);
        }
        // SAFETY: only plain fields are written; the node does not move.
        unsafe {
            let n = self.get_unchecked_mut();
            n.deadline = deadline;
            n.polled = false;
        }
    }

    /// Ready once the deadline has passed; else queued with the waker.
    pub(crate) fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        // SAFETY: the node is pinned (it never moves) and is unlinked in its
        // `Drop` before its memory goes, so the list's pointer to it is valid
        // while it is linked. Everything runs on the main thread, and the
        // list's code (`turn`, `unlink`) never runs while this function
        // holds `node`: it touches the waker only inside `TIMERS.with`, which
        // is not active here, and the link fields only inside it, as below.
        let node = unsafe { self.get_unchecked_mut() };
        let p = node as *mut Node;
        let now = platform::now_ms();
        if !before(now, node.deadline) {
            if node.linked {
                unlink(p);
            }
            return Poll::Ready(());
        }
        // The task's waker is cloned, and the old one dropped, outside the
        // queue's borrow: a foreign waker may run code that uses the queue.
        let old = match &node.waker {
            Some(w) if w.will_wake(cx.waker()) => None,
            _ => node.waker.replace(cx.waker().clone()),
        };
        drop(old);
        TIMERS.with(|t| {
            // SAFETY: as above; main thread.
            unsafe {
                if !(*p).linked {
                    // Insert sorted, after equal deadlines (first come, first
                    // fired), searching from the end.
                    let d = (*p).deadline;
                    // `after`: the last queued node due no later than `d`.
                    let after = if t.head.is_null() || before(d, (*t.head).deadline) {
                        // Sooner than every queued one: at the front.
                        null_mut()
                    } else if !before(d, (*t.tail).deadline) {
                        // Later than every queued one: at the end.
                        t.tail
                    } else {
                        // From the last node inserted (a burst of sleeps,
                        // in any order of deadlines, is inserted near the
                        // one before it), or the end.
                        let mut a = if t.hint.is_null() { t.tail } else { t.hint };
                        if before(d, (*a).deadline) {
                            while !a.is_null() && before(d, (*a).deadline) {
                                a = (*a).prev;
                            }
                        } else {
                            while !(*a).next.is_null() && !before(d, (*(*a).next).deadline) {
                                a = (*a).next;
                            }
                        }
                        a
                    };
                    let next = if after.is_null() { t.head } else { (*after).next };
                    (*p).prev = after;
                    (*p).next = next;
                    if after.is_null() {
                        t.head = p;
                    } else {
                        (*after).next = p;
                    }
                    if next.is_null() {
                        t.tail = p;
                    } else {
                        (*next).prev = p;
                    }
                    (*p).linked = true;
                    t.hint = p;
                    t.count += 1;
                }
            }
        });
        Poll::Pending
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        if self.linked {
            unlink(self);
        }
    }
}

struct Timers {
    head: *mut Node,
    tail: *mut Node,
    /// The node inserted last (null once it leaves the list): where the
    /// next insertion's search starts.
    hint: *mut Node,
    count: u32,
    /// The deadline the Time Manager task is primed for, if it is.
    armed: Option<u32>,
}

static TIMERS: MainCell<Timers> = MainCell::new(Timers { head: null_mut(), tail: null_mut(), hint: null_mut(), count: 0, armed: None });

/// Takes a linked node off the list (O(1)).
fn unlink(p: *mut Node) {
    let old = TIMERS.with(|t| {
        // SAFETY: main thread; the list holds live pinned nodes, and `p` is
        // one of them (callers check `linked`).
        unsafe {
            if !(*p).linked {
                return None;
            }
            let (prev, next) = ((*p).prev, (*p).next);
            if t.hint == p {
                t.hint = if prev.is_null() { next } else { prev };
            }
            if prev.is_null() {
                t.head = next;
            } else {
                (*prev).next = next;
            }
            if next.is_null() {
                t.tail = prev;
            } else {
                (*next).prev = prev;
            }
            (*p).next = null_mut();
            (*p).prev = null_mut();
            (*p).linked = false;
            t.count -= 1;
            (*p).waker.take()
        }
    });
    // Dropped outside the queue's borrow (a foreign waker's drop may use it).
    drop(old);
}

/// Wakes the sleeps whose deadline has passed, then primes the Time
/// Manager task for the next one (or takes it out). Main thread.
pub(crate) fn turn() {
    let fired = platform::timer_take_fired();
    let now = platform::now_ms();
    loop {
        let w = TIMERS.with(|t| {
            let h = t.head;
            // SAFETY: main thread; live nodes.
            unsafe {
                if h.is_null() || before(now, (*h).deadline) {
                    return None;
                }
                t.head = (*h).next;
                if t.hint == h {
                    t.hint = t.head;
                }
                if t.head.is_null() {
                    t.tail = null_mut();
                } else {
                    (*t.head).prev = null_mut();
                }
                (*h).next = null_mut();
                (*h).prev = null_mut();
                (*h).linked = false;
                t.count -= 1;
                Some((*h).waker.take())
            }
        });
        match w {
            Some(Some(w)) => w.wake(),
            Some(None) => {}
            None => break,
        }
    }
    if !platform::timer_available() {
        return;
    }
    let (next, armed) = TIMERS.with(|t| {
        // SAFETY: main thread; live nodes.
        let next = if t.head.is_null() { None } else { Some(unsafe { (*t.head).deadline }) };
        (next, t.armed)
    });
    match next {
        Some(d) if armed != Some(d) || fired => {
            platform::timer_arm(d.wrapping_sub(now).min(0x7FFF_0000));
            TIMERS.with(|t| t.armed = Some(d));
        }
        None if armed.is_some() => {
            platform::timer_disarm();
            TIMERS.with(|t| t.armed = None);
        }
        _ => {}
    }
}

/// Ticks until the earliest deadline (0 when one has passed), at most `max`.
pub(crate) fn sleep_ticks(max: u32) -> u32 {
    let next = TIMERS.with(|t| {
        // SAFETY: main thread; live nodes.
        if t.head.is_null() {
            None
        } else {
            Some(unsafe { (*t.head).deadline })
        }
    });
    match next {
        None => max,
        Some(d) => {
            let now = platform::now_ms();
            if !before(now, d) {
                0
            } else {
                max.min(platform::ms_to_ticks(d.wrapping_sub(now)))
            }
        }
    }
}

/// Timers queued.
pub(crate) fn count() -> u32 {
    TIMERS.with(|t| t.count)
}

/// At exit: the Time Manager task out.
pub(crate) fn shutdown() {
    platform::timer_disarm();
    TIMERS.with(|t| t.armed = None);
}
