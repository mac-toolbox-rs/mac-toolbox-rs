//! Handle-based growable vector.

use core::cell::Cell;
use core::marker::PhantomData;
use core::mem;
use core::ops::{Deref, DerefMut};
use core::ptr;

use crate::handle::{HandleError, Hold, RawHandle};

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
/// // Create a vector and push elements
/// let mut v = HVec::new();
/// v.push(1);
/// v.push(2);
/// v.push(3);
///
/// // Read elements with a lock (or `v.with(|s| ...)`, which takes `&self`)
/// {
///     let guard = v.lock();
///     let sum: i32 = guard.iter().sum();
///     assert_eq!(sum, 6);
/// } // its state is put back here
///
/// // For batch operations, use extend() - handles resizing automatically
/// v.extend(0..100);
/// v.extend_from_slice(&[200, 201, 202]);
///
/// // lock_mut() keeps the handle locked and grows it on push (its state is
/// // put back for the resize, and the lock taken again after)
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
    /// The number of elements.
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
        let () = crate::handle::FitsBlock::<T>::CHECK;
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
    /// Use `push()` to add elements (at most `capacity`), then call
    /// `finish()` to get the completed `HVec`.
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
        Ok(HVecBuilder { vec: Self::try_with_capacity(capacity)?, capacity })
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

    /// The elements' start now, unlocked (dangling for a zero-sized `T`).
    /// Valid only until the next call that can move memory: for code that
    /// reads or writes elements and calls nothing in between (only a Memory
    /// Manager call moves a block, and an `HVec`'s is never purgeable).
    #[inline]
    fn data(&self) -> *mut T {
        if mem::size_of::<T>() == 0 {
            return ptr::NonNull::dangling().as_ptr();
        }
        unsafe { self.raw.master_ptr() as *mut T }
    }

    /// Locks the block (moving it high first when `high`) and gives the
    /// lock and the elements' start.
    #[inline]
    fn hold(&mut self, high: bool) -> (Hold, *mut T) {
        // Safety: the vector's handle is valid and never purgeable, and
        // `&mut self` (which the caller's guard keeps) keeps every other use
        // of it away while the lock lives.
        let (hold, start) = unsafe { Hold::take(self.raw.as_raw(), high) };
        (hold, if mem::size_of::<T>() == 0 { ptr::NonNull::dangling().as_ptr() } else { start as *mut T })
    }

    /// Locks the block where it is and gives a guard to read the elements:
    /// for a short access that allocates nothing while the guard lives (see
    /// `handle::Locked`). Its state is put back when the guard is dropped.
    /// While the guard lives the vector cannot be changed (it is borrowed),
    /// and `&[T]` from it may go to `std::thread::scope` threads when
    /// `T: Sync` (lend with [`lock_high`](Self::lock_high), though).
    #[inline]
    pub fn lock(&mut self) -> HVecRef<'_, T> {
        let (hold, ptr) = self.hold(false);
        HVecRef { _hold: hold, vec: self, ptr }
    }

    /// Locks the block where it is and gives a guard to read, change and
    /// push elements (see [`lock`](Self::lock)); its `chunks_mut` may go to
    /// `std::thread::scope` threads when `T: Send`.
    #[inline]
    pub fn lock_mut(&mut self) -> HVecRefMut<'_, T> {
        let (hold, ptr) = self.hold(false);
        HVecRefMut { hold, vec: self, ptr, high: false }
    }

    /// Moves the block high (when it is in the application heap and
    /// unlocked), then locks it for reading: for a long lock, one held while
    /// memory is allocated, or one lent to scoped threads.
    #[inline]
    pub fn lock_high(&mut self) -> HVecRef<'_, T> {
        let (hold, ptr) = self.hold(true);
        HVecRef { _hold: hold, vec: self, ptr }
    }

    /// [`lock_high`](Self::lock_high), for reading, changing and pushing (a
    /// push that grows the block moves it high again).
    #[inline]
    pub fn lock_high_mut(&mut self) -> HVecRefMut<'_, T> {
        let (hold, ptr) = self.hold(true);
        HVecRefMut { hold, vec: self, ptr, high: true }
    }

    /// Move the handle high in the heap without locking.
    #[inline]
    pub fn move_high(&mut self) {
        self.raw.move_high();
    }

    /// Push an element onto the vector.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use `try_push` for a fallible version.
    #[inline]
    pub fn push(&mut self, value: T) {
        if let Err(e) = self.try_push(value) {
            panic!("HVec::push failed: {e:?}");
        }
    }

    /// Try to push an element onto the vector.
    ///
    /// Returns `Ok(())` on success, or an error if reallocation fails.
    #[inline]
    pub fn try_push(&mut self, value: T) -> Result<(), HandleError> {
        let len = self.len.get();
        if len >= self.capacity() {
            self.grow()?;
        }

        // Nothing moves the block between reading its address and the write.
        unsafe {
            ptr::write(self.data().add(len), value);
        }
        self.len.set(len + 1);
        Ok(())
    }

    /// Pop an element from the vector.
    ///
    /// Returns `None` if the vector is empty.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        let len = self.len.get();
        if len == 0 {
            return None;
        }

        let new_len = len - 1;
        self.len.set(new_len);
        // Nothing moves the block between reading its address and the read.
        Some(unsafe { ptr::read(self.data().add(new_len)) })
    }

    /// Clear the vector, dropping all elements.
    #[inline]
    pub fn clear(&mut self) {
        let len = self.len.get();
        if len == 0 {
            return;
        }

        // Locked while the elements are dropped (a drop may allocate).
        self.len.set(0);
        let (_hold, base) = self.hold(false);
        unsafe {
            for i in 0..len {
                ptr::drop_in_place(base.add(i));
            }
        }
    }

    /// Get an element by index.
    #[inline]
    pub fn get(&self, index: usize) -> Option<T>
    where
        T: Copy,
    {
        let len = self.len.get();
        if index >= len {
            return None;
        }

        // Nothing moves the block between reading its address and the read.
        Some(unsafe { ptr::read(self.data().add(index)) })
    }

    /// Set an element by index.
    ///
    /// Returns the old value, or None if index is out of bounds.
    #[inline]
    pub fn set(&mut self, index: usize, value: T) -> Option<T> {
        let len = self.len.get();
        if index >= len {
            return None;
        }

        // Nothing moves the block between reading its address and the swap.
        Some(unsafe { ptr::replace(self.data().add(index), value) })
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

        let new_cap = required.max(self.capacity().saturating_mul(2));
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
    /// reserves all needed capacity upfront.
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
        // Nothing moves the block during the copy (it calls nothing; the
        // slice cannot be this vector's, which is borrowed mutably).
        unsafe {
            ptr::copy_nonoverlapping(slice.as_ptr(), self.data().add(len), slice.len());
        }
        self.len.set(len + slice.len());
        Ok(())
    }

    /// Extend the vector with elements from an iterator.
    ///
    /// This reserves capacity based on the iterator's size hint, then
    /// pushes all elements, growing the handle when the iterator yields more
    /// than its size hint said.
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

        // The iterator may allocate, so the block is not locked: each value
        // is written at the address read after the iterator gave it.
        for value in iter {
            self.try_push(value)?;
        }
        Ok(())
    }

    /// Apply a function to all elements, the block locked where it is while
    /// `f` runs (its state is put back after). Takes `&self`: calls nest.
    #[inline]
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&[T]) -> R,
    {
        // Safety: the handle holds `len` initialized elements; `f` can reach
        // only `&self` methods, none of which changes the vector.
        unsafe { crate::handle::with_slice(self.raw.as_raw(), self.len.get(), f) }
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
        // Drop all elements, the block locked (a drop may allocate); it is
        // disposed of next.
        let len = self.len.get();
        if len > 0 && mem::needs_drop::<T>() {
            unsafe {
                let base = if mem::size_of::<T>() == 0 { self.data() } else { self.raw.lock_raw() as *mut T };
                for i in 0..len {
                    ptr::drop_in_place(base.add(i));
                }
            }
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
/// It pushes into the vector's block, whose capacity is fixed when the
/// builder is made; `finish()` gives the `HVec`.
///
/// # Example
///
/// ```rust,ignore
/// // Create a builder with capacity for 3 elements
/// let mut builder = HVec::<u32>::builder(3);
/// builder.push(1);
/// builder.push(2);
/// builder.push(3);
/// let v = builder.finish();
///
/// // Or use the hvec! macro which uses HVecBuilder internally
/// let v = hvec![1, 2, 3];
/// ```
pub struct HVecBuilder<T> {
    vec: HVec<T>,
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
        let len = self.vec.len.get();
        assert!(
            len < self.capacity,
            "HVecBuilder::push: at capacity (len={}, cap={})",
            len,
            self.capacity
        );
        // Nothing moves the block between reading its address and the write.
        unsafe {
            ptr::write(self.vec.data().add(len), value);
        }
        self.vec.len.set(len + 1);
    }

    /// Try to push an element onto the builder.
    ///
    /// Returns `Err(value)` if the builder is at capacity.
    #[inline]
    pub fn try_push(&mut self, value: T) -> Result<(), T> {
        let len = self.vec.len.get();
        if len >= self.capacity {
            return Err(value);
        }
        unsafe {
            ptr::write(self.vec.data().add(len), value);
        }
        self.vec.len.set(len + 1);
        Ok(())
    }

    /// Returns the number of elements in the builder.
    #[inline]
    pub fn len(&self) -> usize {
        self.vec.len.get()
    }

    /// Returns true if the builder contains no elements.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.vec.len.get() == 0
    }

    /// Returns the capacity of the builder.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Returns the remaining capacity (how many more elements can be pushed).
    #[inline]
    pub fn remaining(&self) -> usize {
        self.capacity - self.vec.len.get()
    }

    /// Consume the builder and return the finished `HVec`.
    #[inline]
    pub fn finish(self) -> HVec<T> {
        self.vec
    }
}

// ============================================================================
// HVecRef - Immutable locked access
// ============================================================================

/// A guard to read an `HVec`'s elements, the block locked: made by
/// `lock()` and `lock_high()`. It holds the vector's `&mut` borrow, and when
/// dropped puts the handle's state back. Neither `Send` nor `Sync`.
pub struct HVecRef<'a, T> {
    _hold: Hold,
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
        self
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
            // Safety: locked, with `len` initialized elements.
            unsafe { core::slice::from_raw_parts(self.ptr, len) }
        }
    }
}

/// A guard to read, change and push an `HVec`'s elements, the block locked:
/// made by `lock_mut()` and `lock_high_mut()`. When dropped it puts the
/// handle's state back. Neither `Send` nor `Sync`.
pub struct HVecRefMut<'a, T> {
    hold: Hold,
    vec: &'a mut HVec<T>,
    ptr: *mut T,
    /// Locked high (a grow locks it high again).
    high: bool,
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
        self
    }

    /// Get the contents as a mutable slice.
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self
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

    /// Resizes the block by `f` with the guard's lock let go: the handle's
    /// state is put back for the resize, then the lock is taken again (and
    /// the pointer refreshed) whether or not `f` worked.
    #[inline]
    fn unlocked<R>(&mut self, f: impl FnOnce(&mut HVec<T>) -> R) -> R {
        self.hold = Hold::NONE;
        let result = f(self.vec);
        let (hold, ptr) = self.vec.hold(self.high);
        self.hold = hold;
        self.ptr = ptr;
        result
    }

    /// Push an element onto the vector.
    ///
    /// If the vector is at capacity, this will automatically grow the handle.
    /// The lock is let go for the resize (the block may move), then taken
    /// again. The internal pointer is updated after resize.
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
    /// If the vector is at capacity, this will automatically grow the handle
    /// (see [`push`](Self::push)).
    ///
    /// Returns `Err(HandleError)` if memory allocation fails.
    #[inline]
    pub fn try_push(&mut self, value: T) -> Result<(), HandleError> {
        let len = self.vec.len.get();
        if len >= self.vec.capacity() {
            self.unlocked(|vec| vec.grow())?;
        }

        unsafe {
            ptr::write(self.ptr.add(len), value);
        }
        self.vec.len.set(len + 1);
        Ok(())
    }

    /// Reserve capacity for at least `additional` more elements.
    ///
    /// If the vector needs to grow, the lock is let go for the resize, then
    /// taken again. The internal pointer is updated after resize.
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

    /// Try to reserve capacity for at least `additional` more elements
    /// (see [`reserve`](Self::reserve)).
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

        self.unlocked(|vec| vec.reserve(additional))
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
        self.truncate(0);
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

        // The length first: a drop that panics leaves no element dropped twice.
        self.vec.len.set(new_len);
        unsafe {
            for i in new_len..len {
                ptr::drop_in_place(self.ptr.add(i));
            }
        }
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

// ============================================================================
// IntoIterator implementations
// ============================================================================

/// An owning iterator over the elements of an `HVec`.
///
/// This struct is created by the `into_iter` method on `HVec`. The handle is
/// not locked between elements: each is read at the address of the moment.
pub struct HVecIntoIter<T> {
    vec: HVec<T>,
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
        // Nothing moves the block between reading its address and the read.
        let value = unsafe { ptr::read(self.vec.data().add(self.index)) };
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
        // Drop remaining elements that weren't consumed, the block locked (a
        // drop may allocate); HVec::drop disposes of it next.
        if self.index < self.len && mem::needs_drop::<T>() {
            unsafe {
                let base = if mem::size_of::<T>() == 0 { self.vec.data() } else { self.vec.raw.lock_raw() as *mut T };
                for i in self.index..self.len {
                    ptr::drop_in_place(base.add(i));
                }
            }
        }
    }
}

impl<T> IntoIterator for HVec<T> {
    type Item = T;
    type IntoIter = HVecIntoIter<T>;

    /// Consumes the `HVec` and returns an iterator over its elements.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let v = hvec![1, 2, 3];
    /// for val in v {
    ///     // val is owned
    /// }
    /// // v is consumed
    /// ```
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        let len = self.len.get();
        // The iterator owns the elements now: the vector's drop leaves them.
        self.len.set(0);
        HVecIntoIter {
            vec: self,
            index: 0,
            len,
        }
    }
}

// Iterating a locked `HVec`: by reference to its guard, so that no item can
// outlive the guard (and with it the lock). A guard taken by value would have
// to give items that live as long as the vector's borrow, which the guard's
// drop (which unlocks the block) ends first.

impl<'g, T> IntoIterator for &'g HVecRef<'_, T> {
    type Item = &'g T;
    type IntoIter = core::slice::Iter<'g, T>;

    /// Iterates the elements while the guard lives.
    ///
    /// ```rust,ignore
    /// let mut v = hvec![1, 2, 3];
    /// for val in &v.lock() {
    ///     // val is &i32, valid while the guard (a temporary of the loop) lives
    /// }
    /// ```
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

impl<'g, T> IntoIterator for &'g HVecRefMut<'_, T> {
    type Item = &'g T;
    type IntoIter = core::slice::Iter<'g, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

impl<'g, T> IntoIterator for &'g mut HVecRefMut<'_, T> {
    type Item = &'g mut T;
    type IntoIter = core::slice::IterMut<'g, T>;

    /// Iterates the elements mutably while the guard lives.
    ///
    /// ```rust,ignore
    /// let mut v = hvec![1, 2, 3];
    /// for val in &mut v.lock_mut() {
    ///     *val *= 2;
    /// }
    /// ```
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.as_mut_slice().iter_mut()
    }
}

/// Creates an [`HVec`] containing the given elements.
///
/// This macro provides convenient syntax for creating handle-based vectors,
/// similar to the standard `vec![]` macro.
///
/// The macro allocates the block once, at its final size.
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
            v.with(|s| s.to_vec())
        }
    }
}

// ============================================================================
// Handing over (see `crate::handle`'s `Pinned`). In a module of their own,
// at the end, as above.
// ============================================================================

#[cfg(feature = "std")]
mod pin_impls {
    use super::*;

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

// ============================================================================
// Large vectors that grow by what they need. In a module of their own, at the
// end, as above.
// ============================================================================

mod large_impls {
    use super::*;

    impl<T: Copy> HVec<T> {
        /// `len` times `value`, from temporary memory where there is some
        /// (see [`RawHandle::try_new_large`]): for the data of a document,
        /// which is not to need room in the application's partition.
        pub fn try_large(len: usize, value: T) -> Result<Self, HandleError> {
            let () = crate::handle::FitsBlock::<T>::CHECK;
            let size = len.checked_mul(mem::size_of::<T>()).ok_or(HandleError::OutOfMemory)?;
            let this = HVec { raw: RawHandle::try_new_large(size)?, len: Cell::new(0), _marker: PhantomData };
            // SAFETY: a block of this size; writing the values calls nothing.
            unsafe { this.fill(0, len, value) };
            Ok(this)
        }

        /// Makes the vector this long, with `value` in the new places, and
        /// its block as large as that (`Vec::resize` doubles it). When the
        /// block cannot grow where it is, the elements move to another one
        /// (see [`try_large`](Self::try_large)). On an error nothing has
        /// changed.
        pub fn try_resize(&mut self, len: usize, value: T) -> Result<(), HandleError> {
            let old = self.len.get();
            if len <= old {
                self.len.set(len);
                // Giving memory back does not fail.
                return self.resize_capacity(len);
            }
            if len > self.capacity() && self.resize_capacity(len).is_err() {
                let size = len.checked_mul(mem::size_of::<T>()).ok_or(HandleError::OutOfMemory)?;
                let new = RawHandle::try_new_large(size)?;
                // SAFETY: two blocks, both with room for the old elements;
                // nothing moves one during the copy.
                unsafe { ptr::copy_nonoverlapping(self.data() as *const T, new.master_ptr() as *mut T, old) };
                self.raw = new;
            }
            // SAFETY: the block has room for `len` elements.
            unsafe { self.fill(old, len, value) };
            Ok(())
        }

        /// # Safety
        ///
        /// The block has room for `to` elements.
        #[inline]
        unsafe fn fill(&self, from: usize, to: usize, value: T) {
            for index in from..to {
                // SAFETY: as the caller says; nothing here moves the block.
                unsafe { self.data().add(index).write(value) };
            }
            self.len.set(to);
        }
    }
}
