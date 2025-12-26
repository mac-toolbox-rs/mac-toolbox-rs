//! Reference-counted handle.
//!
//! `Hrc<T>` provides shared ownership of a value stored in a relocatable handle,
//! similar to `Rc<T>` but using Mac OS Memory Manager handles.

use core::cell::Cell;
use core::marker::PhantomData;
use core::mem;
use core::ops::Deref;
use core::ptr;

use super::raw::{HandleError, RawHandle};
use mac_toolbox_sys as sys;

/// Internal structure stored in the handle.
///
/// The reference count and value are stored together in a single handle,
/// allowing multiple `Hrc` instances to share ownership by copying just
/// the raw handle pointer.
#[repr(C)]
struct HrcInner<T> {
    /// Reference count.
    count: Cell<usize>,
    /// The actual value.
    value: T,
}

/// A reference-counted handle.
///
/// `Hrc<T>` provides shared ownership of a value stored in a relocatable handle.
/// Like `Rc<T>`, it only provides immutable access to the inner value. For
/// mutable access, use interior mutability with `Hrc<Cell<T>>` or `Hrc<RefCell<T>>`.
///
/// # Implementation
///
/// The reference count and value are stored together in a single handle.
/// Multiple `Hrc` instances share ownership by copying the raw handle pointer.
/// When cloned, the reference count is incremented. When dropped, the count
/// is decremented, and the handle is disposed when the count reaches zero.
///
/// # Locking
///
/// The underlying handle must be locked to access the value. All clones share
/// the same handle, so locking one `Hrc` locks the handle for all of them.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::handle::Hrc;
/// use core::cell::RefCell;
///
/// // Create a reference-counted handle
/// let rc = Hrc::new(42);
/// let rc2 = rc.clone();
///
/// // Access the value
/// assert_eq!(*rc.lock(), 42);
/// assert_eq!(rc.strong_count(), 2);
///
/// // For mutable access, use interior mutability
/// let rc = Hrc::new(RefCell::new(0));
/// let rc2 = rc.clone();
///
/// rc.with(|cell| {
///     *cell.borrow_mut() = 100;
/// });
///
/// assert_eq!(*rc2.lock().borrow(), 100);
/// ```
pub struct Hrc<T> {
    /// The raw handle storing HrcInner<T>.
    ///
    /// This is stored as a raw `sys::Handle` rather than `RawHandle` because
    /// `RawHandle` owns and disposes the handle on drop, but we need multiple
    /// `Hrc` instances to share the same handle. The handle is only disposed
    /// when the reference count reaches zero.
    handle: sys::Handle,
    _marker: PhantomData<T>,
}

impl<T> Hrc<T> {
    /// Create a new reference-counted handle containing the given value.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new`](Self::try_new) for a fallible version.
    pub fn new(value: T) -> Self {
        Self::try_new(value).expect("Hrc::new: allocation failed")
    }

    /// Try to create a new reference-counted handle containing the given value.
    ///
    /// Returns `Err` if memory allocation fails.
    pub fn try_new(value: T) -> Result<Self, HandleError> {
        let size = mem::size_of::<HrcInner<T>>();

        // Use RawHandle for allocation (proper error handling)
        let raw = RawHandle::try_new(size)?;

        // Lock and initialize
        let ptr = raw.lock() as *mut HrcInner<T>;
        unsafe {
            ptr::write(
                ptr,
                HrcInner {
                    count: Cell::new(1),
                    value,
                },
            );
        }
        raw.unlock();

        // Extract the raw handle - this prevents RawHandle from disposing it
        let handle = raw.into_raw();

        Ok(Hrc {
            handle,
            _marker: PhantomData,
        })
    }

    /// Lock the handle and return a pointer to the inner data.
    #[inline]
    fn lock_inner(&self) -> *mut HrcInner<T> {
        unsafe {
            sys::HLock(self.handle);
            *self.handle as *mut HrcInner<T>
        }
    }

    /// Unlock the handle.
    #[inline]
    fn unlock_inner(&self) {
        unsafe {
            sys::HUnlock(self.handle);
        }
    }

    /// Dispose the underlying handle.
    ///
    /// # Safety
    /// Must only be called when the reference count is zero and the value
    /// has already been dropped.
    #[inline]
    unsafe fn dispose_handle(&self) {
        // Reconstruct a RawHandle and let it drop to dispose properly
        if let Some(raw) = RawHandle::from_raw(self.handle) {
            drop(raw);
        }
    }

    /// Lock the handle and return an immutable reference guard.
    #[inline]
    pub fn lock(&self) -> HrcRef<'_, T> {
        let ptr = self.lock_inner();
        HrcRef {
            rc: self,
            ptr: unsafe { &(*ptr).value },
        }
    }

    /// Move the handle high in the heap, then lock for access.
    #[inline]
    pub fn lock_high(&self) -> HrcRef<'_, T> {
        unsafe {
            sys::MoveHHi(self.handle);
            sys::HLock(self.handle);
            let ptr = *self.handle as *const HrcInner<T>;
            HrcRef {
                rc: self,
                ptr: &(*ptr).value,
            }
        }
    }

    /// Apply a function to the value while locked.
    #[inline]
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&T) -> R,
    {
        let guard = self.lock();
        f(&*guard)
    }

    /// Get the current strong reference count.
    ///
    /// This requires locking the handle to read the count.
    #[inline]
    pub fn strong_count(&self) -> usize {
        let ptr = self.lock_inner();
        let count = unsafe { (*ptr).count.get() };
        self.unlock_inner();
        count
    }

    /// Try to unwrap the value if this is the only reference.
    ///
    /// Returns `Ok(value)` if the reference count is 1, otherwise returns
    /// `Err(self)` so you can continue using the `Hrc`.
    pub fn try_unwrap(self) -> Result<T, Self> {
        let ptr = self.lock_inner();
        let count = unsafe { (*ptr).count.get() };

        if count == 1 {
            // We're the only reference, take ownership
            let value = unsafe { ptr::read(&(*ptr).value) };
            self.unlock_inner();

            // Dispose the handle
            unsafe {
                self.dispose_handle();
            }

            // Prevent our Drop from running
            mem::forget(self);

            Ok(value)
        } else {
            self.unlock_inner();
            Err(self)
        }
    }

    /// Move the handle high in the heap without locking.
    #[inline]
    pub fn move_high(&self) {
        unsafe {
            sys::MoveHHi(self.handle);
        }
    }
}

impl<T> Clone for Hrc<T> {
    /// Clone the `Hrc`, incrementing the reference count.
    ///
    /// This locks the handle to increment the count.
    fn clone(&self) -> Self {
        let ptr = self.lock_inner();
        unsafe {
            let count = (*ptr).count.get();
            (*ptr).count.set(count + 1);
        }
        self.unlock_inner();

        Hrc {
            handle: self.handle,
            _marker: PhantomData,
        }
    }
}

impl<T> Drop for Hrc<T> {
    fn drop(&mut self) {
        let ptr = self.lock_inner();
        let count = unsafe { (*ptr).count.get() };

        if count == 1 {
            // Last reference - drop the value and dispose the handle
            unsafe {
                ptr::drop_in_place(&mut (*ptr).value);
            }
            self.unlock_inner();

            // Dispose the handle
            unsafe {
                self.dispose_handle();
            }
        } else {
            // Decrement the count
            unsafe {
                (*ptr).count.set(count - 1);
            }
            self.unlock_inner();
        }
    }
}

// Safety: Hrc can be sent between threads if T can be sent.
// (Though Classic Mac OS is single-threaded, this is correct for Rust's model)
unsafe impl<T: Send> Send for Hrc<T> {}

// Note: Hrc is NOT Sync because the reference count uses Cell (not atomic)
// and the Memory Manager is not thread-safe anyway.

// ============================================================================
// HrcRef - Immutable locked access
// ============================================================================

/// An immutable reference guard for `Hrc`.
///
/// This locks the handle and provides access to the value. When dropped,
/// the handle is automatically unlocked.
pub struct HrcRef<'a, T> {
    rc: &'a Hrc<T>,
    ptr: *const T,
}

impl<T> Deref for HrcRef<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        unsafe { &*self.ptr }
    }
}

impl<T> Drop for HrcRef<'_, T> {
    #[inline]
    fn drop(&mut self) {
        self.rc.unlock_inner();
    }
}
