//! Simple collections for Classic Mac OS
//!
//! These collections use the Mac OS Memory Manager directly via NewPtr/DisposePtr,
//! avoiding the need for the full `alloc` crate which pulls in large lookup tables
//! from `core` that exceed the 32KB TOC limit.

use core::mem;
use core::ops::{Deref, DerefMut};
use core::ptr::{self, NonNull};
use core::slice;

// Mac OS Memory Manager functions
extern "C" {
    fn NewPtr(byteCount: i32) -> *mut u8;
    fn DisposePtr(p: *mut u8);
    // Use BlockMoveData for copying - it's in InterfaceLib
    fn BlockMoveData(srcPtr: *const u8, destPtr: *mut u8, byteCount: i32);
}

/// A simple growable array type using Mac OS Memory Manager.
///
/// This is a minimal Vec implementation that doesn't depend on `alloc` crate,
/// avoiding the large lookup tables in `core` that cause TOC overflow.
///
/// # Example
///
/// ```ignore
/// use mac_toolbox::collections::MacVec;
///
/// let mut v = MacVec::new();
/// v.push(1);
/// v.push(2);
/// v.push(3);
///
/// for item in &v {
///     // do something with item
/// }
/// ```
pub struct MacVec<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
}

impl<T> MacVec<T> {
    /// Creates a new empty `MacVec`.
    pub const fn new() -> Self {
        MacVec {
            // Use NonNull::dangling() for empty vectors
            ptr: NonNull::dangling(),
            len: 0,
            cap: 0,
        }
    }

    /// Returns the number of elements in the vector.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the vector contains no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the number of elements the vector can hold without reallocating.
    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// Appends an element to the back of the vector.
    ///
    /// Returns `true` on success, `false` if allocation failed.
    pub fn push(&mut self, value: T) -> bool {
        if self.len == self.cap {
            if !self.grow() {
                return false;
            }
        }
        unsafe {
            ptr::write(self.ptr.as_ptr().add(self.len), value);
        }
        self.len += 1;
        true
    }

    /// Removes the last element from the vector and returns it, or `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            None
        } else {
            self.len -= 1;
            unsafe { Some(ptr::read(self.ptr.as_ptr().add(self.len))) }
        }
    }

    /// Clears the vector, removing all values.
    pub fn clear(&mut self) {
        // Drop all elements
        while self.pop().is_some() {}
    }

    /// Returns a reference to the element at the given index, or `None` if out of bounds.
    pub fn get(&self, index: usize) -> Option<&T> {
        if index < self.len {
            unsafe { Some(&*self.ptr.as_ptr().add(index)) }
        } else {
            None
        }
    }

    /// Returns a mutable reference to the element at the given index, or `None` if out of bounds.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index < self.len {
            unsafe { Some(&mut *self.ptr.as_ptr().add(index)) }
        } else {
            None
        }
    }

    /// Returns a slice containing all elements.
    pub fn as_slice(&self) -> &[T] {
        if self.len == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
        }
    }

    /// Returns a mutable slice containing all elements.
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        if self.len == 0 {
            &mut []
        } else {
            unsafe { slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
        }
    }

    /// Grows the vector's capacity. Returns true on success, false on allocation failure.
    fn grow(&mut self) -> bool {
        let new_cap = if self.cap == 0 { 4 } else { self.cap * 2 };
        let new_size = new_cap * mem::size_of::<T>();

        let new_ptr = unsafe { NewPtr(new_size as i32) };
        if new_ptr.is_null() {
            return false;
        }

        // Copy old data to new buffer using Mac OS BlockMoveData
        if self.cap > 0 {
            unsafe {
                BlockMoveData(
                    self.ptr.as_ptr() as *const u8,
                    new_ptr,
                    (self.len * mem::size_of::<T>()) as i32,
                );
                // Free old buffer
                DisposePtr(self.ptr.as_ptr() as *mut u8);
            }
        }

        self.ptr = unsafe { NonNull::new_unchecked(new_ptr as *mut T) };
        self.cap = new_cap;
        true
    }
}

impl<T> Drop for MacVec<T> {
    fn drop(&mut self) {
        // Drop all elements
        self.clear();
        // Free the buffer
        if self.cap > 0 {
            unsafe {
                DisposePtr(self.ptr.as_ptr() as *mut u8);
            }
        }
    }
}

impl<T> Deref for MacVec<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T> DerefMut for MacVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T> Default for MacVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

// Iterator support
impl<'a, T> IntoIterator for &'a MacVec<T> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

impl<'a, T> IntoIterator for &'a mut MacVec<T> {
    type Item = &'a mut T;
    type IntoIter = slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.as_mut_slice().iter_mut()
    }
}

/// A simple heap-allocated box using Mac OS Memory Manager.
///
/// This is a minimal Box implementation that doesn't depend on `alloc` crate.
pub struct MacBox<T> {
    ptr: NonNull<T>,
}

impl<T> MacBox<T> {
    /// Allocates memory on the heap and places `value` into it.
    /// Returns `None` if allocation fails.
    pub fn new(value: T) -> Option<Self> {
        let size = mem::size_of::<T>();
        let ptr = unsafe { NewPtr(size as i32) };
        if ptr.is_null() {
            return None;
        }
        unsafe {
            ptr::write(ptr as *mut T, value);
        }
        Some(MacBox {
            ptr: unsafe { NonNull::new_unchecked(ptr as *mut T) },
        })
    }

    /// Consumes the box and returns the contained value.
    pub fn into_inner(self) -> T {
        let value = unsafe { ptr::read(self.ptr.as_ptr()) };
        // Prevent Drop from running (we'll free manually)
        let ptr = self.ptr.as_ptr() as *mut u8;
        mem::forget(self);
        unsafe {
            DisposePtr(ptr);
        }
        value
    }
}

impl<T> Drop for MacBox<T> {
    fn drop(&mut self) {
        unsafe {
            // Drop the value
            ptr::drop_in_place(self.ptr.as_ptr());
            // Free the memory
            DisposePtr(self.ptr.as_ptr() as *mut u8);
        }
    }
}

impl<T> Deref for MacBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        unsafe { self.ptr.as_ref() }
    }
}

impl<T> DerefMut for MacBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { self.ptr.as_mut() }
    }
}
