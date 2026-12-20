//! Handle-based Pascal string with MacRoman encoding.
//!
//! `StringHandle` stores Pascal strings in relocatable memory using MacRoman encoding,
//! the native character encoding for Classic Mac OS. It stores data in Pascal format
//! (length byte followed by characters) for direct FFI compatibility with Mac OS.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::collections::StringHandle;
//! use mac_toolbox::p;
//!
//! // Create from a Pascal string literal
//! let s = StringHandle::from_pstr(p!("Hello, World!"));
//!
//! // Lend it as &pstr to a closure (or lock it: `s.lock()` takes `&mut`)
//! s.with(|text| unsafe { SetWTitle(window, text.as_ptr()) });
//! ```

use core::ops::Deref;
use core::ptr;

use crate::handle::{HandleError, Hold, RawHandle};
use crate::strings::pstr;

#[cfg(feature = "utf8")]
use crate::encoding::{char_to_macroman, macroman_to_char};

/// A Pascal string stored in a relocatable handle.
///
/// `StringHandle` stores text in Pascal format: a length byte followed by
/// MacRoman-encoded character bytes. Maximum length is 255 characters.
///
/// This type is FFI-compatible with Mac OS `StringHandle` type.
///
/// # Memory Layout
///
/// The handle data is stored as:
/// ```text
/// [len: u8] [char_0] [char_1] ... [char_{len-1}]
/// ```
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::collections::StringHandle;
/// use mac_toolbox::p;
///
/// let mut s = StringHandle::from_pstr(p!("Hello"));
/// let guard = s.lock();
/// assert_eq!(guard.len(), 5);
/// ```
pub struct StringHandle {
    raw: RawHandle,
}

/// Maximum string length (255 characters).
pub const MAX_LEN: usize = 255;

/// Default initial capacity for StringHandle (includes length byte).
const DEFAULT_CAPACITY: usize = 17; // 1 length byte + 16 chars

impl StringHandle {
    /// Create a new empty StringHandle.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn new() -> Self {
        Self::try_new().expect("StringHandle::new: allocation failed")
    }

    /// Try to create a new empty StringHandle.
    #[inline]
    pub fn try_new() -> Result<Self, HandleError> {
        Self::try_with_capacity(DEFAULT_CAPACITY)
    }

    /// Try to create a new StringHandle with the given capacity.
    ///
    /// The capacity includes the length byte, so `capacity` of 256 allows
    /// for 255 characters.
    #[inline]
    pub fn try_with_capacity(capacity: usize) -> Result<Self, HandleError> {
        let cap = capacity.clamp(1, 256); // the length byte, then up to 255 characters
        let raw = RawHandle::try_new_clear(cap)?;
        // Length byte is already 0 from try_new_clear
        Ok(StringHandle { raw })
    }

    /// Create a StringHandle from a `&pstr`.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn from_pstr(s: &pstr) -> Self {
        Self::try_from_pstr(s).expect("StringHandle::from_pstr: allocation failed")
    }

    /// Try to create a StringHandle from a `&pstr`.
    #[inline]
    pub fn try_from_pstr(s: &pstr) -> Result<Self, HandleError> {
        let len = s.len();
        let handle = Self::try_with_capacity(len + 1)?;

        // Nothing moves the block between reading its address and the copy.
        unsafe {
            // Copy the entire Pascal string (length byte + chars)
            ptr::copy_nonoverlapping(s.as_raw_bytes().as_ptr(), handle.data(), len + 1);
        }

        Ok(handle)
    }

    /// Create a StringHandle from MacRoman-encoded bytes.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails or if bytes exceed 255.
    #[inline]
    pub fn from_macroman(bytes: &[u8]) -> Self {
        Self::try_from_macroman(bytes).expect("StringHandle::from_macroman: allocation failed")
    }

    /// Try to create a StringHandle from MacRoman-encoded bytes.
    ///
    /// Returns `Err` if bytes exceed 255 or allocation fails.
    #[inline]
    pub fn try_from_macroman(bytes: &[u8]) -> Result<Self, HandleError> {
        if bytes.len() > MAX_LEN {
            return Err(HandleError::InvalidParameter);
        }

        let handle = Self::try_with_capacity(bytes.len() + 1)?;

        // Nothing moves the block between reading its address and the copy.
        unsafe {
            let ptr = handle.data();
            // Write length byte
            ptr::write(ptr, bytes.len() as u8);
            // Write character bytes
            if !bytes.is_empty() {
                ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.add(1), bytes.len());
            }
        }

        Ok(handle)
    }

    /// Create a StringHandle from a UTF-8 string.
    ///
    /// Characters that cannot be represented in MacRoman are replaced with '?'.
    /// String is truncated to 255 characters if too long.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn from_utf8_lossy(s: &str) -> Self {
        Self::try_from_utf8_lossy(s).expect("StringHandle::from_utf8_lossy: allocation failed")
    }

    /// Try to create a StringHandle from a UTF-8 string (lossy).
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn try_from_utf8_lossy(s: &str) -> Result<Self, HandleError> {
        let char_count = s.chars().count().min(MAX_LEN);
        let handle = Self::try_with_capacity(char_count + 1)?;

        // Nothing in the loop calls the Memory Manager (the encoding is a
        // table lookup), so the block stays where it is without a lock.
        unsafe {
            let base = handle.data();
            let mut pos = 1usize;
            for c in s.chars().take(MAX_LEN) {
                let byte = char_to_macroman(c).unwrap_or(b'?');
                ptr::write(base.add(pos), byte);
                pos += 1;
            }
            // Write length byte
            ptr::write(base, (pos - 1) as u8);
        }

        Ok(handle)
    }

    /// Try to create a StringHandle from a UTF-8 string (strict).
    ///
    /// Returns `None` if any character cannot be represented in MacRoman
    /// or if the string exceeds 255 characters.
    #[cfg(feature = "utf8")]
    pub fn from_utf8(s: &str) -> Option<Self> {
        let char_count = s.chars().count();
        if char_count > MAX_LEN {
            return None;
        }

        // Validate all characters first
        for c in s.chars() {
            if char_to_macroman(c).is_none() {
                return None;
            }
        }

        Self::try_from_utf8_lossy(s).ok()
    }

    /// The block's start now, unlocked: valid only until the next call that
    /// can move memory (only a Memory Manager call moves a block).
    #[inline]
    fn data(&self) -> *mut u8 {
        unsafe { self.raw.master_ptr() }
    }

    /// Returns the length of the string in characters.
    #[inline]
    pub fn len(&self) -> usize {
        unsafe { *self.data() as usize }
    }

    /// Returns true if the string is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the raw handle for FFI.
    ///
    /// The returned handle points to Pascal string data (length byte + chars).
    #[inline]
    pub fn as_raw(&self) -> crate::sys::Handle {
        self.raw.as_raw()
    }

    /// Locks the block (moving it high first when `high`).
    #[inline]
    fn hold(&mut self, high: bool) -> (Hold, *mut u8) {
        // Safety: the handle is valid and never purgeable, and `&mut self`
        // (which the guard keeps) keeps every other use of it away.
        unsafe { Hold::take(self.raw.as_raw(), high) }
    }

    /// Locks the block where it is and gives a guard that derefs to
    /// `&pstr`: for a short access that allocates nothing while the guard
    /// lives. Its state is put back when the guard is dropped.
    #[inline]
    pub fn lock(&mut self) -> StringHandleRef<'_> {
        let (hold, ptr) = self.hold(false);
        StringHandleRef { _hold: hold, _handle: self, ptr }
    }

    /// Locks the block where it is and gives a guard to change the string.
    #[inline]
    pub fn lock_mut(&mut self) -> StringHandleRefMut<'_> {
        let (hold, ptr) = self.hold(false);
        StringHandleRefMut { hold, handle: self, ptr, high: false }
    }

    /// Moves the block high, then locks it for reading: for a long lock, or
    /// one held while memory is allocated.
    #[inline]
    pub fn lock_high(&mut self) -> StringHandleRef<'_> {
        let (hold, ptr) = self.hold(true);
        StringHandleRef { _hold: hold, _handle: self, ptr }
    }

    /// Moves the block high, then locks it for changing.
    #[inline]
    pub fn lock_high_mut(&mut self) -> StringHandleRefMut<'_> {
        let (hold, ptr) = self.hold(true);
        StringHandleRefMut { hold, handle: self, ptr, high: true }
    }

    /// Apply a function to the string contents, the block locked where it is
    /// while `f` runs (its state is put back after). Takes `&self`: calls
    /// nest.
    #[inline]
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&pstr) -> R,
    {
        // Safety: the block holds the length byte and that many characters;
        // `f` can reach only `&self` methods, none of which changes it.
        unsafe {
            crate::handle::with_slice(self.raw.as_raw(), self.len() + 1, |bytes: &[u8]| {
                f(pstr::from_bytes_unchecked(bytes))
            })
        }
    }

    /// Clear the string.
    #[inline]
    pub fn clear(&mut self) {
        unsafe {
            ptr::write(self.data(), 0);
        }
    }

    /// Reserve capacity for the string.
    ///
    /// The total capacity (including length byte) will be at least `len + 1`.
    #[inline]
    fn reserve(&mut self, len: usize) -> Result<(), HandleError> {
        let required = (len + 1).min(256);
        if required <= self.raw.size() {
            return Ok(());
        }
        self.raw.resize(required)
    }
}

impl Default for StringHandle {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for StringHandle {
    #[inline]
    fn drop(&mut self) {
        // RawHandle::drop will dispose the handle
    }
}

impl !Send for StringHandle {} // nor Sync: the Memory Manager is the main thread's (crate::main_thread)

// ============================================================================
// StringHandleRef - Immutable locked access
// ============================================================================

/// A guard to read a `StringHandle`, the block locked; derefs to `&pstr`.
/// When dropped it puts the handle's state back.
pub struct StringHandleRef<'a> {
    _hold: Hold,
    _handle: &'a StringHandle,
    ptr: *const u8,
}

impl<'a> StringHandleRef<'a> {
    /// Returns the length of the string in characters.
    #[inline]
    pub fn len(&self) -> usize {
        unsafe { *self.ptr as usize }
    }

    /// Returns true if the string is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        unsafe { *self.ptr == 0 }
    }

    /// Returns a pointer to the length byte.
    ///
    /// Suitable for use with Toolbox functions expecting `ConstStr255Param`.
    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr
    }
}

impl Deref for StringHandleRef<'_> {
    type Target = pstr;

    #[inline]
    fn deref(&self) -> &pstr {
        let len = unsafe { *self.ptr as usize };
        let slice = unsafe { core::slice::from_raw_parts(self.ptr, len + 1) };
        // Safety: the slice contains valid Pascal string data
        unsafe { pstr::from_bytes_unchecked(slice) }
    }
}


// ============================================================================
// StringHandleRefMut - Mutable locked access
// ============================================================================

/// A guard to change a `StringHandle`, the block locked. When dropped it
/// puts the handle's state back.
pub struct StringHandleRefMut<'a> {
    hold: Hold,
    handle: &'a mut StringHandle,
    ptr: *mut u8,
    /// Locked high (a grow locks it high again).
    high: bool,
}

impl<'a> StringHandleRefMut<'a> {
    /// Returns the length of the string in characters.
    #[inline]
    pub fn len(&self) -> usize {
        unsafe { *self.ptr as usize }
    }

    /// Returns true if the string is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        unsafe { *self.ptr == 0 }
    }

    /// Returns a pointer to the length byte.
    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr
    }

    /// Returns a mutable pointer to the length byte.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr
    }

    /// Clear the string.
    #[inline]
    pub fn clear(&mut self) {
        unsafe {
            ptr::write(self.ptr, 0);
        }
    }

    /// Push a MacRoman byte to the string.
    ///
    /// Returns `false` if the string is at maximum capacity (255 chars).
    #[inline]
    pub fn push(&mut self, byte: u8) -> bool {
        let len = unsafe { *self.ptr as usize };
        if len >= MAX_LEN {
            return false;
        }

        // May need to resize
        let required = len + 2; // +1 for new char, +1 for length byte
        if required > self.handle.raw.size() {
            // The state is put back for the resize, then the lock taken again
            // (and the pointer refreshed) whether or not it worked.
            self.hold = Hold::NONE;
            let reserved = self.handle.reserve(len + 1);
            let (hold, ptr) = self.handle.hold(self.high);
            self.hold = hold;
            self.ptr = ptr;
            if reserved.is_err() {
                return false;
            }
        }

        unsafe {
            // Write new character
            ptr::write(self.ptr.add(len + 1), byte);
            // Update length
            ptr::write(self.ptr, (len + 1) as u8);
        }
        true
    }

    /// Push a Unicode character, converting to MacRoman.
    ///
    /// Returns `false` if the character cannot be represented or string is full.
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn push_char(&mut self, c: char) -> bool {
        match char_to_macroman(c) {
            Some(byte) => self.push(byte),
            None => false,
        }
    }

    /// Truncate the string to the given length.
    #[inline]
    pub fn truncate(&mut self, new_len: usize) {
        let len = unsafe { *self.ptr as usize };
        if new_len < len {
            unsafe {
                ptr::write(self.ptr, new_len as u8);
            }
        }
    }
}

impl Deref for StringHandleRefMut<'_> {
    type Target = pstr;

    #[inline]
    fn deref(&self) -> &pstr {
        let len = unsafe { *self.ptr as usize };
        let slice = unsafe { core::slice::from_raw_parts(self.ptr, len + 1) };
        unsafe { pstr::from_bytes_unchecked(slice) }
    }
}


// ============================================================================
// Iterators
// ============================================================================

/// Iterator over StringHandle characters as Unicode.
///
/// This locks the string (where it is) for the duration of iteration.
#[cfg(feature = "utf8")]
pub struct StringHandleChars<'a> {
    guard: StringHandleRef<'a>,
    pos: usize,
}

#[cfg(feature = "utf8")]
impl<'a> StringHandleChars<'a> {
    /// Create a new iterator over the string's characters.
    pub fn new(handle: &'a mut StringHandle) -> Self {
        Self {
            guard: handle.lock(),
            pos: 0,
        }
    }
}

#[cfg(feature = "utf8")]
impl Iterator for StringHandleChars<'_> {
    type Item = char;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let len = self.guard.len();
        if self.pos < len {
            let byte = unsafe { *self.guard.ptr.add(self.pos + 1) };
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
impl ExactSizeIterator for StringHandleChars<'_> {}

// ============================================================================
// Type alias for backward compatibility
// ============================================================================

/// Deprecated alias for `StringHandle`.
#[deprecated(since = "0.2.0", note = "Use StringHandle instead")]
pub type HString = StringHandle;

// ============================================================================
// Toolbox interop (see the crate's docs): `&str` and bytes in, `String` out.
// ============================================================================

// In a module of their own: an `impl` written straight in this module would
// come before the impls that macros and derives make in the order the
// compiler numbers them, and change their symbols in every program (a no_std
// program's binary must not change).
mod interop_impls {
    use super::*;

    impl TryFrom<&str> for StringHandle {
        type Error = crate::strings::TextError;

        /// The text in Mac OS Roman, all or nothing: at most 255 characters,
        /// each one Mac OS Roman has.
        ///
        /// # Panics
        ///
        /// Panics if memory allocation fails (as [`StringHandle::from_macroman`]).
        #[inline]
        fn try_from(text: &str) -> Result<Self, Self::Error> {
            let mut buf = [0u8; MAX_LEN];
            let n = crate::strings::encode_macroman(text, &mut buf)?;
            Ok(Self::from_macroman(&buf[..n]))
        }
    }

    impl TryFrom<&[u8]> for StringHandle {
        type Error = crate::strings::TextError;

        /// Mac OS Roman bytes, at most 255.
        ///
        /// # Panics
        ///
        /// Panics if memory allocation fails.
        #[inline]
        fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
            if bytes.len() > MAX_LEN {
                return Err(crate::strings::TextError::TooLong { len: bytes.len(), max: MAX_LEN });
            }
            Ok(Self::from_macroman(bytes))
        }
    }

    #[cfg(feature = "std")]
    impl From<&StringHandle> for std::string::String {
        /// The text in UTF-8 (every Mac OS Roman byte is a character).
        #[inline]
        fn from(string: &StringHandle) -> Self {
            string.with(|text| crate::strings::from_macroman(text.as_bytes()))
        }
    }
}
