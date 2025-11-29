//! Handle-based growable vector.

use core::cell::Cell;
use core::marker::PhantomData;
use core::mem;
use core::ops::{Deref, DerefMut};
use core::ptr;

use super::raw::{HandleError, RawHandle};

/// A growable array stored in a relocatable handle.
///
/// Similar to `Vec<T>` but uses handle-based storage for better memory
/// management on Classic Mac OS.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::handle::HVec;
///
/// // Create a vector and push elements (each push locks/unlocks)
/// let mut v = HVec::new()?;
/// v.push(1)?;
/// v.push(2)?;
/// v.push(3)?;
///
/// // Read elements with immutable lock
/// {
///     let guard = v.lock();
///     let sum: i32 = guard.iter().sum();
///     assert_eq!(sum, 6);
/// }
///
/// // For batch operations, use extend() - handles resizing automatically
/// v.extend(0..100)?;
/// v.extend_from_slice(&[200, 201, 202])?;
///
/// // For multiple mutations without resizing, reserve then lock
/// v.reserve(50)?;
/// {
///     let mut guard = v.lock_mut();
///     for i in 0..50 {
///         guard.push(i);  // Won't panic, we have capacity
///     }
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
    #[inline]
    pub fn with_capacity(capacity: usize) -> Result<Self, HandleError> {
        let size = capacity
            .checked_mul(mem::size_of::<T>())
            .unwrap_or(usize::MAX);
        let raw = RawHandle::new_clear(size)?;

        Ok(HVec {
            raw,
            len: Cell::new(0),
            _marker: PhantomData,
        })
    }

    /// Create a new empty HVec with the given capacity, returning it already locked.
    ///
    /// This is useful for initialization patterns where you need to populate
    /// the vector immediately after allocation, avoiding a separate lock call.
    ///
    /// Returns the vector and a raw pointer to the data. The caller is responsible
    /// for unlocking the vector when done (by calling `unlock()` on the `HVec`).
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let (mut v, ptr) = HVec::<u32>::with_capacity_locked(3)?;
    /// unsafe {
    ///     ptr::write(ptr, 1);
    ///     ptr::write(ptr.add(1), 2);
    ///     ptr::write(ptr.add(2), 3);
    /// }
    /// v.set_len(3);
    /// v.unlock();
    /// ```
    #[inline]
    pub fn with_capacity_locked(capacity: usize) -> Result<(Self, *mut T), HandleError> {
        let size = capacity
            .checked_mul(mem::size_of::<T>())
            .unwrap_or(usize::MAX);
        let (raw, ptr) = RawHandle::new_clear_locked(size)?;

        Ok((
            HVec {
                raw,
                len: Cell::new(0),
                _marker: PhantomData,
            },
            ptr as *mut T,
        ))
    }

    /// Create a new empty HVec with default capacity.
    #[inline]
    pub fn new() -> Result<Self, HandleError> {
        Self::with_capacity(Self::DEFAULT_CAPACITY)
    }

    /// Set the length of the vector.
    ///
    /// # Safety
    ///
    /// This is safe because setting len to a value beyond initialized elements
    /// only matters when accessing them, which requires locking. However, the
    /// caller must ensure elements are properly initialized before accessing.
    #[inline]
    pub fn set_len(&self, len: usize) {
        self.len.set(len);
    }

    /// Unlock the handle.
    ///
    /// This is typically called automatically when guards are dropped, but
    /// can be called manually for handles created with `with_capacity_locked`.
    #[inline]
    pub fn unlock(&self) {
        self.raw.unlock();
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
        let size = self.raw.size();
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
    /// Returns `Ok(())` on success, or an error if reallocation fails.
    ///
    /// Note: For multiple push operations, consider using `lock_mut()` to get
    /// a guard and calling `push()` on it to avoid repeated lock/unlock cycles.
    #[inline]
    pub fn push(&mut self, value: T) -> Result<(), HandleError> {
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
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut v = HVec::new()?;
    /// v.extend_from_slice(&[1, 2, 3, 4, 5])?;
    /// assert_eq!(v.len(), 5);
    /// ```
    #[inline]
    pub fn extend_from_slice(&mut self, slice: &[T]) -> Result<(), HandleError>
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
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut v = HVec::new()?;
    /// v.extend((0..100).map(|x| x * 2))?;
    /// assert_eq!(v.len(), 100);
    /// ```
    #[inline]
    pub fn extend<I>(&mut self, iter: I) -> Result<(), HandleError>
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

unsafe impl<T: Send> Send for HVec<T> {}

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
    /// # Panics
    ///
    /// Panics if the vector is at capacity. Use `try_push` for a fallible version,
    /// or ensure sufficient capacity with `HVec::reserve` before locking.
    #[inline]
    pub fn push(&mut self, value: T) {
        if self.try_push(value).is_err() {
            panic!("HVecRefMut::push failed: at capacity (cannot resize while locked)");
        }
    }

    /// Try to push an element onto the vector.
    ///
    /// Returns `Err(value)` if the vector is at capacity (cannot resize while locked).
    #[inline]
    pub fn try_push(&mut self, value: T) -> Result<(), T> {
        let len = self.vec.len.get();
        let cap = self.capacity();
        if len >= cap {
            return Err(value);
        }

        unsafe {
            ptr::write(self.ptr.add(len), value);
        }
        self.vec.len.set(len + 1);
        Ok(())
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
/// let v: HVec<i32> = hvec![]?;
/// ```
///
/// Create an `HVec` with elements:
/// ```rust,ignore
/// let v = hvec![1, 2, 3]?;
/// ```
///
/// Create an `HVec` with a repeated value:
/// ```rust,ignore
/// let v = hvec![0u8; 100]?;  // 100 zeros
/// ```
///
/// # Errors
///
/// Returns `Err(HandleError)` if memory allocation fails.
#[macro_export]
macro_rules! hvec {
    // Empty vector
    () => {
        $crate::handle::HVec::new()
    };

    // Repeated value: hvec![val; count]
    ($elem:expr; $count:expr) => {{
        // Helper function to establish type inference from the element
        // Requires Copy because we need to duplicate the value for each slot
        #[inline(always)]
        fn fill_hvec<T: Copy>(elem: T, count: usize) -> Result<$crate::handle::HVec<T>, $crate::handle::HandleError> {
            let (v, ptr) = $crate::handle::HVec::<T>::with_capacity_locked(count)?;
            for i in 0..count {
                unsafe {
                    core::ptr::write(ptr.add(i), elem);
                }
            }
            v.set_len(count);
            v.unlock();
            Ok(v)
        }
        fill_hvec($elem, $count)
    }};

    // List of elements: hvec![a, b, c]
    ($($elem:expr),+ $(,)?) => {{
        let elems = [$($elem),+];
        let count = elems.len();
        // Allocate and get the handle already locked
        match $crate::handle::HVec::with_capacity_locked(count) {
            Ok((v, ptr)) => {
                // Copy all elements while locked
                unsafe {
                    core::ptr::copy_nonoverlapping(elems.as_ptr(), ptr, count);
                }
                v.set_len(count);
                v.unlock();
                Ok(v)
            }
            Err(e) => Err(e),
        }
    }};
}
