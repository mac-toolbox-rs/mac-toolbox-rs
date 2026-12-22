//! [`Task`]: a task that ends when its handle is dropped, for state that
//! owns its work (a window's, an application's).

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};

use crate::local::{spawn_local, Cancelled, JoinHandle};

/// A task some state holds: its result once it has finished. Dropping it
/// ends the task ([`Task::detach`] lets it run on). mac-toolbox-gui's
/// `ui.spawn` and mac-toolbox-app's `ctx.spawn` give one.
/// ([`spawn_local`]'s [`JoinHandle`] is the other choice: it detaches on
/// drop, as tokio's does.)
pub struct Task<T> {
    handle: Option<JoinHandle<T>>,
}

impl<T> Default for Task<T> {
    fn default() -> Self {
        Task { handle: None }
    }
}

impl<T> Task<T> {
    /// No task: what a field holds before anything is started.
    pub const fn none() -> Self {
        Task { handle: None }
    }

    /// Starts `future` ([`spawn_local`]).
    pub fn spawn<F: Future<Output = T> + 'static>(future: F) -> Self {
        Task { handle: Some(spawn_local(future)) }
    }

    /// Started, and neither finished nor cancelled.
    pub fn running(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| !h.is_finished())
    }

    /// Finished (with a result not yet taken).
    pub fn finished(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| h.is_finished())
    }

    /// The result, once, after the task has finished. `None` while it runs,
    /// after `cancel`, and once the result has been taken.
    pub fn take_result(&mut self) -> Option<T> {
        let r = self.handle.as_mut()?.try_take()?;
        self.handle = None;
        r.ok()
    }

    /// Ends the task now: its future is dropped (timers come off the queue,
    /// calls in flight are left to finish into memory the runtime owns).
    pub fn cancel(&mut self) {
        if let Some(h) = self.handle.take() {
            h.abort()
        }
    }

    /// Lets the task run on by itself, to its end or the program's.
    pub fn detach(mut self) {
        self.handle = None;
    }
}

impl<T> Drop for Task<T> {
    fn drop(&mut self) {
        self.cancel()
    }
}

/// Awaiting a task (in another one) gives its result; `Err(Cancelled)` when
/// there is none, or it was taken.
impl<T> Future for Task<T> {
    type Output = Result<T, Cancelled>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let Some(h) = self.handle.as_mut() else { return Poll::Ready(Err(Cancelled)) };
        let r = core::task::ready!(Pin::new(h).poll(cx));
        self.handle = None;
        Poll::Ready(r)
    }
}
