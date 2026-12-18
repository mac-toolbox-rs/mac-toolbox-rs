//! Handle-based MacRoman string without length limit.
//!
//! `MacString` stores MacRoman-encoded text in relocatable memory. Unlike
//! [`StringHandle`], it has no 255-character limit and no length byte prefix,
//! making it suitable for longer text content like TextEdit fields.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::m;
//! use mac_toolbox::collections::MacString;
//!
//! // From compile-time MacRoman bytes
//! let s = MacString::from_macroman(m!("Hello with éxtended chars!"));
//!
//! // From runtime UTF-8 (lossy conversion)
//! let s = MacString::from_utf8_lossy("Dynamic text");
//!
//! // Use with TextEdit
//! editor.set_text_string(&s);
//! ```

use core::cell::Cell;
use core::ops::Deref;
use core::ptr;

use crate::handle::{HandleError, RawHandle};
use crate::strings::{mstr, pstr};

#[cfg(feature = "utf8")]
use crate::encoding::{char_to_macroman, macroman_to_char};

/// Default initial capacity for MacString.
const DEFAULT_CAPACITY: usize = 64;

/// A MacRoman string stored in a relocatable handle.
///
/// Unlike [`StringHandle`](crate::collections::StringHandle), this type has no
/// 255-character limit and no length byte prefix. It is suitable for longer
/// text content like TextEdit fields (which support up to ~32KB).
///
/// # Memory Layout
///
/// The handle data is stored as raw MacRoman bytes:
/// ```text
/// [byte_0] [byte_1] ... [byte_{len-1}]
/// ```
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::m;
/// use mac_toolbox::collections::MacString;
///
/// // From compile-time MacRoman bytes (preferred for static content)
/// let s = MacString::from_macroman(m!("Welcome to the Rich Text Editor!"));
///
/// // Build incrementally
/// let mut s = MacString::new();
/// s.extend_from_slice(m!("Part 1: "));
/// s.extend_from_slice(m!("Part 2 with ümlauts"));
///
/// // Use with TextEdit
/// editor.set_text_string(&s);
/// ```
pub struct MacString {
    raw: RawHandle,
    /// Length stored in a Cell to allow mutation through shared references
    /// (needed for guards to modify length while holding &MacString)
    len: Cell<usize>,
}

impl MacString {
    /// Create a new empty MacString with default capacity.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new`](Self::try_new) for a fallible version.
    #[inline]
    pub fn new() -> Self {
        Self::try_new().expect("MacString::new: allocation failed")
    }

    /// Try to create a new empty MacString with default capacity.
    #[inline]
    pub fn try_new() -> Result<Self, HandleError> {
        Self::try_with_capacity(DEFAULT_CAPACITY)
    }

    /// Create a new empty MacString with the given capacity.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self::try_with_capacity(capacity).expect("MacString::with_capacity: allocation failed")
    }

    /// Try to create a new empty MacString with the given capacity.
    #[inline]
    pub fn try_with_capacity(capacity: usize) -> Result<Self, HandleError> {
        let raw = RawHandle::try_new_clear(capacity)?;
        Ok(MacString {
            raw,
            len: Cell::new(0),
        })
    }

    /// Create a MacString from an mstr.
    ///
    /// Use with the `m!` macro (`mac_toolbox_core::m`) for compile-time UTF-8 to MacRoman conversion:
    ///
    /// ```rust,ignore
    /// use mac_toolbox::m;
    /// use mac_toolbox::collections::MacString;
    ///
    /// let s = MacString::from_mstr(m!("Hello with éxtended chars!"));
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn from_mstr(s: &mstr) -> Self {
        Self::try_from_mstr(s).expect("MacString::from_mstr: allocation failed")
    }

    /// Try to create a MacString from an mstr.
    #[inline]
    pub fn try_from_mstr(s: &mstr) -> Result<Self, HandleError> {
        Self::try_from_macroman(s.as_bytes())
    }

    /// Create a MacString from MacRoman-encoded bytes.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn from_macroman(bytes: &[u8]) -> Self {
        Self::try_from_macroman(bytes).expect("MacString::from_macroman: allocation failed")
    }

    /// Try to create a MacString from MacRoman-encoded bytes.
    #[inline]
    pub fn try_from_macroman(bytes: &[u8]) -> Result<Self, HandleError> {
        let s = Self::try_with_capacity(bytes.len().max(DEFAULT_CAPACITY))?;

        if !bytes.is_empty() {
            let ptr = s.raw.lock();
            unsafe {
                ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
            }
            s.raw.unlock();
            s.len.set(bytes.len());
        }

        Ok(s)
    }

    /// Create a MacString from a Pascal string.
    ///
    /// ```rust,ignore
    /// use mac_toolbox::p;
    /// use mac_toolbox::collections::MacString;
    ///
    /// let s = MacString::from_pstr(p!("Hello!"));
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn from_pstr(s: &pstr) -> Self {
        Self::try_from_pstr(s).expect("MacString::from_pstr: allocation failed")
    }

    /// Try to create a MacString from a Pascal string.
    #[inline]
    pub fn try_from_pstr(s: &pstr) -> Result<Self, HandleError> {
        Self::try_from_macroman(s.as_bytes())
    }

    /// Create a MacString from a UTF-8 string (lossy conversion).
    ///
    /// Characters that cannot be represented in MacRoman are replaced with '?'.
    ///
    /// ```rust,ignore
    /// use mac_toolbox::collections::MacString;
    ///
    /// let s = MacString::from_utf8_lossy("Café with emoji 🎉 becomes Caf? with ?");
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn from_utf8_lossy(s: &str) -> Self {
        Self::try_from_utf8_lossy(s).expect("MacString::from_utf8_lossy: allocation failed")
    }

    /// Try to create a MacString from a UTF-8 string (lossy conversion).
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn try_from_utf8_lossy(s: &str) -> Result<Self, HandleError> {
        let char_count = s.chars().count();
        let string = Self::try_with_capacity(char_count.max(DEFAULT_CAPACITY))?;

        if char_count > 0 {
            let ptr = string.raw.lock();
            unsafe {
                let base = ptr as *mut u8;
                let mut pos = 0;
                for c in s.chars() {
                    let byte = char_to_macroman(c).unwrap_or(b'?');
                    ptr::write(base.add(pos), byte);
                    pos += 1;
                }
            }
            string.raw.unlock();
            string.len.set(char_count);
        }

        Ok(string)
    }

    /// Try to create a MacString from a UTF-8 string (strict conversion).
    ///
    /// Returns `None` if any character cannot be represented in MacRoman.
    #[cfg(feature = "utf8")]
    pub fn from_utf8(s: &str) -> Option<Self> {
        // Validate all characters first
        for c in s.chars() {
            if char_to_macroman(c).is_none() {
                return None;
            }
        }

        Self::try_from_utf8_lossy(s).ok()
    }

    /// Returns the length of the string in bytes.
    #[inline]
    pub fn len(&self) -> usize {
        self.len.get()
    }

    /// Returns true if the string is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    /// Returns the current capacity (bytes that fit without reallocation).
    #[inline]
    pub fn capacity(&self) -> usize {
        self.raw.size()
    }

    /// Lock the handle and return an immutable reference to its contents.
    ///
    /// The handle is automatically unlocked when the guard is dropped.
    #[inline]
    pub fn lock(&self) -> MacStringRef<'_> {
        let ptr = self.raw.lock();
        MacStringRef {
            string: self,
            ptr: ptr as *const u8,
        }
    }

    /// Lock the handle and return a mutable reference to its contents.
    ///
    /// The handle is automatically unlocked when the guard is dropped.
    #[inline]
    pub fn lock_mut(&mut self) -> MacStringRefMut<'_> {
        let ptr = self.raw.lock();
        MacStringRefMut {
            string: self,
            ptr: ptr as *mut u8,
        }
    }

    /// Move the handle high in the heap, then lock for immutable access.
    #[inline]
    pub fn lock_high(&self) -> MacStringRef<'_> {
        let ptr = self.raw.lock_high();
        MacStringRef {
            string: self,
            ptr: ptr as *const u8,
        }
    }

    /// Move the handle high in the heap, then lock for mutable access.
    #[inline]
    pub fn lock_high_mut(&mut self) -> MacStringRefMut<'_> {
        let ptr = self.raw.lock_high();
        MacStringRefMut {
            string: self,
            ptr: ptr as *mut u8,
        }
    }

    /// Clear the string.
    #[inline]
    pub fn clear(&mut self) {
        self.len.set(0);
    }

    /// Push a MacRoman byte to the string.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn push(&mut self, byte: u8) {
        if let Err(e) = self.try_push(byte) {
            panic!("MacString::push failed: {e:?}");
        }
    }

    /// Try to push a MacRoman byte to the string.
    #[inline]
    pub fn try_push(&mut self, byte: u8) -> Result<(), HandleError> {
        let len = self.len.get();
        if len >= self.capacity() {
            self.grow()?;
        }

        let ptr = self.raw.lock();
        unsafe {
            ptr::write((ptr as *mut u8).add(len), byte);
        }
        self.raw.unlock();
        self.len.set(len + 1);
        Ok(())
    }

    /// Push a Unicode character, converting to MacRoman.
    ///
    /// Returns `false` if the character cannot be represented in MacRoman.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn push_char(&mut self, c: char) -> bool {
        match char_to_macroman(c) {
            Some(byte) => {
                self.push(byte);
                true
            }
            None => false,
        }
    }

    /// Try to push a Unicode character, converting to MacRoman.
    ///
    /// Returns `Ok(true)` if the character was added, `Ok(false)` if it
    /// cannot be represented, or `Err` on allocation failure.
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn try_push_char(&mut self, c: char) -> Result<bool, HandleError> {
        match char_to_macroman(c) {
            Some(byte) => {
                self.try_push(byte)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Extend the string with MacRoman bytes.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn extend_from_slice(&mut self, bytes: &[u8]) {
        self.try_extend_from_slice(bytes)
            .expect("MacString::extend_from_slice: allocation failed")
    }

    /// Try to extend the string with MacRoman bytes.
    #[inline]
    pub fn try_extend_from_slice(&mut self, bytes: &[u8]) -> Result<(), HandleError> {
        if bytes.is_empty() {
            return Ok(());
        }

        self.reserve(bytes.len())?;

        let len = self.len.get();
        let ptr = self.raw.lock();
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), (ptr as *mut u8).add(len), bytes.len());
        }
        self.raw.unlock();
        self.len.set(len + bytes.len());
        Ok(())
    }

    /// Reserve capacity for at least `additional` more bytes.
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
        self.raw.resize(new_cap)
    }

    /// Shrink capacity to fit the current length.
    #[inline]
    pub fn shrink_to_fit(&mut self) -> Result<(), HandleError> {
        let len = self.len.get();
        if len < self.capacity() && len > 0 {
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
            self.capacity()
                .checked_mul(2)
                .ok_or(HandleError::OutOfMemory)?
        };
        self.raw.resize(new_cap)
    }

    /// Apply a function to the string contents while locked.
    #[inline]
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&mstr) -> R,
    {
        let guard = self.lock();
        f(&*guard)
    }

    /// Apply a mutating function to the string contents while locked.
    #[inline]
    pub fn with_mut<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut mstr) -> R,
    {
        let mut guard = self.lock_mut();
        f(&mut *guard)
    }
}

impl Default for MacString {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for MacString {
    #[inline]
    fn drop(&mut self) {
        // RawHandle::drop will dispose the handle
    }
}

impl !Send for MacString {} // nor Sync: the Memory Manager is the main thread's (crate::main_thread)

// ============================================================================
// MacStringRef - Immutable locked access
// ============================================================================

/// An immutable reference to locked MacString data.
///
/// Derefs to `&[u8]` for easy access to the MacRoman bytes.
pub struct MacStringRef<'a> {
    string: &'a MacString,
    ptr: *const u8,
}

impl<'a> MacStringRef<'a> {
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

    /// Returns a pointer to the data.
    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr
    }

    /// Returns the contents as a byte slice.
    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        let len = self.string.len.get();
        if len == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.ptr, len) }
        }
    }
}

impl Deref for MacStringRef<'_> {
    type Target = mstr;

    #[inline]
    fn deref(&self) -> &mstr {
        mstr::from_bytes(self.as_slice())
    }
}

impl Drop for MacStringRef<'_> {
    #[inline]
    fn drop(&mut self) {
        self.string.raw.unlock();
    }
}

// ============================================================================
// MacStringRefMut - Mutable locked access
// ============================================================================

/// A mutable reference to locked MacString data.
pub struct MacStringRefMut<'a> {
    string: &'a mut MacString,
    ptr: *mut u8,
}

impl<'a> MacStringRefMut<'a> {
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

    /// Returns the current capacity.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.string.capacity()
    }

    /// Returns a pointer to the data.
    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr
    }

    /// Returns a mutable pointer to the data.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr
    }

    /// Returns the contents as a byte slice.
    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        let len = self.string.len.get();
        if len == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.ptr, len) }
        }
    }

    /// Returns the contents as a mutable byte slice.
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        let len = self.string.len.get();
        if len == 0 {
            &mut []
        } else {
            unsafe { core::slice::from_raw_parts_mut(self.ptr, len) }
        }
    }

    /// Clear the string.
    #[inline]
    pub fn clear(&mut self) {
        self.string.len.set(0);
    }

    /// Push a MacRoman byte to the string.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn push(&mut self, byte: u8) {
        if let Err(e) = self.try_push(byte) {
            panic!("MacStringRefMut::push failed: {e:?}");
        }
    }

    /// Try to push a MacRoman byte to the string.
    #[inline]
    pub fn try_push(&mut self, byte: u8) -> Result<(), HandleError> {
        let len = self.string.len.get();
        if len >= self.string.capacity() {
            // Unlock, grow, re-lock and update the pointer even when the grow fails (the guard keeps using it).
            self.string.raw.unlock();
            let grown = self.string.grow();
            self.ptr = self.string.raw.lock() as *mut u8; grown?; // one line, so later panic locations keep their line numbers
        }

        unsafe {
            ptr::write(self.ptr.add(len), byte);
        }
        self.string.len.set(len + 1);
        Ok(())
    }

    /// Push a Unicode character, converting to MacRoman.
    ///
    /// Returns `false` if the character cannot be represented.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn push_char(&mut self, c: char) -> bool {
        match char_to_macroman(c) {
            Some(byte) => {
                self.push(byte);
                true
            }
            None => false,
        }
    }

    /// Truncate the string to the given length.
    ///
    /// If `new_len` is greater than or equal to the current length, this is a no-op.
    #[inline]
    pub fn truncate(&mut self, new_len: usize) {
        let len = self.string.len.get();
        if new_len < len {
            self.string.len.set(new_len);
        }
    }
}

impl Deref for MacStringRefMut<'_> {
    type Target = mstr;

    #[inline]
    fn deref(&self) -> &mstr {
        mstr::from_bytes(self.as_slice())
    }
}

impl core::ops::DerefMut for MacStringRefMut<'_> {
    #[inline]
    fn deref_mut(&mut self) -> &mut mstr {
        mstr::from_bytes_mut(self.as_mut_slice())
    }
}

impl Drop for MacStringRefMut<'_> {
    #[inline]
    fn drop(&mut self) {
        self.string.raw.unlock();
    }
}

// ============================================================================
// Iterators
// ============================================================================

/// Iterator over MacString characters as Unicode.
///
/// This locks the string for the duration of iteration.
#[cfg(feature = "utf8")]
pub struct MacStringChars<'a> {
    guard: MacStringRef<'a>,
    pos: usize,
}

#[cfg(feature = "utf8")]
impl<'a> MacStringChars<'a> {
    /// Create a new iterator over the string's characters.
    pub fn new(string: &'a MacString) -> Self {
        Self {
            guard: string.lock(),
            pos: 0,
        }
    }
}

#[cfg(feature = "utf8")]
impl Iterator for MacStringChars<'_> {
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

#[cfg(feature = "utf8")]
impl ExactSizeIterator for MacStringChars<'_> {}

// ============================================================================
// Toolbox interop (see the crate's docs): `&str` and bytes in, `String` out.
// ============================================================================

// In a module of their own: an `impl` written straight in this module would
// come before the impls that macros and derives make in the order the
// compiler numbers them, and change their symbols in every program (a no_std
// program's binary must not change).
mod interop_impls {
    use super::*;

    impl TryFrom<&str> for MacString {
        type Error = crate::strings::TextError;

        /// The text in Mac OS Roman, all or nothing: the error names the first
        /// character Mac OS Roman lacks. Any length.
        ///
        /// # Panics
        ///
        /// Panics if memory allocation fails (as [`MacString::from_macroman`]).
        #[inline]
        fn try_from(text: &str) -> Result<Self, Self::Error> {
            let len = crate::strings::macroman_len(text)?;
            let mut string = Self::with_capacity(len.max(DEFAULT_CAPACITY));
            {
                let mut bytes = string.lock_mut();
                for ch in text.chars() {
                    bytes.push(crate::strings::macroman_byte(ch).unwrap_or(b'?'));
                }
            }
            Ok(string)
        }
    }

    impl From<&[u8]> for MacString {
        /// Mac OS Roman bytes, as they are ([`MacString::from_macroman`]).
        #[inline]
        fn from(bytes: &[u8]) -> Self {
            Self::from_macroman(bytes)
        }
    }

    #[cfg(feature = "std")]
    impl From<&MacString> for std::string::String {
        /// The text in UTF-8 (every Mac OS Roman byte is a character).
        #[inline]
        fn from(string: &MacString) -> Self {
            crate::strings::from_macroman(string.lock().as_slice())
        }
    }
}
