//! `spawn_blocking` (std): a closure on a std thread (an MP task where the
//! C library makes threads MP tasks, a cooperative thread elsewhere), its
//! result back in a task. Where std cannot start a thread (`WouldBlock`:
//! the Macintosh Plus), the closure runs on the main thread at the task's
//! first poll.

use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use crate::local::{spawn_local, JoinHandle};

struct Slot<R> {
    result: Option<R>,
    waker: Option<Waker>,
}

/// Runs `f` off the main thread; the handle gives its result. `f` must not
/// use the Toolbox (it is `Send`; Toolbox types are not).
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
    let started = std::thread::Builder::new().spawn(move || {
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
    });
    let inline = started.is_err();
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
