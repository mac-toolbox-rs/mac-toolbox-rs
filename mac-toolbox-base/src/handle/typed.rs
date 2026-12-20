//! Type-safe handle wrapper for single values.

use core::marker::PhantomData;
use core::mem;
use core::ptr;

use super::raw::{HandleError, HandleState, RawHandle};

/// A type-safe wrapper around a Mac OS Handle containing a single value of type T.
///
/// This type owns the handle and will properly drop the contained value and
/// dispose of the handle when dropped.
///
/// # Locking
///
/// The contents are reached through a guard: `lock()` / `lock_mut()` lock
/// the block where it is (a short access), `lock_high()` /
/// `lock_high_mut()` move it high first (a long lock). Each takes the handle
/// by `&mut` and puts its state back when dropped; see `Locked`.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::handle::Handle;
///
/// let mut h = Handle::new(42u32);
///
/// // Lock and access
/// {
///     let guard = h.lock();
///     assert_eq!(*guard, 42);
/// } // its state is put back here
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
        let () = super::FitsBlock::<T>::CHECK;
        let size = mem::size_of::<T>();
        let raw = RawHandle::try_new(size)?;

        // Nothing between reading the master pointer and the write can move
        // the block (only a Memory Manager call does): no lock is needed.
        unsafe {
            ptr::write(raw.master_ptr() as *mut T, value);
        }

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
        let () = super::FitsBlock::<T>::CHECK;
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
    /// - The handle's size matches `size_of::<T>()`, and it is not purgeable when `T` needs drop
    #[inline]
    pub unsafe fn from_raw(raw: RawHandle) -> Self {
        let () = super::FitsBlock::<T>::CHECK;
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

    /// The value's address now, unlocked, or `None` when the handle is
    /// purged. Valid only until the next call that can move memory.
    #[inline]
    fn data(&self) -> Option<*mut T> {
        if core::mem::size_of::<T>() == 0 {
            return Some(ptr::NonNull::dangling().as_ptr());
        }
        let start = unsafe { self.raw.master_ptr() };
        if start.is_null() { None } else { Some(start as *mut T) }
    }

    /// Move the handle high in the heap without locking.
    #[inline]
    pub fn move_high(&mut self) {
        self.raw.move_high();
    }

    /// Mark the handle as purgeable: the Memory Manager may then free it under
    /// pressure, after which [`lock`](Self::lock), [`with`](Self::with) and the
    /// other accessors panic and the `try_` forms give an error or `None`. Only
    /// for a `T` that needs no drop: a purged value's destructor never runs, so
    /// what it owns (a `Vec`'s buffer, another handle) would leak. Any other `T`
    /// is refused when the program is built (not by `cargo check`; see `NoDrop`).
    #[inline]
    pub fn make_purgeable(&mut self) {
        let () = super::NoDrop::<T>::CHECK;
        self.raw.make_purgeable();
    }

    /// Mark the handle as non-purgeable.
    #[inline]
    pub fn make_non_purgeable(&mut self) {
        self.raw.make_non_purgeable();
    }

    /// Take the value out of the handle, consuming it.
    ///
    /// Reads the value and disposes the handle.
    ///
    /// # Panics
    ///
    /// Panics if the handle has been purged.
    #[inline]
    #[track_caller]
    pub fn into_inner(self) -> T {
        let Some(ptr) = self.data() else { panic!("Handle: the handle was purged") };
        // Nothing moves the block between the read and the dispose.
        let value = unsafe { ptr::read(ptr as *const T) };
        // Don't run our Drop - we've already read the value
        let raw_ptr = self.raw.as_raw();
        mem::forget(self);
        unsafe {
            mac_toolbox_sys::DisposeHandle(raw_ptr);
        }
        value
    }

    /// Apply a function to the contents, the block locked where it is while
    /// `f` runs (its state is put back after). Takes `&self`: calls nest.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let h = Handle::new(42u32);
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
        match self.try_with(f) {
            Some(r) => r,
            None => panic!("Handle: the handle was purged"),
        }
    }

    /// [`with`](Self::with), or `None` (without calling `f`) if the handle
    /// has been purged.
    #[inline]
    pub fn try_with<F, R>(&self, f: F) -> Option<R>
    where
        F: FnOnce(&T) -> R,
    {
        if self.is_purged() && core::mem::size_of::<T>() != 0 {
            return None;
        }
        // Safety: a loaded `Handle<T>` holds an initialized `T`; `f` can
        // reach only `&self` methods, none of which changes the handle.
        Some(unsafe { super::with_slice::<T, R>(self.raw.as_raw(), 1, |v| f(&v[0])) })
    }

    /// Apply a mutating function to the locked contents.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut h = Handle::new(42u32);
    /// h.with_mut(|val| *val *= 2);
    /// ```
    ///
    /// Panics if the handle has been purged;
    /// [`try_with_mut`](Self::try_with_mut) returns `None` instead.
    #[inline]
    #[track_caller]
    pub fn with_mut<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut T) -> R,
    {
        let mut guard = self.lock_mut();
        f(&mut *guard)
    }

    /// [`with_mut`](Self::with_mut), or `None` (without calling `f`) if the
    /// handle has been purged.
    #[inline]
    pub fn try_with_mut<F, R>(&mut self, f: F) -> Option<R>
    where
        F: FnOnce(&mut T) -> R,
    {
        let mut guard = self.try_lock_mut().ok()?;
        Some(f(&mut *guard))
    }

    /// Replace the contents, returning the old value.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut h = Handle::new(42u32);
    /// let old = h.replace(100);
    /// assert_eq!(old, 42);
    /// ```
    ///
    /// Panics if the handle has been purged.
    #[inline]
    #[track_caller]
    pub fn replace(&mut self, value: T) -> T {
        let Some(ptr) = self.data() else { panic!("Handle: the handle was purged") };
        // Nothing between reading the master pointer and the swap moves the block.
        unsafe { mem::replace(&mut *ptr, value) }
    }

    /// Take the value, leaving `Default::default()` in its place.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut h = Handle::new(42u32);
    /// let val = h.take();
    /// // h now contains 0
    /// ```
    #[inline]
    #[track_caller]
    pub fn take(&mut self) -> T
    where
        T: Default,
    {
        self.replace(T::default())
    }

    /// Swap the contents of two handles.
    ///
    /// Panics if either handle has been purged.
    #[inline]
    #[track_caller]
    pub fn swap(&mut self, other: &mut Handle<T>) {
        match (self.data(), other.data()) {
            // Nothing between reading the master pointers and the swap moves
            // either block; two `&mut` are two handles.
            (Some(a), Some(b)) => unsafe { ptr::swap(a, b) },
            _ => panic!("Handle: the handle was purged"),
        }
    }
}

impl<T> Drop for Handle<T> {
    #[inline]
    fn drop(&mut self) {
        // Only drop contents if not purged. The block is locked for the
        // contents' drop, which may allocate; it is disposed of next.
        if !self.raw.is_purged() {
            unsafe {
                let ptr = self.raw.lock_raw();
                ptr::drop_in_place(ptr as *mut T);
            }
        }
        // RawHandle::drop will be called automatically
    }
}

// Not Send and not Sync: the Memory Manager is the main thread's (crate::main_thread).
impl<T> !Send for Handle<T> {}
