//! Type-safe handle wrapper for single values.

use core::marker::PhantomData;
use core::mem;
use core::ops::{Deref, DerefMut};
use core::ptr;

use super::raw::{HandleError, HandleState, RawHandle};

/// A type-safe wrapper around a Mac OS Handle containing a single value of type T.
///
/// This type owns the handle and will properly drop the contained value and
/// dispose of the handle when dropped.
///
/// # Locking
///
/// The handle must be locked before its contents can be accessed. Use `lock()`
/// or `lock_high()` to get a guard that provides access to the data.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::handle::Handle;
///
/// let h = Handle::new(42u32);
///
/// // Lock and access
/// {
///     let guard = h.lock();
///     assert_eq!(*guard, 42);
/// } // Automatically unlocked
///
/// // Convenience methods
/// let doubled = h.with(|val| *val * 2);
/// h.with_mut(|val| *val = 100);
/// ```
pub struct Handle<T> {
    raw: RawHandle,
    _marker: PhantomData<T>,
}

impl<T> Handle<T> {
    /// Allocate a new handle and initialize it with the given value.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new`](Self::try_new) for a fallible version.
    #[inline]
    pub fn new(value: T) -> Self {
        Self::try_new(value).expect("Handle::new: allocation failed")
    }

    /// Try to allocate a new handle and initialize it with the given value.
    ///
    /// Returns `Err` if memory allocation fails.
    #[inline]
    pub fn try_new(value: T) -> Result<Self, HandleError> {
        let size = mem::size_of::<T>();
        let raw = RawHandle::try_new(size)?;

        // Lock, write the value, unlock
        let ptr = raw.lock();
        unsafe {
            ptr::write(ptr as *mut T, value);
        }
        raw.unlock();

        Ok(Handle {
            raw,
            _marker: PhantomData,
        })
    }

    /// Allocate a new handle with zero-initialized memory.
    ///
    /// Only available for `Copy` types to ensure the zero pattern is valid.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new_zeroed`](Self::try_new_zeroed) for a fallible version.
    #[inline]
    pub fn new_zeroed() -> Self
    where
        T: Copy,
    {
        Self::try_new_zeroed().expect("Handle::new_zeroed: allocation failed")
    }

    /// Try to allocate a new handle with zero-initialized memory.
    ///
    /// Only available for `Copy` types to ensure the zero pattern is valid.
    #[inline]
    pub fn try_new_zeroed() -> Result<Self, HandleError>
    where
        T: Copy,
    {
        let size = mem::size_of::<T>();
        let raw = RawHandle::try_new_clear(size)?;

        Ok(Handle {
            raw,
            _marker: PhantomData,
        })
    }

    /// Create a Handle from a RawHandle.
    ///
    /// # Safety
    ///
    /// The caller must ensure:
    /// - The handle contains valid, initialized data of type T
    /// - The handle's size matches `size_of::<T>()`
    #[inline]
    pub unsafe fn from_raw(raw: RawHandle) -> Self {
        Handle {
            raw,
            _marker: PhantomData,
        }
    }

    /// Get a reference to the underlying RawHandle.
    #[inline]
    pub fn as_raw(&self) -> &RawHandle {
        &self.raw
    }

    /// Consume and return the underlying RawHandle.
    ///
    /// The contained value is NOT dropped. The caller becomes responsible
    /// for either dropping T properly or disposing the handle.
    #[inline]
    pub fn into_raw(self) -> RawHandle {
        let raw_ptr = self.raw.as_raw();
        mem::forget(self);
        // SAFETY: we just verified it's valid
        unsafe { RawHandle::from_raw(raw_ptr).unwrap() }
    }

    /// Get the size of the handle's data in bytes.
    #[inline]
    pub fn size(&self) -> usize {
        self.raw.size()
    }

    /// Get the handle's current state.
    #[inline]
    pub fn state(&self) -> HandleState {
        self.raw.state()
    }

    /// Check if the handle has been purged.
    #[inline]
    pub fn is_purged(&self) -> bool {
        self.raw.is_purged()
    }

    /// Locks the handle (moved high first when `high`) and returns its data,
    /// or `None`, with the handle left as it was, when it has been purged.
    #[inline]
    fn locked_ptr(&self, high: bool) -> Option<*mut T> {
        if self.raw.is_purged() {
            return None;
        }
        let ptr = if high { self.raw.lock_high() } else { self.raw.lock() };
        if ptr.is_null() {
            self.raw.unlock();
            return None;
        }
        Some(ptr as *mut T)
    }

    /// [`locked_ptr`](Self::locked_ptr), panicking on a purged handle: a
    /// purged handle has no contents, and its master pointer is nil.
    #[inline]
    #[track_caller]
    fn locked_ptr_or_panic(&self, high: bool) -> *mut T {
        match self.locked_ptr(high) {
            Some(ptr) => ptr,
            None => panic!("Handle: the handle was purged"),
        }
    }

    /// Lock the handle and return an immutable reference to its contents.
    ///
    /// The handle is automatically unlocked when the guard is dropped.
    ///
    /// # Panics
    ///
    /// Panics if the handle has been purged (see
    /// [`make_purgeable`](Self::make_purgeable)); [`try_lock`](Self::try_lock)
    /// returns `None` instead.
    #[inline]
    #[track_caller]
    pub fn lock(&self) -> HandleRef<'_, T> {
        HandleRef {
            handle: self,
            ptr: self.locked_ptr_or_panic(false),
        }
    }

    /// [`lock`](Self::lock), or `None` if the handle has been purged.
    #[inline]
    pub fn try_lock(&self) -> Option<HandleRef<'_, T>> {
        Some(HandleRef {
            handle: self,
            ptr: self.locked_ptr(false)?,
        })
    }

    /// Lock the handle and return a mutable reference to its contents.
    ///
    /// The handle is automatically unlocked when the guard is dropped.
    ///
    /// # Panics
    ///
    /// Panics if the handle has been purged;
    /// [`try_lock_mut`](Self::try_lock_mut) returns `None` instead.
    #[inline]
    #[track_caller]
    pub fn lock_mut(&self) -> HandleRefMut<'_, T> {
        HandleRefMut {
            handle: self,
            ptr: self.locked_ptr_or_panic(false),
        }
    }

    /// [`lock_mut`](Self::lock_mut), or `None` if the handle has been purged.
    #[inline]
    pub fn try_lock_mut(&self) -> Option<HandleRefMut<'_, T>> {
        Some(HandleRefMut {
            handle: self,
            ptr: self.locked_ptr(false)?,
        })
    }

    /// Move the handle high in the heap, then lock it for immutable access.
    ///
    /// This is useful for reducing heap fragmentation. The handle is
    /// moved to the top of the heap before being locked.
    ///
    /// Panics if the handle has been purged, like [`lock`](Self::lock).
    #[inline]
    #[track_caller]
    pub fn lock_high(&self) -> HandleRef<'_, T> {
        HandleRef {
            handle: self,
            ptr: self.locked_ptr_or_panic(true),
        }
    }

    /// Move the handle high in the heap, then lock it for mutable access.
    ///
    /// This is useful for reducing heap fragmentation. The handle is
    /// moved to the top of the heap before being locked.
    ///
    /// Panics if the handle has been purged, like [`lock`](Self::lock).
    #[inline]
    #[track_caller]
    pub fn lock_high_mut(&self) -> HandleRefMut<'_, T> {
        HandleRefMut {
            handle: self,
            ptr: self.locked_ptr_or_panic(true),
        }
    }

    /// Move the handle high in the heap without locking.
    #[inline]
    pub fn move_high(&self) {
        self.raw.move_high();
    }

    /// Mark the handle as purgeable.
    ///
    /// Purgeable handles may be freed by the Memory Manager under pressure.
    /// After that the contents are gone: [`lock`](Self::lock),
    /// [`with`](Self::with) and the other accessors panic, and
    /// [`try_lock`](Self::try_lock), [`try_with`](Self::try_with) and
    /// [`try_with_mut`](Self::try_with_mut) return `None`.
    #[inline]
    pub fn make_purgeable(&self) {
        self.raw.make_purgeable();
    }

    /// Mark the handle as non-purgeable.
    #[inline]
    pub fn make_non_purgeable(&self) {
        self.raw.make_non_purgeable();
    }

    /// Take the value out of the handle, consuming it.
    ///
    /// Locks the handle, reads the value, and disposes the handle.
    ///
    /// # Panics
    ///
    /// Panics if the handle has been purged.
    #[inline]
    #[track_caller]
    pub fn into_inner(self) -> T {
        let ptr = self.locked_ptr_or_panic(false);
        let value = unsafe { ptr::read(ptr as *const T) };
        // Don't run our Drop - we've already read the value
        let raw_ptr = self.raw.as_raw();
        mem::forget(self);
        unsafe {
            mac_toolbox_sys::DisposeHandle(raw_ptr);
        }
        value
    }

    /// Apply a function to the locked contents.
    ///
    /// This is a convenience method that handles locking/unlocking.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let h = Handle::new(42u32)?;
    /// let doubled = h.with(|val| *val * 2);
    /// ```
    ///
    /// Panics if the handle has been purged; [`try_with`](Self::try_with)
    /// returns `None` instead.
    #[inline]
    #[track_caller]
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&T) -> R,
    {
        let guard = self.lock();
        f(&*guard)
    }

    /// [`with`](Self::with), or `None` (without calling `f`) if the handle
    /// has been purged.
    #[inline]
    pub fn try_with<F, R>(&self, f: F) -> Option<R>
    where
        F: FnOnce(&T) -> R,
    {
        let guard = self.try_lock()?;
        Some(f(&*guard))
    }

    /// Apply a mutating function to the locked contents.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let h = Handle::new(42u32)?;
    /// h.with_mut(|val| *val *= 2);
    /// ```
    ///
    /// Panics if the handle has been purged;
    /// [`try_with_mut`](Self::try_with_mut) returns `None` instead.
    #[inline]
    #[track_caller]
    pub fn with_mut<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&mut T) -> R,
    {
        let mut guard = self.lock_mut();
        f(&mut *guard)
    }

    /// [`with_mut`](Self::with_mut), or `None` (without calling `f`) if the
    /// handle has been purged.
    #[inline]
    pub fn try_with_mut<F, R>(&self, f: F) -> Option<R>
    where
        F: FnOnce(&mut T) -> R,
    {
        let mut guard = self.try_lock_mut()?;
        Some(f(&mut *guard))
    }

    /// Replace the contents, returning the old value.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let h = Handle::new(42u32)?;
    /// let old = h.replace(100);
    /// assert_eq!(old, 42);
    /// ```
    #[inline]
    #[track_caller]
    pub fn replace(&self, value: T) -> T {
        let mut guard = self.lock_mut();
        mem::replace(&mut *guard, value)
    }

    /// Take the value, leaving `Default::default()` in its place.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let h = Handle::new(42u32)?;
    /// let val = h.take();
    /// // h now contains 0
    /// ```
    #[inline]
    pub fn take(&self) -> T
    where
        T: Default,
    {
        self.replace(T::default())
    }

    /// Swap the contents of two handles.
    ///
    /// Both handles are locked during the swap.
    ///
    /// Panics if either handle has been purged.
    #[inline]
    #[track_caller]
    pub fn swap(&self, other: &Handle<T>) {
        let guard1 = self.lock_mut();
        let ptr2 = other.locked_ptr_or_panic(false);
        unsafe {
            ptr::swap(guard1.ptr, ptr2);
        }
        other.raw.unlock();
        // guard1 drops here, unlocking self
    }
}

impl<T> Drop for Handle<T> {
    #[inline]
    fn drop(&mut self) {
        // Only drop contents if not purged
        if !self.raw.is_purged() {
            let ptr = self.raw.lock();
            unsafe {
                ptr::drop_in_place(ptr as *mut T);
            }
            // Unlock not strictly necessary since we're about to dispose,
            // but keep it clean
            self.raw.unlock();
        }
        // RawHandle::drop will be called automatically
    }
}

// Not Send and not Sync: the Memory Manager is the main thread's (crate::main_thread).
impl<T> !Send for Handle<T> {}

/// An immutable reference to locked handle data.
///
/// This is similar to `Ref` from `RefCell`. When this guard is dropped,
/// the handle is automatically unlocked.
///
/// Use `lock()` to obtain a `HandleRef`, or `lock_mut()` for mutable access.
pub struct HandleRef<'a, T> {
    handle: &'a Handle<T>,
    ptr: *const T,
}

impl<'a, T> HandleRef<'a, T> {
    /// Get a raw pointer to the data.
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self.ptr
    }
}

impl<T> Deref for HandleRef<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        unsafe { &*self.ptr }
    }
}

impl<T> Drop for HandleRef<'_, T> {
    #[inline]
    fn drop(&mut self) {
        self.handle.raw.unlock();
    }
}

/// A mutable reference to locked handle data.
///
/// This is similar to `RefMut` from `RefCell`. When this guard is dropped,
/// the handle is automatically unlocked.
///
/// Use `lock_mut()` to obtain a `HandleRefMut`.
pub struct HandleRefMut<'a, T> {
    handle: &'a Handle<T>,
    ptr: *mut T,
}

impl<'a, T> HandleRefMut<'a, T> {
    /// Get a raw pointer to the data.
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self.ptr
    }

    /// Get a raw mutable pointer to the data.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut T {
        self.ptr
    }
}

impl<T> Deref for HandleRefMut<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        unsafe { &*self.ptr }
    }
}

impl<T> DerefMut for HandleRefMut<'_, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.ptr }
    }
}

impl<T> Drop for HandleRefMut<'_, T> {
    #[inline]
    fn drop(&mut self) {
        self.handle.raw.unlock();
    }
}
