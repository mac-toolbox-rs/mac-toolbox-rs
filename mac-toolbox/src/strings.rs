//! Pascal string type for Classic Mac OS.
//!
//! Pascal strings are length-prefixed strings used throughout the Mac OS Toolbox.
//! The first byte contains the length (0-255), followed by the character bytes.
//!
//! This module provides:
//! - [`pstr`]: An unsized type representing Pascal string data (like `str`)
//! - The `pstr!` macro for compile-time Pascal string literals (in `mac_toolbox_macros`)
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::p;
//! use mac_toolbox::strings::pstr;
//!
//! // Compile-time Pascal string
//! const APP_NAME: &pstr = p!("My Mac App");
//!
//! // Pass to Toolbox functions
//! unsafe { SetWTitle(window, APP_NAME.as_ptr()); }
//! ```

use core::cmp::Ordering;
use core::hash::{Hash, Hasher};

#[cfg(feature = "utf8")]
use crate::encoding::{macroman_to_char, macroman_to_utf8, MacRomanChars};

/// An unsized Pascal string slice.
///
/// A Pascal string consists of a length byte followed by character bytes in
/// MacRoman encoding. This type is analogous to Rust's `str` - it is unsized
/// and typically used behind a reference (`&pstr`).
///
/// # Memory Layout
///
/// ```text
/// [len: u8] [char_0] [char_1] ... [char_{len-1}]
/// ```
///
/// The data slice always includes at least the length byte. The actual character
/// count is stored in `data[0]`.
///
/// # FFI
///
/// `&pstr` can be converted to a raw pointer via [`as_ptr()`](pstr::as_ptr) for use
/// with Toolbox functions expecting `ConstStr255Param` or `StringPtr`.
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct pstr {
    /// The raw bytes: length byte followed by character data.
    data: [u8],
}

impl pstr {
    /// Creates a `&pstr` from a byte slice.
    ///
    /// Returns `None` if:
    /// - The slice is empty (no length byte)
    /// - The length byte exceeds the remaining bytes in the slice
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let bytes = [5, b'H', b'e', b'l', b'l', b'o'];
    /// let s = pstr::from_bytes(&bytes).unwrap();
    /// assert_eq!(s.len(), 5);
    /// ```
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Option<&pstr> {
        if bytes.is_empty() {
            return None;
        }
        let len = bytes[0] as usize;
        if bytes.len() < len + 1 {
            return None;
        }
        // Safety: we've validated the length
        Some(unsafe { Self::from_bytes_unchecked(&bytes[..len + 1]) })
    }

    /// Creates a mutable `&mut pstr` from a byte slice.
    ///
    /// Returns `None` if the slice is invalid (see [`from_bytes`](Self::from_bytes)).
    #[inline]
    pub fn from_bytes_mut(bytes: &mut [u8]) -> Option<&mut pstr> {
        if bytes.is_empty() {
            return None;
        }
        let len = bytes[0] as usize;
        if bytes.len() < len + 1 {
            return None;
        }
        // Safety: we've validated the length
        Some(unsafe { Self::from_bytes_unchecked_mut(&mut bytes[..len + 1]) })
    }

    /// Creates a `&pstr` from a byte slice without validation.
    ///
    /// # Safety
    ///
    /// The caller must ensure:
    /// - The slice is not empty
    /// - `bytes[0]` (the length byte) equals `bytes.len() - 1`
    #[inline]
    pub const unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &pstr {
        &*(bytes as *const [u8] as *const pstr)
    }

    /// Creates a mutable `&mut pstr` from a byte slice without validation.
    ///
    /// # Safety
    ///
    /// See [`from_bytes_unchecked`](Self::from_bytes_unchecked).
    #[inline]
    pub unsafe fn from_bytes_unchecked_mut(bytes: &mut [u8]) -> &mut pstr {
        &mut *(bytes as *mut [u8] as *mut pstr)
    }

    /// Returns the length of the string in characters (MacRoman bytes).
    ///
    /// This does not include the length byte itself.
    #[inline]
    pub fn len(&self) -> usize {
        self.data[0] as usize
    }

    /// Returns `true` if the string is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.data[0] == 0
    }

    /// Returns the character bytes (excluding the length byte).
    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        let len = self.data[0] as usize;
        &self.data[1..1 + len]
    }

    /// Returns all bytes including the length byte.
    ///
    /// This is the raw Pascal string format as expected by Toolbox functions.
    #[inline]
    pub fn as_raw_bytes(&self) -> &[u8] {
        &self.data
    }

    /// Returns a pointer to the length byte.
    ///
    /// This pointer is suitable for use with Toolbox functions expecting
    /// `ConstStr255Param` or `StringPtr`.
    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.data.as_ptr()
    }

    /// Returns a mutable pointer to the length byte.
    ///
    /// This pointer is suitable for use with Toolbox functions expecting
    /// `StringPtr` for output.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.data.as_mut_ptr()
    }

    /// Gets the MacRoman byte at the given index.
    ///
    /// Returns `None` if the index is out of bounds.
    #[inline]
    pub fn get(&self, index: usize) -> Option<u8> {
        let len = self.len();
        if index < len {
            Some(self.data[index + 1])
        } else {
            None
        }
    }

    /// Converts ASCII characters to uppercase in-place.
    ///
    /// This only affects ASCII letters (a-z). MacRoman extended characters
    /// are left unchanged.
    #[inline]
    pub fn make_ascii_uppercase(&mut self) {
        let len = self.len();
        for byte in &mut self.data[1..1 + len] {
            byte.make_ascii_uppercase();
        }
    }

    /// Converts ASCII characters to lowercase in-place.
    ///
    /// This only affects ASCII letters (A-Z). MacRoman extended characters
    /// are left unchanged.
    #[inline]
    pub fn make_ascii_lowercase(&mut self) {
        let len = self.len();
        for byte in &mut self.data[1..1 + len] {
            byte.make_ascii_lowercase();
        }
    }

    /// Returns `true` if all characters are ASCII.
    #[inline]
    pub fn is_ascii(&self) -> bool {
        self.as_bytes().is_ascii()
    }

    /// Iterate over the MacRoman bytes.
    #[inline]
    pub fn bytes(&self) -> impl Iterator<Item = u8> + '_ {
        self.as_bytes().iter().copied()
    }

    /// Iterate over the characters as Unicode.
    ///
    /// Each MacRoman byte is converted to its Unicode equivalent.
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn chars(&self) -> MacRomanChars<'_> {
        MacRomanChars::new(self.as_bytes())
    }

    /// Convert to UTF-8, writing to the provided buffer.
    ///
    /// Returns the UTF-8 string slice, or `None` if the buffer is too small.
    /// Maximum expansion is 3x (255 MacRoman chars -> 765 UTF-8 bytes).
    #[cfg(feature = "utf8")]
    pub fn to_utf8<'a>(&self, buf: &'a mut [u8]) -> Option<&'a str> {
        let len = macroman_to_utf8(self.as_bytes(), buf)?;
        // Safety: macroman_to_utf8 produces valid UTF-8
        Some(unsafe { core::str::from_utf8_unchecked(&buf[..len]) })
    }
}

// ============================================================================
// Trait Implementations
// ============================================================================

impl PartialEq for pstr {
    #[inline]
    fn eq(&self, other: &pstr) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl Eq for pstr {}

impl PartialOrd for pstr {
    #[inline]
    fn partial_cmp(&self, other: &pstr) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for pstr {
    #[inline]
    fn cmp(&self, other: &pstr) -> Ordering {
        self.as_bytes().cmp(other.as_bytes())
    }
}

impl Hash for pstr {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_bytes().hash(state);
    }
}

impl core::fmt::Debug for pstr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        #[cfg(feature = "utf8")]
        {
            // Show as string with MacRoman -> Unicode conversion
            write!(f, "\"")?;
            for &byte in self.as_bytes() {
                let c = macroman_to_char(byte);
                for c in c.escape_debug() {
                    write!(f, "{}", c)?;
                }
            }
            write!(f, "\"")
        }
        #[cfg(not(feature = "utf8"))]
        {
            // Show as hex bytes when utf8 feature is disabled
            write!(f, "pstr[")?;
            for (i, byte) in self.as_bytes().iter().enumerate() {
                if i > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{:02X}", byte)?;
            }
            write!(f, "]")
        }
    }
}

#[cfg(feature = "utf8")]
impl core::fmt::Display for pstr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for &byte in self.as_bytes() {
            write!(f, "{}", macroman_to_char(byte))?;
        }
        Ok(())
    }
}

// ============================================================================
// Comparison with byte slices
// ============================================================================

impl PartialEq<[u8]> for pstr {
    #[inline]
    fn eq(&self, other: &[u8]) -> bool {
        self.as_bytes() == other
    }
}

impl PartialEq<pstr> for [u8] {
    #[inline]
    fn eq(&self, other: &pstr) -> bool {
        self == other.as_bytes()
    }
}

// ============================================================================
// Index operations
// ============================================================================

impl core::ops::Index<usize> for pstr {
    type Output = u8;

    #[inline]
    fn index(&self, index: usize) -> &u8 {
        let len = self.len();
        assert!(index < len, "pstr index out of bounds");
        &self.data[index + 1]
    }
}

// ============================================================================
// Empty pstr constant
// ============================================================================

/// An empty Pascal string.
///
/// This is a static reference to a zero-length Pascal string.
pub static EMPTY: &pstr = {
    const DATA: [u8; 1] = [0];
    // Safety: a single zero byte is a valid empty Pascal string
    unsafe { pstr::from_bytes_unchecked(&DATA) }
};
