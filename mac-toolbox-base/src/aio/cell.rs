//! Main-thread state in statics.

use core::cell::{Cell, UnsafeCell};

/// A static that only the main thread touches, never interrupt-level code.
/// `with` lends it for the length of a closure that must not call back into
/// `with` of the same cell (it panics if it does) and must not call code it
/// does not know (a foreign `Waker`): take what is needed out, then call.
pub struct MainCell<T> {
    value: UnsafeCell<T>,
    busy: Cell<bool>,
}

// SAFETY: every access goes through `with`, which runs on the main thread
// only (asserted with std, where other threads exist; without std there is
// one thread, and interrupt-level code never touches a MainCell), and which
// refuses re-entry, so no two `&mut T` exist at once.
unsafe impl<T> Sync for MainCell<T> {}

impl<T> MainCell<T> {
    pub const fn new(value: T) -> Self {
        MainCell { value: UnsafeCell::new(value), busy: Cell::new(false) }
    }

    #[inline]
    #[track_caller]
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        #[cfg(feature = "std")]
        crate::main_thread::assert_main("aio (main-thread state)");
        if self.busy.replace(true) {
            busy_panic();
        }
        struct Release<'a>(&'a Cell<bool>);
        impl Drop for Release<'_> {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }
        let _release = Release(&self.busy);
        // SAFETY: main thread only, and not re-entered (checked above): this
        // is the only reference for the closure's length.
        f(unsafe { &mut *self.value.get() })
    }
}

#[cold]
#[inline(never)]
#[track_caller]
fn busy_panic() -> ! {
    panic!("aio: main-thread state used re-entrantly")
}
