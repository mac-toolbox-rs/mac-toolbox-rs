//! Main-thread channels between tasks (`alloc`): [`channel`] (many
//! messages) and [`oneshot`] (one), and [`Notify`]. Not `Send`: tasks all
//! run on the main thread. With std, [`thread_channel`] carries messages
//! from std threads to a task.
//!
//! For a `Mutex` held across an await, a `Semaphore` or an `RwLock`, the
//! executor-agnostic crates work unchanged on this runtime (async-lock's
//! `Mutex` and `Semaphore` were run on a Macintosh Plus and a Quadra 800).

use alloc::collections::VecDeque;
use alloc::rc::Rc;
use core::cell::RefCell;
use core::future::{poll_fn, Future};
use core::task::{Poll, Waker};

struct Chan<T> {
    queue: VecDeque<T>,
    rx_waker: Option<Waker>,
    senders: usize,
    receiver: bool,
}

/// A channel's sending half (cloneable).
pub struct Sender<T> {
    chan: Rc<RefCell<Chan<T>>>,
}

/// A channel's receiving half.
pub struct Receiver<T> {
    chan: Rc<RefCell<Chan<T>>>,
}

/// The receiver has gone: the message comes back.
#[derive(Debug, PartialEq, Eq)]
pub struct SendError<T>(pub T);

/// A channel without a bound.
pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let chan = Rc::new(RefCell::new(Chan { queue: VecDeque::new(), rx_waker: None, senders: 1, receiver: true }));
    (Sender { chan: chan.clone() }, Receiver { chan })
}

impl<T> Sender<T> {
    /// Queues `value` (never waits).
    pub fn send(&self, value: T) -> Result<(), SendError<T>> {
        let w = {
            let mut c = self.chan.borrow_mut();
            if !c.receiver {
                return Err(SendError(value));
            }
            c.queue.push_back(value);
            c.rx_waker.take()
        };
        if let Some(w) = w {
            w.wake();
        }
        Ok(())
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.chan.borrow_mut().senders += 1;
        Sender { chan: self.chan.clone() }
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let w = {
            let mut c = self.chan.borrow_mut();
            c.senders -= 1;
            if c.senders == 0 {
                c.rx_waker.take()
            } else {
                None
            }
        };
        if let Some(w) = w {
            w.wake();
        }
    }
}

impl<T> Receiver<T> {
    /// The next message; `None` once every sender is gone and the queue is empty.
    pub fn recv(&mut self) -> impl Future<Output = Option<T>> + '_ {
        poll_fn(move |cx| {
            let mut c = self.chan.borrow_mut();
            if let Some(v) = c.queue.pop_front() {
                return Poll::Ready(Some(v));
            }
            if c.senders == 0 {
                return Poll::Ready(None);
            }
            c.rx_waker = Some(cx.waker().clone());
            Poll::Pending
        })
    }

    /// A message if one is queued.
    pub fn try_recv(&mut self) -> Option<T> {
        self.chan.borrow_mut().queue.pop_front()
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        let queued = {
            let mut c = self.chan.borrow_mut();
            c.receiver = false;
            core::mem::take(&mut c.queue)
        };
        // Dropped after the borrow: a message may hold a Sender of this channel.
        drop(queued);
    }
}

/// The sending half of a [`oneshot`].
pub struct OneSender<T> {
    tx: Sender<T>,
}

/// The receiving half of a [`oneshot`]: a future of the value, `None` if the
/// sender was dropped without sending.
pub struct OneReceiver<T> {
    rx: Receiver<T>,
}

/// A channel for one value.
pub fn oneshot<T>() -> (OneSender<T>, OneReceiver<T>) {
    let (tx, rx) = channel();
    (OneSender { tx }, OneReceiver { rx })
}

impl<T> OneSender<T> {
    pub fn send(self, value: T) -> Result<(), SendError<T>> {
        self.tx.send(value)
    }
}

impl<T> Future for OneReceiver<T> {
    type Output = Option<T>;
    fn poll(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> Poll<Option<T>> {
        let fut = self.rx.recv();
        let mut fut = core::pin::pin!(fut);
        fut.as_mut().poll(cx)
    }
}

/// Wakes tasks that wait for it, as tokio's `Notify` does:
/// [`Notify::notify_one`] wakes one waiter (or, with none, lets the next
/// [`Notify::notified`] end at once), [`Notify::notify_waiters`] wakes all
/// those waiting now. Share it with an `Rc`.
pub struct Notify {
    state: RefCell<NotifyState>,
}

struct NotifyState {
    /// A `notify_one` with nobody waiting.
    permit: bool,
    /// Bumped by `notify_waiters`.
    generation: u32,
    /// Waiting futures, oldest first: their flag (set when chosen) and waker.
    waiters: VecDeque<(Rc<core::cell::Cell<bool>>, Option<Waker>)>,
}

impl Default for Notify {
    fn default() -> Self {
        Self::new()
    }
}

impl Notify {
    pub fn new() -> Self {
        Notify { state: RefCell::new(NotifyState { permit: false, generation: 0, waiters: VecDeque::new() }) }
    }

    /// Wakes the oldest waiter, or keeps a permit for the next one.
    pub fn notify_one(&self) {
        let w = {
            let mut st = self.state.borrow_mut();
            match st.waiters.pop_front() {
                Some((flag, w)) => {
                    flag.set(true);
                    w
                }
                None => {
                    st.permit = true;
                    None
                }
            }
        };
        if let Some(w) = w {
            w.wake();
        }
    }

    /// Wakes every task waiting now (keeps no permit).
    pub fn notify_waiters(&self) {
        let ws: VecDeque<_> = {
            let mut st = self.state.borrow_mut();
            st.generation = st.generation.wrapping_add(1);
            core::mem::take(&mut st.waiters)
        };
        for (flag, w) in ws {
            flag.set(true);
            if let Some(w) = w {
                w.wake();
            }
        }
    }

    /// Waits for a notification.
    pub fn notified(&self) -> Notified<'_> {
        let generation = self.state.borrow().generation;
        Notified { notify: self, generation, flag: None, done: false }
    }
}

/// The future of [`Notify::notified`].
pub struct Notified<'a> {
    notify: &'a Notify,
    generation: u32,
    flag: Option<Rc<core::cell::Cell<bool>>>,
    done: bool,
}

impl Future for Notified<'_> {
    type Output = ();
    fn poll(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> Poll<()> {
        let this = &mut *self;
        if this.done {
            return Poll::Ready(());
        }
        let mut st = this.notify.state.borrow_mut();
        let chosen = this.flag.as_ref().is_some_and(|f| f.get());
        if chosen || st.generation != this.generation {
            this.done = true;
            this.flag = None;
            return Poll::Ready(());
        }
        if this.flag.is_none() && st.permit {
            st.permit = false;
            this.done = true;
            return Poll::Ready(());
        }
        match &this.flag {
            Some(f) => {
                // Registered: refresh the waker.
                if let Some(e) = st.waiters.iter_mut().find(|(g, _)| Rc::ptr_eq(g, f)) {
                    e.1 = Some(cx.waker().clone());
                }
            }
            None => {
                let f = Rc::new(core::cell::Cell::new(false));
                st.waiters.push_back((f.clone(), Some(cx.waker().clone())));
                this.flag = Some(f);
            }
        }
        Poll::Pending
    }
}

impl Drop for Notified<'_> {
    fn drop(&mut self) {
        let Some(f) = self.flag.take() else { return };
        if f.get() {
            // Chosen by notify_one but dropped before it saw it: pass the
            // notification on (as tokio does).
            if !self.done {
                self.notify.notify_one();
            }
            return;
        }
        let gone = {
            let mut st = self.notify.state.borrow_mut();
            st.waiters.iter().position(|(g, _)| Rc::ptr_eq(g, &f)).and_then(|i| st.waiters.remove(i))
        };
        // The waker dropped outside the borrow.
        drop(gone);
    }
}

#[cfg(feature = "std")]
pub use thread::*;

#[cfg(feature = "std")]
mod thread {
    //! From std threads to a task: a `Mutex`-guarded queue and a waker
    //! (whose wake is a few stores and a mark: safe on any thread).
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};
    use std::task::{Poll, Waker};

    struct Shared<T> {
        queue: VecDeque<T>,
        waker: Option<Waker>,
        senders: usize,
    }

    /// The sending half of a [`thread_channel`]: `Send`, for std threads.
    pub struct ThreadSender<T> {
        shared: Arc<Mutex<Shared<T>>>,
    }

    /// The receiving half, for a task on the main thread.
    pub struct ThreadReceiver<T> {
        shared: Arc<Mutex<Shared<T>>>,
    }

    /// A channel from std threads to a task.
    pub fn thread_channel<T: Send>() -> (ThreadSender<T>, ThreadReceiver<T>) {
        let shared = Arc::new(Mutex::new(Shared { queue: VecDeque::new(), waker: None, senders: 1 }));
        (ThreadSender { shared: shared.clone() }, ThreadReceiver { shared })
    }

    impl<T> ThreadSender<T> {
        pub fn send(&self, value: T) {
            let w = {
                let mut s = self.shared.lock().unwrap_or_else(|e| e.into_inner());
                s.queue.push_back(value);
                s.waker.take()
            };
            if let Some(w) = w {
                w.wake();
            }
        }
    }

    impl<T> Clone for ThreadSender<T> {
        fn clone(&self) -> Self {
            self.shared.lock().unwrap_or_else(|e| e.into_inner()).senders += 1;
            ThreadSender { shared: self.shared.clone() }
        }
    }

    impl<T> Drop for ThreadSender<T> {
        fn drop(&mut self) {
            let w = {
                let mut s = self.shared.lock().unwrap_or_else(|e| e.into_inner());
                s.senders -= 1;
                if s.senders == 0 {
                    s.waker.take()
                } else {
                    None
                }
            };
            if let Some(w) = w {
                w.wake();
            }
        }
    }

    impl<T> ThreadReceiver<T> {
        pub async fn recv(&mut self) -> Option<T> {
            std::future::poll_fn(|cx| {
                let mut s = self.shared.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(v) = s.queue.pop_front() {
                    return Poll::Ready(Some(v));
                }
                if s.senders == 0 {
                    return Poll::Ready(None);
                }
                s.waker = Some(cx.waker().clone());
                Poll::Pending
            })
            .await
        }
    }
}
