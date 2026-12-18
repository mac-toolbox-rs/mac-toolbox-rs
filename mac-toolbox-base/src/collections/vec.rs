//! Handle-based growable vector.

use core::cell::Cell;
use core::marker::PhantomData;
use core::mem;
use core::ops::{Deref, DerefMut};
use core::ptr;

use crate::handle::{HandleError, RawHandle};

/// A growable array stored in a relocatable handle.
///
/// Similar to `Vec<T>` but uses handle-based storage for better memory
/// management on Classic Mac OS.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::collections::HVec;
///
/// // Create a vector and push elements (each push locks/unlocks)
/// let mut v = HVec::new();
/// v.push(1);
/// v.push(2);
/// v.push(3);
///
/// // Read elements with immutable lock
/// {
///     let guard = v.lock();
///     let sum: i32 = guard.iter().sum();
///     assert_eq!(sum, 6);
/// }
///
/// // For batch operations, use extend() - handles resizing automatically
/// v.extend(0..100);
/// v.extend_from_slice(&[200, 201, 202]);
///
/// // For batched operations, lock_mut() keeps the handle locked
/// // and auto-grows on push (temporarily unlocks during resize)
/// {
///     let mut guard = v.lock_mut();
///     for i in 0..50 {
///         guard.push(i);  // Auto-grows if needed, panics on OOM
///     }
///     // Or use try_push for fallible operations:
///     guard.try_push(999)?;
/// }
/// ```
pub struct HVec<T> {
    raw: RawHandle,
    /// Length stored in a Cell to allow mutation through shared references
    /// (needed for guards to modify length while holding &HVec)
    len: Cell<usize>,
    _marker: PhantomData<T>,
}

impl<T> HVec<T> {
    /// Default initial capacity.
    const DEFAULT_CAPACITY: usize = 4;

    /// Create a new empty HVec with the given initial capacity.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_with_capacity`](Self::try_with_capacity) for a fallible version.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self::try_with_capacity(capacity).expect("HVec::with_capacity: allocation failed")
    }

    /// Try to create a new empty HVec with the given initial capacity.
    #[inline]
    pub fn try_with_capacity(capacity: usize) -> Result<Self, HandleError> {
        let size = capacity
            .checked_mul(mem::size_of::<T>())
            .unwrap_or(usize::MAX);
        let raw = RawHandle::try_new_clear(size)?;

        Ok(HVec {
            raw,
            len: Cell::new(0),
            _marker: PhantomData,
        })
    }

    /// Create a builder for constructing an `HVec` with pre-allocated capacity.
    ///
    /// The handle is locked during construction, ensuring stable memory for
    /// initialization. Use `push()` to add elements, then call `finish()` to
    /// get the completed `HVec`.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_builder`](Self::try_builder) for a fallible version.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut builder = HVec::<u32>::builder(3);
    /// builder.push(1);
    /// builder.push(2);
    /// builder.push(3);
    /// let v = builder.finish();
    /// ```
    #[inline]
    pub fn builder(capacity: usize) -> HVecBuilder<T> {
        Self::try_builder(capacity).expect("HVec::builder: allocation failed")
    }

    /// Try to create a builder for constructing an `HVec` with pre-allocated capacity.
    #[inline]
    pub fn try_builder(capacity: usize) -> Result<HVecBuilder<T>, HandleError> {
        let size = capacity
            .checked_mul(mem::size_of::<T>())
            .unwrap_or(usize::MAX);
        let (raw, ptr) = RawHandle::try_new_clear_locked(size)?;

        Ok(HVecBuilder {
            vec: HVec {
                raw,
                len: Cell::new(0),
                _marker: PhantomData,
            },
            ptr: ptr as *mut T,
            len: 0,
            capacity,
        })
    }

    /// Create a new empty HVec with default capacity.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new`](Self::try_new) for a fallible version.
    #[inline]
    pub fn new() -> Self {
        Self::try_new().expect("HVec::new: allocation failed")
    }

    /// Try to create a new empty HVec with default capacity.
    #[inline]
    pub fn try_new() -> Result<Self, HandleError> {
        Self::try_with_capacity(Self::DEFAULT_CAPACITY)
    }

    /// Returns the number of elements in the vector.
    #[inline]
    pub fn len(&self) -> usize {
        self.len.get()
    }

    /// Returns true if the vector contains no elements.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    /// Returns the current capacity (number of elements that fit without reallocation).
    #[inline]
    pub fn capacity(&self) -> usize {
        let size = if mem::size_of::<T>() == 0 { return usize::MAX } else { self.raw.size() }; // a zero-sized T takes no room: any number fits (as in Vec); one line, so later panic locations keep their line numbers
        size / mem::size_of::<T>()
    }

    /// Lock the handle and return an immutable reference to its contents.
    ///
    /// The handle is automatically unlocked when the guard is dropped.
    #[inline]
    pub fn lock(&self) -> HVecRef<'_, T> {
        let ptr = self.raw.lock();
        HVecRef {
            vec: self,
            ptr: ptr as *const T,
        }
    }

    /// Lock the handle and return a mutable reference to its contents.
    ///
    /// The handle is automatically unlocked when the guard is dropped.
    #[inline]
    pub fn lock_mut(&mut self) -> HVecRefMut<'_, T> {
        let ptr = self.raw.lock();
        HVecRefMut {
            vec: self,
            ptr: ptr as *mut T,
        }
    }

    /// Move the handle high in the heap, then lock it for immutable access.
    #[inline]
    pub fn lock_high(&self) -> HVecRef<'_, T> {
        let ptr = self.raw.lock_high();
        HVecRef {
            vec: self,
            ptr: ptr as *const T,
        }
    }

    /// Move the handle high in the heap, then lock it for mutable access.
    #[inline]
    pub fn lock_high_mut(&mut self) -> HVecRefMut<'_, T> {
        let ptr = self.raw.lock_high();
        HVecRefMut {
            vec: self,
            ptr: ptr as *mut T,
        }
    }

    /// Move the handle high in the heap without locking.
    #[inline]
    pub fn move_high(&self) {
        self.raw.move_high();
    }

    /// Push an element onto the vector.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use `try_push` for a fallible version.
    ///
    /// Note: For multiple push operations, consider using `lock_mut()` to get
    /// a guard and calling `push()` on it to avoid repeated lock/unlock cycles.
    #[inline]
    pub fn push(&mut self, value: T) {
        if let Err(e) = self.try_push(value) {
            panic!("HVec::push failed: {e:?}");
        }
    }

    /// Try to push an element onto the vector.
    ///
    /// Returns `Ok(())` on success, or an error if reallocation fails.
    ///
    /// Note: For multiple push operations, consider using `lock_mut()` to get
    /// a guard and calling `try_push()` on it to avoid repeated lock/unlock cycles.
    #[inline]
    pub fn try_push(&mut self, value: T) -> Result<(), HandleError> {
        let len = self.len.get();
        if len >= self.capacity() {
            self.grow()?;
        }

        let ptr = self.raw.lock();
        unsafe {
            let base = ptr as *mut T;
            ptr::write(base.add(len), value);
        }
        self.raw.unlock();
        self.len.set(len + 1);
        Ok(())
    }

    /// Pop an element from the vector.
    ///
    /// Returns `None` if the vector is empty.
    ///
    /// Note: For multiple pop operations, consider using `lock_mut()` to get
    /// a guard and calling `pop()` on it to avoid repeated lock/unlock cycles.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        let len = self.len.get();
        if len == 0 {
            return None;
        }

        let new_len = len - 1;
        self.len.set(new_len);
        let ptr = self.raw.lock();
        let value = unsafe {
            let base = ptr as *mut T;
            ptr::read(base.add(new_len))
        };
        self.raw.unlock();
        Some(value)
    }

    /// Clear the vector, dropping all elements.
    ///
    /// Note: For clearing while already locked, use `clear()` on the guard.
    #[inline]
    pub fn clear(&mut self) {
        let len = self.len.get();
        if len == 0 {
            return;
        }

        let ptr = self.raw.lock();
        unsafe {
            let base = ptr as *mut T;
            for i in 0..len {
                ptr::drop_in_place(base.add(i));
            }
        }
        self.raw.unlock();
        self.len.set(0);
    }

    /// Get an element by index.
    ///
    /// Locks the handle temporarily to read the value.
    #[inline]
    pub fn get(&self, index: usize) -> Option<T>
    where
        T: Copy,
    {
        let len = self.len.get();
        if index >= len {
            return None;
        }

        let ptr = self.raw.lock();
        let value = unsafe {
            let base = ptr as *const T;
            ptr::read(base.add(index))
        };
        self.raw.unlock();
        Some(value)
    }

    /// Set an element by index.
    ///
    /// Locks the handle temporarily to write the value.
    /// Returns the old value, or None if index is out of bounds.
    ///
    /// Note: For multiple set operations, consider using `lock_mut()` to get
    /// a guard and accessing elements through the slice.
    #[inline]
    pub fn set(&mut self, index: usize, value: T) -> Option<T> {
        let len = self.len.get();
        if index >= len {
            return None;
        }

        let ptr = self.raw.lock();
        let old = unsafe {
            let base = ptr as *mut T;
            let elem = base.add(index);
            let old = ptr::read(elem);
            ptr::write(elem, value);
            old
        };
        self.raw.unlock();
        Some(old)
    }

    /// Reserve capacity for at least `additional` more elements.
    #[inline]
    pub fn reserve(&mut self, additional: usize) -> Result<(), HandleError> {
        let len = self.len.get();
        let required = len
            .checked_add(additional)
            .ok_or(HandleError::OutOfMemory)?;
        if required <= self.capacity() {
            return Ok(());
        }

        let new_cap = required.max(self.capacity() * 2);
        self.resize_capacity(new_cap)
    }

    /// Shrink capacity to fit the current length.
    #[inline]
    pub fn shrink_to_fit(&mut self) -> Result<(), HandleError> {
        let len = self.len.get();
        if len < self.capacity() {
            self.resize_capacity(len)?;
        }
        Ok(())
    }

    /// Grow the vector's capacity (double it).
    #[inline]
    fn grow(&mut self) -> Result<(), HandleError> {
        let new_cap = if self.capacity() == 0 {
            Self::DEFAULT_CAPACITY
        } else {
            self.capacity()
                .checked_mul(2)
                .ok_or(HandleError::OutOfMemory)?
        };
        self.resize_capacity(new_cap)
    }

    /// Resize to a specific capacity.
    #[inline]
    fn resize_capacity(&mut self, new_cap: usize) -> Result<(), HandleError> {
        let new_size = new_cap
            .checked_mul(mem::size_of::<T>())
            .ok_or(HandleError::OutOfMemory)?;
        self.raw.resize(new_size)
    }

    /// Extend the vector with elements from a slice.
    ///
    /// This is more efficient than calling `push()` repeatedly because it
    /// reserves all needed capacity upfront and only locks/unlocks once.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_extend_from_slice`](Self::try_extend_from_slice) for a fallible version.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut v = HVec::new();
    /// v.extend_from_slice(&[1, 2, 3, 4, 5]);
    /// assert_eq!(v.len(), 5);
    /// ```
    #[inline]
    pub fn extend_from_slice(&mut self, slice: &[T])
    where
        T: Copy,
    {
        self.try_extend_from_slice(slice)
            .expect("HVec::extend_from_slice: allocation failed")
    }

    /// Try to extend the vector with elements from a slice.
    #[inline]
    pub fn try_extend_from_slice(&mut self, slice: &[T]) -> Result<(), HandleError>
    where
        T: Copy,
    {
        if slice.is_empty() {
            return Ok(());
        }

        self.reserve(slice.len())?;

        let len = self.len.get();
        let ptr = self.raw.lock();
        unsafe {
            let base = ptr as *mut T;
            ptr::copy_nonoverlapping(slice.as_ptr(), base.add(len), slice.len());
        }
        self.raw.unlock();
        self.len.set(len + slice.len());
        Ok(())
    }

    /// Extend the vector with elements from an iterator.
    ///
    /// This reserves capacity based on the iterator's size hint, then
    /// locks once and pushes all elements. If the iterator yields more
    /// elements than the size hint suggested, the handle is unlocked,
    /// resized, and re-locked as needed.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_extend`](Self::try_extend) for a fallible version.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut v = HVec::new();
    /// v.extend((0..100).map(|x| x * 2));
    /// assert_eq!(v.len(), 100);
    /// ```
    #[inline]
    pub fn extend<I>(&mut self, iter: I)
    where
        I: IntoIterator<Item = T>,
    {
        self.try_extend(iter)
            .expect("HVec::extend: allocation failed")
    }

    /// Try to extend the vector with elements from an iterator.
    #[inline]
    pub fn try_extend<I>(&mut self, iter: I) -> Result<(), HandleError>
    where
        I: IntoIterator<Item = T>,
    {
        let iter = iter.into_iter();
        let (lower, _) = iter.size_hint();
        if lower > 0 {
            self.reserve(lower)?;
        }

        let mut base = self.raw.lock() as *mut T;
        let mut len = self.len.get();
        let mut cap = self.capacity();

        for value in iter {
            if len >= cap {
                // Need to grow - unlock, resize, re-lock
                self.raw.unlock();
                self.len.set(len);
                self.grow()?;
                base = self.raw.lock() as *mut T;
                // Update our local state
                cap = self.capacity();
                len = self.len.get();
            }
            unsafe {
                ptr::write(base.add(len), value);
            }
            len += 1;
        }

        self.raw.unlock();
        self.len.set(len);
        Ok(())
    }

    /// Apply a function to all elements while locked.
    #[inline]
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&[T]) -> R,
    {
        let guard = self.lock();
        f(&*guard)
    }

    /// Apply a mutating function to all elements while locked.
    #[inline]
    pub fn with_mut<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut [T]) -> R,
    {
        let mut guard = self.lock_mut();
        f(&mut *guard)
    }
}

impl<T> Drop for HVec<T> {
    #[inline]
    fn drop(&mut self) {
        // Drop all elements
        let len = self.len.get();
        if len > 0 {
            let ptr = self.raw.lock();
            unsafe {
                let base = ptr as *mut T;
                for i in 0..len {
                    ptr::drop_in_place(base.add(i));
                }
            }
            self.raw.unlock();
        }
        // RawHandle::drop will dispose the handle
    }
}

impl<T> !Send for HVec<T> {} // nor Sync: the Memory Manager is the main thread's (crate::main_thread)

// ============================================================================
// HVecBuilder - Safe initialization pattern
// ============================================================================

/// A builder for constructing an `HVec` with pre-allocated capacity.
///
/// The handle is locked during construction, ensuring stable memory for
/// initialization. When `finish()` is called, the builder is consumed,
/// the handle is unlocked, and the `HVec` is returned.
///
/// This provides a safe alternative to manual pointer manipulation during
/// vector initialization.
///
/// # Example
///
/// ```rust,ignore
/// // Create a builder with capacity for 3 elements
/// let mut builder = HVec::<u32>::builder(3)?;
/// builder.push(1);
/// builder.push(2);
/// builder.push(3);
/// let v = builder.finish();
///
/// // Or use the hvec! macro which uses HVecBuilder internally
/// let v = hvec![1, 2, 3]?;
/// ```
pub struct HVecBuilder<T> {
    vec: HVec<T>,
    ptr: *mut T,
    len: usize,
    capacity: usize,
}

impl<T> HVecBuilder<T> {
    /// Push an element onto the builder.
    ///
    /// # Panics
    ///
    /// Panics if the builder is at capacity. The builder has fixed capacity
    /// set at creation time and cannot grow.
    #[inline]
    pub fn push(&mut self, value: T) {
        assert!(
            self.len < self.capacity,
            "HVecBuilder::push: at capacity (len={}, cap={})",
            self.len,
            self.capacity
        );
        unsafe {
            ptr::write(self.ptr.add(self.len), value);
        }
        self.len += 1;
    }

    /// Try to push an element onto the builder.
    ///
    /// Returns `Err(value)` if the builder is at capacity.
    #[inline]
    pub fn try_push(&mut self, value: T) -> Result<(), T> {
        if self.len >= self.capacity {
            return Err(value);
        }
        unsafe {
            ptr::write(self.ptr.add(self.len), value);
        }
        self.len += 1;
        Ok(())
    }

    /// Returns the number of elements in the builder.
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns true if the builder contains no elements.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the capacity of the builder.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Returns the remaining capacity (how many more elements can be pushed).
    #[inline]
    pub fn remaining(&self) -> usize {
        self.capacity - self.len
    }

    /// Consume the builder and return the finished `HVec`.
    ///
    /// The handle is unlocked and the vector is ready for use.
    #[inline]
    pub fn finish(self) -> HVec<T> {
        // Update the length in the HVec
        self.vec.len.set(self.len);
        // Unlock the handle
        self.vec.raw.unlock();
        // Return the HVec (we need to prevent Drop from running)
        // Use ManuallyDrop to take ownership without dropping
        let vec = unsafe { ptr::read(&self.vec) };
        mem::forget(self);
        vec
    }
}

impl<T> Drop for HVecBuilder<T> {
    #[inline]
    fn drop(&mut self) {
        // Drop any initialized elements
        for i in 0..self.len {
            unsafe {
                ptr::drop_in_place(self.ptr.add(i));
            }
        }
        // Unlock the handle (HVec::drop will dispose it)
        self.vec.raw.unlock();
        // Note: HVec::drop will run after this, but len is 0 so it won't
        // try to drop elements again
    }
}

// ============================================================================
// HVecRef - Immutable locked access
// ============================================================================

/// An immutable reference to locked HVec data.
///
/// This is similar to `Ref` from `RefCell`. When this guard is dropped,
/// the handle is automatically unlocked.
///
/// Use `lock()` to obtain an `HVecRef`, or `lock_mut()` for mutable access.
pub struct HVecRef<'a, T> {
    vec: &'a HVec<T>,
    ptr: *const T,
}

impl<'a, T> HVecRef<'a, T> {
    /// Returns the number of elements in the vector.
    #[inline]
    pub fn len(&self) -> usize {
        self.vec.len.get()
    }

    /// Returns true if the vector contains no elements.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.vec.len.get() == 0
    }

    /// Get the contents as a slice.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        let len = self.vec.len.get();
        if len == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.ptr, len) }
        }
    }

    /// Get a raw pointer to the data.
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self.ptr
    }
}

impl<T> Deref for HVecRef<'_, T> {
    type Target = [T];

    #[inline]
    fn deref(&self) -> &[T] {
        let len = self.vec.len.get();
        if len == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.ptr, len) }
        }
    }
}

impl<T> Drop for HVecRef<'_, T> {
    #[inline]
    fn drop(&mut self) {
        self.vec.raw.unlock();
    }
}

/// A mutable reference to locked HVec data.
///
/// This is similar to `RefMut` from `RefCell`. When this guard is dropped,
/// the handle is automatically unlocked.
///
/// Use `lock_mut()` to obtain an `HVecRefMut`.
pub struct HVecRefMut<'a, T> {
    vec: &'a mut HVec<T>,
    ptr: *mut T,
}

impl<'a, T> HVecRefMut<'a, T> {
    /// Returns the number of elements in the vector.
    #[inline]
    pub fn len(&self) -> usize {
        self.vec.len.get()
    }

    /// Returns true if the vector contains no elements.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.vec.len.get() == 0
    }

    /// Returns the current capacity (number of elements that fit without reallocation).
    #[inline]
    pub fn capacity(&self) -> usize {
        self.vec.capacity()
    }

    /// Get the contents as a slice.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        let len = self.vec.len.get();
        if len == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.ptr, len) }
        }
    }

    /// Get the contents as a mutable slice.
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        let len = self.vec.len.get();
        if len == 0 {
            &mut []
        } else {
            unsafe { core::slice::from_raw_parts_mut(self.ptr, len) }
        }
    }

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

    /// Push an element onto the vector.
    ///
    /// If the vector is at capacity, this will automatically grow the handle.
    /// The handle is temporarily unlocked during resize (allowing relocation),
    /// then re-locked. The internal pointer is updated after resize.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use `try_push` for a fallible version.
    #[inline]
    pub fn push(&mut self, value: T) {
        if let Err(e) = self.try_push(value) {
            panic!("HVecRefMut::push failed: {e:?}");
        }
    }

    /// Try to push an element onto the vector.
    ///
    /// If the vector is at capacity, this will automatically grow the handle.
    /// The handle is temporarily unlocked during resize (allowing relocation),
    /// then re-locked. The internal pointer is updated after resize.
    ///
    /// Returns `Err(HandleError)` if memory allocation fails.
    #[inline]
    pub fn try_push(&mut self, value: T) -> Result<(), HandleError> {
        let len = self.vec.len.get();
        if len >= self.vec.capacity() {
            // Unlock, grow, re-lock, update our pointer. Re-lock even when
            // the grow fails: the guard keeps using `self.ptr`, and the block
            // may have moved while it was unlocked.
            self.vec.raw.unlock();
            let grown = self.vec.grow();
            self.ptr = self.vec.raw.lock() as *mut T;
            grown?;
        }

        unsafe {
            ptr::write(self.ptr.add(len), value);
        }
        self.vec.len.set(len + 1);
        Ok(())
    }

    /// Reserve capacity for at least `additional` more elements.
    ///
    /// If the vector needs to grow, the handle is temporarily unlocked during
    /// resize (allowing relocation), then re-locked. The internal pointer is
    /// updated after resize.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use `try_reserve` for a fallible version.
    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        if let Err(e) = self.try_reserve(additional) {
            panic!("HVecRefMut::reserve failed: {e:?}");
        }
    }

    /// Try to reserve capacity for at least `additional` more elements.
    ///
    /// If the vector needs to grow, the handle is temporarily unlocked during
    /// resize (allowing relocation), then re-locked. The internal pointer is
    /// updated after resize.
    ///
    /// Returns `Err(HandleError)` if memory allocation fails.
    #[inline]
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), HandleError> {
        let len = self.vec.len.get();
        let required = len
            .checked_add(additional)
            .ok_or(HandleError::OutOfMemory)?;
        if required <= self.vec.capacity() {
            return Ok(());
        }

        // Unlock, reserve, re-lock, update our pointer
        // Re-lock (and refresh the pointer) whether or not the reserve worked.
        self.vec.raw.unlock();
        let reserved = self.vec.reserve(additional);
        self.ptr = self.vec.raw.lock() as *mut T;
        reserved
    }

    /// Pop an element from the vector.
    ///
    /// Returns `None` if the vector is empty.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        let len = self.vec.len.get();
        if len == 0 {
            return None;
        }

        let new_len = len - 1;
        self.vec.len.set(new_len);
        let value = unsafe { ptr::read(self.ptr.add(new_len)) };
        Some(value)
    }

    /// Clear the vector, dropping all elements.
    #[inline]
    pub fn clear(&mut self) {
        let len = self.vec.len.get();
        if len == 0 {
            return;
        }

        unsafe {
            for i in 0..len {
                ptr::drop_in_place(self.ptr.add(i));
            }
        }
        self.vec.len.set(0);
    }

    /// Swap two elements by index.
    ///
    /// # Panics
    ///
    /// Panics if either index is out of bounds.
    #[inline]
    pub fn swap(&mut self, a: usize, b: usize) {
        let len = self.vec.len.get();
        assert!(a < len && b < len, "index out of bounds");
        if a != b {
            unsafe {
                ptr::swap(self.ptr.add(a), self.ptr.add(b));
            }
        }
    }

    /// Truncate the vector to the given length, dropping excess elements.
    ///
    /// If `new_len` is greater than or equal to the current length, this is a no-op.
    #[inline]
    pub fn truncate(&mut self, new_len: usize) {
        let len = self.vec.len.get();
        if new_len >= len {
            return;
        }

        unsafe {
            for i in new_len..len {
                ptr::drop_in_place(self.ptr.add(i));
            }
        }
        self.vec.len.set(new_len);
    }
}

impl<T> Deref for HVecRefMut<'_, T> {
    type Target = [T];

    #[inline]
    fn deref(&self) -> &[T] {
        let len = self.vec.len.get();
        if len == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.ptr, len) }
        }
    }
}

impl<T> DerefMut for HVecRefMut<'_, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [T] {
        let len = self.vec.len.get();
        if len == 0 {
            &mut []
        } else {
            unsafe { core::slice::from_raw_parts_mut(self.ptr, len) }
        }
    }
}

impl<T> Drop for HVecRefMut<'_, T> {
    #[inline]
    fn drop(&mut self) {
        self.vec.raw.unlock();
    }
}

// ============================================================================
// IntoIterator implementations
// ============================================================================

/// An owning iterator over the elements of an `HVec`.
///
/// This struct is created by the `into_iter` method on `HVec`.
/// The handle remains locked for the duration of iteration.
pub struct HVecIntoIter<T> {
    vec: HVec<T>,
    ptr: *mut T,
    index: usize,
    len: usize,
}

impl<T> Iterator for HVecIntoIter<T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.len {
            return None;
        }
        let value = unsafe { ptr::read(self.ptr.add(self.index)) };
        self.index += 1;
        Some(value)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.len - self.index;
        (remaining, Some(remaining))
    }
}

impl<T> ExactSizeIterator for HVecIntoIter<T> {}

impl<T> Drop for HVecIntoIter<T> {
    #[inline]
    fn drop(&mut self) {
        // Drop remaining elements that weren't consumed
        for i in self.index..self.len {
            unsafe {
                ptr::drop_in_place(self.ptr.add(i));
            }
        }
        // Mark all elements as consumed so HVec::drop doesn't double-drop
        self.vec.len.set(0);
        // Unlock the handle
        self.vec.raw.unlock();
        // HVec::drop will dispose the handle
    }
}

impl<T> IntoIterator for HVec<T> {
    type Item = T;
    type IntoIter = HVecIntoIter<T>;

    /// Consumes the `HVec` and returns an iterator over its elements.
    ///
    /// The handle is locked for the duration of iteration and unlocked when
    /// the iterator is dropped.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let v = hvec![1, 2, 3]?;
    /// for val in v {
    ///     // val is owned
    /// }
    /// // v is consumed
    /// ```
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        let len = self.len.get();
        let ptr = self.raw.lock() as *mut T;
        HVecIntoIter {
            vec: self,
            ptr,
            index: 0,
            len,
        }
    }
}

/// A borrowing iterator that locks the `HVec` for the duration of iteration.
///
/// This struct is created by calling `into_iter` on `&HVec<T>`.
pub struct HVecIter<'a, T> {
    guard: HVecRef<'a, T>,
    index: usize,
}

impl<'a, T> Iterator for HVecIter<'a, T> {
    type Item = &'a T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let len = self.guard.vec.len.get();
        if self.index >= len {
            return None;
        }
        let value = unsafe { &*self.guard.ptr.add(self.index) };
        self.index += 1;
        Some(value)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.guard.vec.len.get() - self.index;
        (remaining, Some(remaining))
    }
}

impl<T> ExactSizeIterator for HVecIter<'_, T> {}

impl<'a, T> IntoIterator for &'a HVec<T> {
    type Item = &'a T;
    type IntoIter = HVecIter<'a, T>;

    /// Creates an iterator that locks the `HVec` and yields references to elements.
    ///
    /// The handle is locked when the iterator is created and unlocked when dropped.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let v = hvec![1, 2, 3]?;
    /// for val in &v {
    ///     // val is &i32
    /// }
    /// // v is still valid
    /// ```
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        HVecIter {
            guard: self.lock(),
            index: 0,
        }
    }
}

/// A mutable borrowing iterator that locks the `HVec` for the duration of iteration.
///
/// This struct is created by calling `into_iter` on `&mut HVec<T>`.
pub struct HVecIterMut<'a, T> {
    guard: HVecRefMut<'a, T>,
    index: usize,
}

impl<'a, T> Iterator for HVecIterMut<'a, T> {
    type Item = &'a mut T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let len = self.guard.vec.len.get();
        if self.index >= len {
            return None;
        }
        // Safety: we have exclusive access via HVecRefMut, and each index is only
        // returned once, so we can safely create a mutable reference with 'a lifetime
        let value = unsafe { &mut *self.guard.ptr.add(self.index) };
        self.index += 1;
        Some(value)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.guard.vec.len.get() - self.index;
        (remaining, Some(remaining))
    }
}

impl<T> ExactSizeIterator for HVecIterMut<'_, T> {}

// IntoIterator for the guard types (allows `for x in hv.lock()`)

impl<'a, T> IntoIterator for HVecRef<'a, T> {
    type Item = &'a T;
    type IntoIter = HVecIter<'a, T>;

    /// Converts an `HVecRef` into an iterator.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let v = hvec![1, 2, 3]?;
    /// for val in v.lock() {
    ///     // val is &i32
    /// }
    /// ```
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        HVecIter {
            guard: self,
            index: 0,
        }
    }
}

impl<'a, T> IntoIterator for HVecRefMut<'a, T> {
    type Item = &'a mut T;
    type IntoIter = HVecIterMut<'a, T>;

    /// Converts an `HVecRefMut` into an iterator.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut v = hvec![1, 2, 3]?;
    /// for val in v.lock_mut() {
    ///     *val *= 2;
    /// }
    /// ```
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        HVecIterMut {
            guard: self,
            index: 0,
        }
    }
}

impl<'a, T> IntoIterator for &'a mut HVec<T> {
    type Item = &'a mut T;
    type IntoIter = HVecIterMut<'a, T>;

    /// Creates an iterator that locks the `HVec` and yields mutable references to elements.
    ///
    /// The handle is locked when the iterator is created and unlocked when dropped.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut v = hvec![1, 2, 3]?;
    /// for val in &mut v {
    ///     *val *= 2;
    /// }
    /// ```
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        HVecIterMut {
            guard: self.lock_mut(),
            index: 0,
        }
    }
}

/// Creates an [`HVec`] containing the given elements.
///
/// This macro provides convenient syntax for creating handle-based vectors,
/// similar to the standard `vec![]` macro.
///
/// The macro is optimized to use a single lock/unlock cycle for initialization,
/// avoiding the overhead of multiple lock operations.
///
/// # Examples
///
/// Create an empty `HVec`:
/// ```rust,ignore
/// let v: HVec<i32> = hvec![];
/// ```
///
/// Create an `HVec` with elements:
/// ```rust,ignore
/// let v = hvec![1, 2, 3];
/// ```
///
/// Create an `HVec` with a repeated value:
/// ```rust,ignore
/// let v = hvec![0u8; 100];  // 100 zeros
/// ```
///
/// # Panics
///
/// Panics if memory allocation fails.
#[macro_export]
macro_rules! hvec {
    // Empty vector
    () => {
        $crate::collections::HVec::new()
    };

    // Repeated value: hvec![val; count]
    ($elem:expr; $count:expr) => {{
        // Helper function to establish type inference from the element
        // Requires Copy because we need to duplicate the value for each slot
        #[inline(always)]
        fn fill_hvec<T: Copy>(elem: T, count: usize) -> $crate::collections::HVec<T> {
            let mut builder = $crate::collections::HVec::<T>::builder(count);
            for _ in 0..count {
                builder.push(elem);
            }
            builder.finish()
        }
        fill_hvec($elem, $count)
    }};

    // List of elements: hvec![a, b, c]
    ($($elem:expr),+ $(,)?) => {{
        let elems = [$($elem),+];
        let count = elems.len();
        let mut builder = $crate::collections::HVec::builder(count);
        for elem in elems {
            builder.push(elem);
        }
        builder.finish()
    }};
}

// ============================================================================
// Toolbox interop (see the crate's docs): a slice (a `Vec`'s too) in, a `Vec`
// out.
// ============================================================================

// In a module of their own: an `impl` written straight in this module would
// come before the impls that macros and derives make in the order the
// compiler numbers them, and change their symbols in every program (a no_std
// program's binary must not change).
mod interop_impls {
    use super::*;

    impl<T: Copy> TryFrom<&[T]> for HVec<T> {
        type Error = HandleError;

        /// A copy of the slice in a handle (`HVec::try_from(vec.as_slice())`), or
        /// `HandleError::OutOfMemory`.
        #[inline]
        fn try_from(slice: &[T]) -> Result<Self, HandleError> {
            let mut v = Self::try_with_capacity(slice.len())?;
            v.try_extend_from_slice(slice)?;
            Ok(v)
        }
    }

    #[cfg(feature = "std")]
    impl<T: Copy> From<&HVec<T>> for std::vec::Vec<T> {
        /// A copy of the elements, for std's side (a worker thread).
        #[inline]
        fn from(v: &HVec<T>) -> Self {
            v.lock().as_slice().to_vec()
        }
    }
}

// ============================================================================
// Lending to scoped threads, and handing over (see `crate::handle`'s `Lent`
// and `Pinned`). In a module of their own, at the end, as above.
// ============================================================================

mod lend_impls {
    use super::*;
    use crate::handle::{Lent, LentMut};

    impl<T> HVec<T> {
        /// Lends the elements for reading (see `handle::Lent`): the block is
        /// moved high if it is in the application heap and locked; its state
        /// is put back when the guard is dropped. While the guard lives the
        /// vector cannot be changed (it is borrowed), and `&[T]` from it may
        /// go to `std::thread::scope` threads when `T: Sync`.
        #[inline]
        pub fn lend(&mut self) -> Lent<'_, [T]> {
            // Safety: the vector's handle holds `len` initialized elements and
            // is never purgeable; `&mut self`, which the guard keeps, keeps
            // every push, resize and the drop away while it lives.
            unsafe { crate::handle::lend_elements(self.raw.as_raw(), self.len.get()) }
        }

        /// Lends the elements for reading and writing (see
        /// [`lend`](Self::lend)); `chunks_mut` of it may go to
        /// `std::thread::scope` threads when `T: Send`.
        #[inline]
        pub fn lend_mut(&mut self) -> LentMut<'_, [T]> {
            // Safety: as `lend`.
            unsafe { crate::handle::lend_elements_mut(self.raw.as_raw(), self.len.get()) }
        }
    }

    #[cfg(feature = "std")]
    impl<T: Send + 'static> HVec<T> {
        /// Hands the elements over as a `Pinned<[T]>` of fixed length (see
        /// `handle::Pinned`): consumes the vector, makes its block
        /// unpurgeable, moves it high when it is in the application heap and
        /// locks it. Main thread only. On failure the vector comes back with
        /// the error.
        #[track_caller]
        #[inline]
        pub fn try_pin(self) -> Result<crate::handle::Pinned<[T]>, (HVec<T>, HandleError)> {
            let len = self.len.get();
            let this = mem::ManuallyDrop::new(self);
            // Safety: `this` is never used or dropped again; the handle moves out.
            let raw = unsafe { ptr::read(&this.raw) };
            // Safety: the handle holds `len` initialized elements.
            match unsafe { crate::handle::pin_elements::<T>(raw, len) } {
                Ok(pinned) => Ok(pinned),
                Err((raw, e)) => Err((HVec { raw, len: Cell::new(len), _marker: PhantomData }, e)),
            }
        }

        /// [`try_pin`](Self::try_pin); panics on failure.
        #[track_caller]
        #[inline]
        pub fn pin(self) -> crate::handle::Pinned<[T]> {
            match self.try_pin() {
                Ok(p) => p,
                Err((_, e)) => panic!("HVec::pin: {e}"),
            }
        }

        /// For `Pinned::unpin`: the vector whose handle is `raw` with `len`
        /// elements.
        ///
        /// # Safety
        ///
        /// `raw` holds `len` initialized elements of `T` and at least
        /// `len * size_of::<T>()` bytes.
        #[doc(hidden)]
        #[inline]
        pub unsafe fn __from_raw_len(raw: RawHandle, len: usize) -> HVec<T> {
            HVec { raw, len: Cell::new(len), _marker: PhantomData }
        }
    }
}
