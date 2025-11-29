//! Handle-based string with MacRoman encoding.
//!
//! `HString` stores strings in relocatable memory using MacRoman encoding,
//! the native character encoding for Classic Mac OS. It provides easy conversion
//! to/from UTF-8 and Pascal strings for Toolbox API interop.

use core::cell::Cell;
use core::ops::Deref;
use core::ptr;

use crate::handle::{HandleError, RawHandle};
use crate::encoding::{char_to_macroman, macroman_to_char, MacRomanChars};

/// A growable string stored in a relocatable handle using MacRoman encoding.
///
/// `HString` is the handle-based equivalent of `String`, but stores text in
/// MacRoman encoding (the native Mac OS encoding) rather than UTF-8.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::collections::HString;
///
/// // Create from UTF-8 (converts to MacRoman)
/// let mut s = HString::from_utf8("Hello, World!");
///
/// // Append more text
/// s.push_str(" More text");
///
/// // Convert to Pascal string for Toolbox APIs
/// let mut buf = [0u8; 256];
/// let pascal = s.to_pascal(&mut buf);
/// ```
pub struct HString {
    raw: RawHandle,
    len: Cell<usize>,
}

/// Default initial capacity for HString.
const DEFAULT_CAPACITY: usize = 16;

impl HString {
    /// Create a new empty HString with default capacity.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new`](Self::try_new) for a fallible version.
    #[inline]
    pub fn new() -> Self {
        Self::try_new().expect("HString::new: allocation failed")
    }

    /// Try to create a new empty HString with default capacity.
    ///
    /// Returns `Err` if memory allocation fails.
    #[inline]
    pub fn try_new() -> Result<Self, HandleError> {
        Self::try_with_capacity(DEFAULT_CAPACITY)
    }

    /// Create a new empty HString with the given capacity.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_with_capacity`](Self::try_with_capacity) for a fallible version.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self::try_with_capacity(capacity).expect("HString::with_capacity: allocation failed")
    }

    /// Try to create a new empty HString with the given capacity.
    ///
    /// Returns `Err` if memory allocation fails.
    #[inline]
    pub fn try_with_capacity(capacity: usize) -> Result<Self, HandleError> {
        let raw = RawHandle::try_new_clear(capacity)?;
        Ok(HString {
            raw,
            len: Cell::new(0),
        })
    }

    /// Create an HString from MacRoman-encoded bytes.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_from_macroman`](Self::try_from_macroman) for a fallible version.
    #[inline]
    pub fn from_macroman(bytes: &[u8]) -> Self {
        Self::try_from_macroman(bytes).expect("HString::from_macroman: allocation failed")
    }

    /// Try to create an HString from MacRoman-encoded bytes.
    ///
    /// Returns `Err` if memory allocation fails.
    #[inline]
    pub fn try_from_macroman(bytes: &[u8]) -> Result<Self, HandleError> {
        let mut s = Self::try_with_capacity(bytes.len().max(DEFAULT_CAPACITY))?;
        s.push_macroman(bytes);
        Ok(s)
    }

    /// Create an HString from a UTF-8 string.
    ///
    /// Characters that cannot be represented in MacRoman are replaced with '?'.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_from_utf8`](Self::try_from_utf8) for a fallible version.
    #[inline]
    pub fn from_utf8(s: &str) -> Self {
        Self::try_from_utf8(s).expect("HString::from_utf8: allocation failed")
    }

    /// Try to create an HString from a UTF-8 string.
    ///
    /// Characters that cannot be represented in MacRoman are replaced with '?'.
    /// Returns `Err` if memory allocation fails.
    #[inline]
    pub fn try_from_utf8(s: &str) -> Result<Self, HandleError> {
        // Each UTF-8 char becomes at most 1 MacRoman byte
        let mut hs = Self::try_with_capacity(s.len().max(DEFAULT_CAPACITY))?;
        hs.push_str(s);
        Ok(hs)
    }

    /// Create an HString from a Pascal string.
    ///
    /// Pascal strings have the length in the first byte, followed by the characters.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_from_pascal`](Self::try_from_pascal) for a fallible version.
    #[inline]
    pub fn from_pascal(pascal: &[u8]) -> Self {
        Self::try_from_pascal(pascal).expect("HString::from_pascal: allocation failed")
    }

    /// Try to create an HString from a Pascal string.
    ///
    /// Pascal strings have the length in the first byte, followed by the characters.
    /// Returns `Err` if memory allocation fails.
    #[inline]
    pub fn try_from_pascal(pascal: &[u8]) -> Result<Self, HandleError> {
        let len = pascal.first().copied().unwrap_or(0) as usize;
        let bytes = pascal.get(1..=len).unwrap_or(&[]);
        Self::try_from_macroman(bytes)
    }

    /// Returns the length of the string in bytes (MacRoman characters).
    #[inline]
    pub fn len(&self) -> usize {
        self.len.get()
    }

    /// Returns true if the string is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    /// Returns the current capacity in bytes.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.raw.size()
    }

    /// Lock the handle and return an immutable reference to its contents.
    #[inline]
    pub fn lock(&self) -> HStringRef<'_> {
        let ptr = self.raw.lock();
        HStringRef {
            string: self,
            ptr: ptr as *const u8,
        }
    }

    /// Lock the handle and return a mutable reference to its contents.
    #[inline]
    pub fn lock_mut(&mut self) -> HStringRefMut<'_> {
        let ptr = self.raw.lock();
        HStringRefMut {
            string: self,
            ptr: ptr as *mut u8,
        }
    }

    /// Move the handle high in the heap, then lock it for immutable access.
    #[inline]
    pub fn lock_high(&self) -> HStringRef<'_> {
        let ptr = self.raw.lock_high();
        HStringRef {
            string: self,
            ptr: ptr as *const u8,
        }
    }

    /// Move the handle high in the heap, then lock it for mutable access.
    #[inline]
    pub fn lock_high_mut(&mut self) -> HStringRefMut<'_> {
        let ptr = self.raw.lock_high();
        HStringRefMut {
            string: self,
            ptr: ptr as *mut u8,
        }
    }

    /// Move the handle high in the heap without locking.
    #[inline]
    pub fn move_high(&self) {
        self.raw.move_high();
    }

    /// Apply a function to the string contents while locked.
    #[inline]
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&[u8]) -> R,
    {
        let guard = self.lock();
        f(guard.as_bytes())
    }

    /// Apply a mutating function to the string contents while locked.
    #[inline]
    pub fn with_mut<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut HStringRefMut<'_>) -> R,
    {
        let mut guard = self.lock_mut();
        f(&mut guard)
    }

    /// Push a single MacRoman byte.
    #[inline]
    pub fn push_macroman_byte(&mut self, byte: u8) {
        let len = self.len.get();
        if len >= self.capacity() {
            self.grow().expect("HString::push_macroman_byte: allocation failed");
        }

        let ptr = self.raw.lock();
        unsafe {
            ptr::write((ptr as *mut u8).add(len), byte);
        }
        self.raw.unlock();
        self.len.set(len + 1);
    }

    /// Push MacRoman-encoded bytes.
    #[inline]
    pub fn push_macroman(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }

        self.reserve(bytes.len()).expect("HString::push_macroman: allocation failed");

        let len = self.len.get();
        let ptr = self.raw.lock();
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), (ptr as *mut u8).add(len), bytes.len());
        }
        self.raw.unlock();
        self.len.set(len + bytes.len());
    }

    /// Push a UTF-8 string, converting to MacRoman.
    ///
    /// Characters that cannot be represented in MacRoman are replaced with '?'.
    #[inline]
    pub fn push_str(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }

        // Reserve space (each UTF-8 char becomes at most 1 MacRoman byte)
        self.reserve(s.len()).expect("HString::push_str: allocation failed");

        let ptr = self.raw.lock();
        let mut pos = self.len.get();
        for c in s.chars() {
            let byte = char_to_macroman(c).unwrap_or(b'?');
            unsafe {
                ptr::write((ptr as *mut u8).add(pos), byte);
            }
            pos += 1;
        }
        self.raw.unlock();
        self.len.set(pos);
    }

    /// Push a single Unicode character, converting to MacRoman.
    ///
    /// Characters that cannot be represented in MacRoman are replaced with '?'.
    #[inline]
    pub fn push_char(&mut self, c: char) {
        let byte = char_to_macroman(c).unwrap_or(b'?');
        self.push_macroman_byte(byte);
    }

    /// Try to push a UTF-8 string, returning an error if any character
    /// cannot be represented in MacRoman.
    pub fn try_push_str(&mut self, s: &str) -> Result<(), HandleError> {
        if s.is_empty() {
            return Ok(());
        }

        // First pass: validate all characters can be converted
        for c in s.chars() {
            if char_to_macroman(c).is_none() {
                return Err(HandleError::InvalidParameter);
            }
        }

        // Second pass: actually push
        self.push_str(s);
        Ok(())
    }

    /// Clear the string.
    #[inline]
    pub fn clear(&mut self) {
        self.len.set(0);
    }

    /// Reserve capacity for at least `additional` more bytes.
    #[inline]
    pub fn reserve(&mut self, additional: usize) -> Result<(), HandleError> {
        let len = self.len.get();
        let required = len.checked_add(additional).ok_or(HandleError::OutOfMemory)?;
        if required <= self.capacity() {
            return Ok(());
        }

        let new_cap = required.max(self.capacity() * 2);
        self.raw.resize(new_cap)
    }

    /// Shrink capacity to fit the current length.
    #[inline]
    pub fn shrink_to_fit(&mut self) -> Result<(), HandleError> {
        let len = self.len.get();
        if len < self.capacity() {
            self.raw.resize(len)?;
        }
        Ok(())
    }

    /// Grow the string's capacity (double it).
    #[inline]
    fn grow(&mut self) -> Result<(), HandleError> {
        let new_cap = if self.capacity() == 0 {
            DEFAULT_CAPACITY
        } else {
            self.capacity().checked_mul(2).ok_or(HandleError::OutOfMemory)?
        };
        self.raw.resize(new_cap)
    }

    /// Write the string as a Pascal string to the provided buffer.
    ///
    /// Pascal strings have the length in the first byte (max 255), followed by
    /// the characters. Returns the slice of the buffer that was written.
    #[inline]
    pub fn to_pascal<'a>(&self, buf: &'a mut [u8; 256]) -> &'a [u8] {
        let guard = self.lock();
        let len = guard.len().min(255);
        buf[0] = len as u8;
        buf[1..=len].copy_from_slice(&guard.as_bytes()[..len]);
        &buf[..=len]
    }

    /// Iterate over the characters as Unicode.
    #[inline]
    pub fn chars(&self) -> HStringChars<'_> {
        HStringChars {
            guard: self.lock(),
            pos: 0,
        }
    }
}

impl Drop for HString {
    #[inline]
    fn drop(&mut self) {
        // No element destructors needed - just bytes
        // RawHandle::drop will dispose the handle
    }
}

unsafe impl Send for HString {}

// ============================================================================
// HStringRef - Immutable locked access
// ============================================================================

/// An immutable reference to locked HString data.
pub struct HStringRef<'a> {
    string: &'a HString,
    ptr: *const u8,
}

impl<'a> HStringRef<'a> {
    /// Returns the length of the string in bytes.
    #[inline]
    pub fn len(&self) -> usize {
        self.string.len.get()
    }

    /// Returns true if the string is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.string.len.get() == 0
    }

    /// Get the MacRoman bytes as a slice.
    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        let len = self.string.len.get();
        if len == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.ptr, len) }
        }
    }

    /// Iterate over the characters as Unicode.
    #[inline]
    pub fn chars(&self) -> MacRomanChars<'_> {
        MacRomanChars::new(self.as_bytes())
    }
}

impl Deref for HStringRef<'_> {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl Drop for HStringRef<'_> {
    #[inline]
    fn drop(&mut self) {
        self.string.raw.unlock();
    }
}

// ============================================================================
// HStringRefMut - Mutable locked access
// ============================================================================

/// A mutable reference to locked HString data.
pub struct HStringRefMut<'a> {
    string: &'a mut HString,
    ptr: *mut u8,
}

impl<'a> HStringRefMut<'a> {
    /// Returns the length of the string in bytes.
    #[inline]
    pub fn len(&self) -> usize {
        self.string.len.get()
    }

    /// Returns true if the string is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.string.len.get() == 0
    }

    /// Returns the current capacity in bytes.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.string.capacity()
    }

    /// Get the MacRoman bytes as a slice.
    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        let len = self.string.len.get();
        if len == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.ptr, len) }
        }
    }

    /// Get the MacRoman bytes as a mutable slice.
    #[inline]
    pub fn as_bytes_mut(&mut self) -> &mut [u8] {
        let len = self.string.len.get();
        if len == 0 {
            &mut []
        } else {
            unsafe { core::slice::from_raw_parts_mut(self.ptr, len) }
        }
    }

    /// Push a single MacRoman byte.
    ///
    /// May temporarily unlock to resize if at capacity.
    #[inline]
    pub fn push_macroman_byte(&mut self, byte: u8) {
        let len = self.string.len.get();
        if len >= self.string.capacity() {
            self.string.raw.unlock();
            self.string.grow().expect("HStringRefMut::push_macroman_byte: allocation failed");
            self.ptr = self.string.raw.lock() as *mut u8;
        }

        unsafe {
            ptr::write(self.ptr.add(len), byte);
        }
        self.string.len.set(len + 1);
    }

    /// Push MacRoman-encoded bytes.
    ///
    /// May temporarily unlock to resize if needed.
    #[inline]
    pub fn push_macroman(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }

        let len = self.string.len.get();
        let required = len + bytes.len();
        if required > self.string.capacity() {
            self.string.raw.unlock();
            self.string.reserve(bytes.len()).expect("HStringRefMut::push_macroman: allocation failed");
            self.ptr = self.string.raw.lock() as *mut u8;
        }

        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), self.ptr.add(len), bytes.len());
        }
        self.string.len.set(len + bytes.len());
    }

    /// Push a UTF-8 string, converting to MacRoman.
    ///
    /// Characters that cannot be represented in MacRoman are replaced with '?'.
    /// May temporarily unlock to resize if needed.
    #[inline]
    pub fn push_str(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }

        let len = self.string.len.get();
        let char_count = s.chars().count();
        let required = len + char_count;
        if required > self.string.capacity() {
            self.string.raw.unlock();
            self.string.reserve(char_count).expect("HStringRefMut::push_str: allocation failed");
            self.ptr = self.string.raw.lock() as *mut u8;
        }

        let mut pos = len;
        for c in s.chars() {
            let byte = char_to_macroman(c).unwrap_or(b'?');
            unsafe {
                ptr::write(self.ptr.add(pos), byte);
            }
            pos += 1;
        }
        self.string.len.set(pos);
    }

    /// Push a single Unicode character, converting to MacRoman.
    #[inline]
    pub fn push_char(&mut self, c: char) {
        let byte = char_to_macroman(c).unwrap_or(b'?');
        self.push_macroman_byte(byte);
    }

    /// Clear the string.
    #[inline]
    pub fn clear(&mut self) {
        self.string.len.set(0);
    }

    /// Truncate the string to the given length.
    #[inline]
    pub fn truncate(&mut self, new_len: usize) {
        let len = self.string.len.get();
        if new_len < len {
            self.string.len.set(new_len);
        }
    }

    /// Iterate over the characters as Unicode.
    #[inline]
    pub fn chars(&self) -> MacRomanChars<'_> {
        MacRomanChars::new(self.as_bytes())
    }
}

impl Deref for HStringRefMut<'_> {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl Drop for HStringRefMut<'_> {
    #[inline]
    fn drop(&mut self) {
        self.string.raw.unlock();
    }
}

// ============================================================================
// Iterators
// ============================================================================

/// Iterator over HString characters as Unicode.
///
/// This locks the string for the duration of iteration.
pub struct HStringChars<'a> {
    guard: HStringRef<'a>,
    pos: usize,
}

impl Iterator for HStringChars<'_> {
    type Item = char;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let len = self.guard.len();
        if self.pos < len {
            let byte = unsafe { *self.guard.ptr.add(self.pos) };
            self.pos += 1;
            Some(macroman_to_char(byte))
        } else {
            None
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.guard.len() - self.pos;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for HStringChars<'_> {}
