//! The timer queue: the pending sleeps, sorted by deadline, in a list whose
//! nodes live inside the (pinned) `Sleep` futures themselves, so any number
//! of timers needs no allocator. One Time Manager task is primed for the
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
    linked: bool,
    _pin: PhantomPinned,
}

impl Node {
    pub(crate) const fn new(deadline: u32) -> Self {
        Node { deadline, waker: None, next: null_mut(), linked: false, _pin: PhantomPinned }
    }

    pub(crate) fn deadline(&self) -> u32 {
        self.deadline
    }

    pub(crate) fn set_deadline(self: Pin<&mut Self>, deadline: u32) {
        let linked = self.linked;
        if linked {
            unlink(self.as_ref().get_ref() as *const Node as *mut Node);
        }
        // SAFETY: only a plain field is written; the node does not move.
        unsafe { self.get_unchecked_mut().deadline = deadline };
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
                    // Insert sorted (after equal deadlines: first come, first fired).
                    let mut link: *mut *mut Node = &mut t.head;
                    while !(*link).is_null() && !before((*p).deadline, (**link).deadline) {
                        link = &mut (**link).next;
                    }
                    (*p).next = *link;
                    *link = p;
                    (*p).linked = true;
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
    count: u32,
    /// The deadline the Time Manager task is primed for, if it is.
    armed: Option<u32>,
}

static TIMERS: MainCell<Timers> = MainCell::new(Timers { head: null_mut(), count: 0, armed: None });

fn unlink(p: *mut Node) {
    let old = TIMERS.with(|t| {
        // SAFETY: main thread; the list holds live pinned nodes.
        unsafe {
            let mut link: *mut *mut Node = &mut t.head;
            while !(*link).is_null() {
                if *link == p {
                    *link = (*p).next;
                    (*p).next = null_mut();
                    (*p).linked = false;
                    t.count -= 1;
                    return (*p).waker.take();
                }
                link = &mut (**link).next;
            }
            None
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
                (*h).next = null_mut();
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
