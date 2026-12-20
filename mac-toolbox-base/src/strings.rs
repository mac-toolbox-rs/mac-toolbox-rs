//! String types for Classic Mac OS.
//!
//! This module provides two string slice types for MacRoman-encoded text:
//!
//! - [`pstr`]: Pascal strings (length-prefixed, max 255 chars) for Toolbox APIs
//! - [`mstr`]: MacRoman strings (no length prefix, no limit) for general text (from `String` and back: [`toolbox_interop`])
//!
//! # Pascal Strings (`pstr`)
//!
//! Pascal strings are length-prefixed strings used throughout the Mac OS Toolbox.
//! The first byte contains the length (0-255), followed by the character bytes.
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
//!
//! # MacRoman Strings (`mstr`)
//!
//! MacRoman strings are raw byte slices with MacRoman encoding semantics.
//! Unlike Pascal strings, they have no length byte prefix and no 255-character limit.
//!
//! ```rust,ignore
//! use mac_toolbox::m;
//! use mac_toolbox::strings::mstr;
//!
//! // Compile-time MacRoman string (no length limit)
//! const WELCOME: &mstr = m!("Welcome to the Rich Text Editor!");
//!
//! // Use with TextEdit (supports up to ~32KB)
//! editor.set_text(WELCOME);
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

/// Without the `utf8` feature there is no MacRoman table: ASCII characters
/// are written as they are and any other as `?`. To copy a string exactly,
/// use `push_bytes` of a buffer such as [`Pstr255`].
#[cfg(not(feature = "utf8"))]
impl core::fmt::Display for pstr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use core::fmt::Write;
        for &byte in self.as_bytes() {
            f.write_char(if byte < 0x80 { byte as char } else { '?' })?;
        }
        Ok(())
    }
}

/// The MacRoman character for `c`, for text written into a Pascal string
/// with `write!`. A character MacRoman lacks (or, without the `utf8`
/// feature, any character that is not ASCII) becomes `?`.
#[inline]
fn char_to_mac(c: char) -> u8 {
    if c.is_ascii() {
        return c as u8;
    }
    #[cfg(feature = "utf8")]
    {
        crate::encoding::char_to_macroman(c).unwrap_or(b'?')
    }
    #[cfg(not(feature = "utf8"))]
    {
        b'?'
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

// ============================================================================
// mstr - MacRoman string slice (no length prefix)
// ============================================================================

/// An unsized MacRoman string slice.
///
/// This type represents a sequence of MacRoman-encoded bytes, analogous to
/// Rust's `str` for UTF-8. It is typically used behind a reference (`&mstr`).
///
/// Unlike [`pstr`], this type has no length prefix and no 255-character limit,
/// making it suitable for longer text content like TextEdit fields (up to ~32KB).
///
/// # Memory Layout
///
/// ```text
/// [byte_0] [byte_1] ... [byte_{len-1}]
/// ```
///
/// The length comes from the slice metadata, not from the data itself.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::m;
/// use mac_toolbox::strings::mstr;
///
/// // Compile-time MacRoman string
/// const WELCOME: &mstr = m!("Welcome to the editor!");
///
/// // Use with TextEdit
/// editor.set_text(WELCOME);
///
/// // Iterate over characters
/// for c in WELCOME.chars() {
///     // c is a Unicode char
/// }
/// ```
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct mstr {
    /// The raw MacRoman bytes.
    data: [u8],
}

impl mstr {
    /// Creates a `&mstr` from a byte slice.
    ///
    /// All byte values are valid MacRoman, so this always succeeds.
    #[inline]
    pub const fn from_bytes(bytes: &[u8]) -> &mstr {
        // Safety: mstr is repr(transparent) over [u8], and all bytes are valid MacRoman
        unsafe { Self::from_bytes_unchecked(bytes) }
    }

    /// Creates a mutable `&mut mstr` from a byte slice.
    #[inline]
    pub fn from_bytes_mut(bytes: &mut [u8]) -> &mut mstr {
        // Safety: mstr is repr(transparent) over [u8]
        unsafe { Self::from_bytes_unchecked_mut(bytes) }
    }

    /// Creates a `&mstr` from a byte slice without validation.
    ///
    /// # Safety
    ///
    /// This is always safe since all byte values are valid MacRoman.
    /// The unsafe marker is kept for API symmetry with `pstr`.
    #[inline]
    pub const unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &mstr {
        &*(bytes as *const [u8] as *const mstr)
    }

    /// Creates a mutable `&mut mstr` from a byte slice without validation.
    ///
    /// # Safety
    ///
    /// See [`from_bytes_unchecked`](Self::from_bytes_unchecked).
    #[inline]
    pub unsafe fn from_bytes_unchecked_mut(bytes: &mut [u8]) -> &mut mstr {
        &mut *(bytes as *mut [u8] as *mut mstr)
    }

    /// Returns the length of the string in bytes.
    #[inline]
    pub const fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns `true` if the string is empty.
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Returns the raw bytes.
    #[inline]
    pub const fn as_bytes(&self) -> &[u8] {
        &self.data
    }

    /// Returns a mutable reference to the raw bytes.
    #[inline]
    pub fn as_bytes_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }

    /// Returns a pointer to the data.
    #[inline]
    pub const fn as_ptr(&self) -> *const u8 {
        self.data.as_ptr()
    }

    /// Returns a mutable pointer to the data.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.data.as_mut_ptr()
    }

    /// Gets the MacRoman byte at the given index.
    ///
    /// Returns `None` if the index is out of bounds.
    #[inline]
    pub fn get(&self, index: usize) -> Option<u8> {
        self.data.get(index).copied()
    }

    /// Converts ASCII characters to uppercase in-place.
    ///
    /// This only affects ASCII letters (a-z). MacRoman extended characters
    /// are left unchanged.
    #[inline]
    pub fn make_ascii_uppercase(&mut self) {
        self.data.make_ascii_uppercase();
    }

    /// Converts ASCII characters to lowercase in-place.
    ///
    /// This only affects ASCII letters (A-Z). MacRoman extended characters
    /// are left unchanged.
    #[inline]
    pub fn make_ascii_lowercase(&mut self) {
        self.data.make_ascii_lowercase();
    }

    /// Returns `true` if all characters are ASCII.
    #[inline]
    pub fn is_ascii(&self) -> bool {
        self.data.is_ascii()
    }

    /// Iterate over the MacRoman bytes.
    #[inline]
    pub fn bytes(&self) -> impl Iterator<Item = u8> + '_ {
        self.data.iter().copied()
    }

    /// Iterate over the characters as Unicode.
    ///
    /// Each MacRoman byte is converted to its Unicode equivalent.
    #[cfg(feature = "utf8")]
    #[inline]
    pub fn chars(&self) -> MacRomanChars<'_> {
        MacRomanChars::new(&self.data)
    }

    /// Convert to UTF-8, writing to the provided buffer.
    ///
    /// Returns the UTF-8 string slice, or `None` if the buffer is too small.
    /// Maximum expansion is 3x (each MacRoman byte can become up to 3 UTF-8 bytes).
    #[cfg(feature = "utf8")]
    pub fn to_utf8<'a>(&self, buf: &'a mut [u8]) -> Option<&'a str> {
        let len = macroman_to_utf8(&self.data, buf)?;
        // Safety: macroman_to_utf8 produces valid UTF-8
        Some(unsafe { core::str::from_utf8_unchecked(&buf[..len]) })
    }
}

// ============================================================================
// mstr Trait Implementations
// ============================================================================

impl PartialEq for mstr {
    #[inline]
    fn eq(&self, other: &mstr) -> bool {
        self.data == other.data
    }
}

impl Eq for mstr {}

impl PartialOrd for mstr {
    #[inline]
    fn partial_cmp(&self, other: &mstr) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for mstr {
    #[inline]
    fn cmp(&self, other: &mstr) -> Ordering {
        self.data.cmp(&other.data)
    }
}

impl Hash for mstr {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.data.hash(state);
    }
}

impl core::fmt::Debug for mstr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        #[cfg(feature = "utf8")]
        {
            // Show as string with MacRoman -> Unicode conversion
            write!(f, "\"")?;
            for &byte in &self.data {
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
            write!(f, "mstr[")?;
            for (i, byte) in self.data.iter().enumerate() {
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
impl core::fmt::Display for mstr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for &byte in &self.data {
            write!(f, "{}", macroman_to_char(byte))?;
        }
        Ok(())
    }
}

// ============================================================================
// mstr Comparison with byte slices
// ============================================================================

impl PartialEq<[u8]> for mstr {
    #[inline]
    fn eq(&self, other: &[u8]) -> bool {
        &self.data == other
    }
}

impl PartialEq<mstr> for [u8] {
    #[inline]
    fn eq(&self, other: &mstr) -> bool {
        self == &other.data
    }
}

// ============================================================================
// mstr Index operations
// ============================================================================

impl core::ops::Index<usize> for mstr {
    type Output = u8;

    #[inline]
    fn index(&self, index: usize) -> &u8 {
        &self.data[index]
    }
}

impl core::ops::Index<core::ops::Range<usize>> for mstr {
    type Output = mstr;

    #[inline]
    fn index(&self, range: core::ops::Range<usize>) -> &mstr {
        mstr::from_bytes(&self.data[range])
    }
}

impl core::ops::Index<core::ops::RangeFrom<usize>> for mstr {
    type Output = mstr;

    #[inline]
    fn index(&self, range: core::ops::RangeFrom<usize>) -> &mstr {
        mstr::from_bytes(&self.data[range])
    }
}

impl core::ops::Index<core::ops::RangeTo<usize>> for mstr {
    type Output = mstr;

    #[inline]
    fn index(&self, range: core::ops::RangeTo<usize>) -> &mstr {
        mstr::from_bytes(&self.data[range])
    }
}

impl core::ops::Index<core::ops::RangeFull> for mstr {
    type Output = mstr;

    #[inline]
    fn index(&self, _: core::ops::RangeFull) -> &mstr {
        self
    }
}

// ============================================================================
// Empty mstr constant
// ============================================================================

/// An empty MacRoman string.
///
/// This is a static reference to a zero-length MacRoman string.
pub static EMPTY_MSTR: &mstr = mstr::from_bytes(&[]);

// ============================================================================
// Conversions between pstr and mstr
// ============================================================================

impl pstr {
    /// Convert to an mstr slice.
    ///
    /// Returns the character bytes without the length prefix.
    #[inline]
    pub fn as_mstr(&self) -> &mstr {
        mstr::from_bytes(self.as_bytes())
    }
}

impl mstr {
    /// Create from a pstr.
    ///
    /// Returns the character bytes without the length prefix.
    #[inline]
    pub fn from_pstr(s: &pstr) -> &mstr {
        s.as_mstr()
    }
}

// ============================================================================
// StringListItem trait
// ============================================================================

/// Trait for typed string list item enums.
///
/// Implement this trait on an enum to get type-safe access to STR# resource strings.
/// The `#[string_list]` proc macro generates this implementation automatically.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_rsrc::string_list;
///
/// #[string_list(id = 128)]
/// enum ErrorStrings {
///     #[string("File not found")]
///     FileNotFound,
///     #[string("Permission denied")]
///     PermissionDenied,
/// }
///
/// // Usage:
/// let mut buf = Pstr255::new();
/// let msg = ErrorStrings::FileNotFound.load_into(&mut buf);
/// ```
pub trait StringListItem: Sized + Copy {
    /// The STR# resource ID this enum is associated with.
    const RESOURCE_ID: i16;

    /// Returns the 1-based index of this string in the STR# resource.
    fn index(self) -> i16;
}

// ============================================================================
// Pstr buffers - Owned Pascal string buffers of various sizes
// ============================================================================

/// Macro to generate Pascal string buffer types.
///
/// This generates types like `Pstr255`, `Pstr63`, etc. that correspond to
/// the Mac OS Toolbox string types `Str255`, `Str63`, etc.
macro_rules! define_pstr_buffer {
    (
        $(#[$meta:meta])*
        $name:ident, $max_len:literal, $buf_size:literal
    ) => {
        $(#[$meta])*
        #[repr(transparent)]
        #[derive(Clone, Copy)]
        pub struct $name {
            data: [u8; $buf_size],
        }

        impl $name {
            /// Maximum string length (excluding length byte).
            pub const MAX_LEN: usize = $max_len;

            /// Buffer size in bytes (including length byte).
            pub const BUF_SIZE: usize = $buf_size;

            /// Creates a new empty Pascal string buffer.
            #[inline]
            pub const fn new() -> Self {
                Self { data: [0u8; $buf_size] }
            }

            /// Creates a buffer from a raw byte array.
            ///
            /// # Safety
            ///
            /// The caller must ensure that `data[0]` contains a valid length byte
            /// (0 to MAX_LEN) and that the subsequent bytes contain the string data.
            #[inline]
            pub const unsafe fn from_raw(data: [u8; $buf_size]) -> Self {
                Self { data }
            }

            /// Returns a reference to the Pascal string.
            #[inline]
            pub fn as_pstr(&self) -> &pstr {
                let len = (self.data[0] as usize).min($max_len);
                // Safety: we always maintain a valid Pascal string in the buffer
                unsafe { pstr::from_bytes_unchecked(&self.data[..len + 1]) }
            }

            /// Returns a mutable reference to the Pascal string.
            #[inline]
            pub fn as_pstr_mut(&mut self) -> &mut pstr {
                let len = (self.data[0] as usize).min($max_len);
                // Safety: we always maintain a valid Pascal string in the buffer
                unsafe { pstr::from_bytes_unchecked_mut(&mut self.data[..len + 1]) }
            }

            /// Returns a mutable pointer to the buffer for use with Toolbox functions.
            #[inline]
            pub fn as_mut_ptr(&mut self) -> *mut u8 {
                self.data.as_mut_ptr()
            }

            /// Returns a pointer to the Pascal string.
            #[inline(never)]
            pub fn as_ptr(&self) -> *const u8 {
                self.data.as_ptr()
            }

            /// Returns the length of the string (not including the length byte).
            #[inline]
            pub fn len(&self) -> usize {
                (self.data[0] as usize).min($max_len)
            }

            /// Returns `true` if the string is empty.
            #[inline]
            pub fn is_empty(&self) -> bool {
                self.data[0] == 0
            }

            /// Returns the whole buffer: the length byte, the characters, and
            /// the unused space after them. For the characters alone, use
            /// `as_bytes()`, which is the same as for any Pascal string.
            #[inline]
            pub fn as_raw_buffer(&self) -> &[u8; $buf_size] {
                &self.data
            }

            /// Returns the whole buffer for writing. The first byte must
            /// stay a length no greater than the buffer can hold.
            #[inline]
            pub fn as_raw_buffer_mut(&mut self) -> &mut [u8; $buf_size] {
                &mut self.data
            }

            /// Returns the maximum length this buffer can hold.
            #[inline]
            pub const fn capacity(&self) -> usize {
                $max_len
            }

            /// Sets the string content from a byte slice.
            ///
            /// The bytes are copied into the buffer and the length byte is set.
            /// If the slice is longer than the maximum length, it is truncated.
            #[inline]
            pub fn set_from_bytes(&mut self, bytes: &[u8]) {
                let len = bytes.len().min($max_len);
                self.data[0] = len as u8;
                self.data[1..1 + len].copy_from_slice(&bytes[..len]);
            }

            /// Copies a Pascal string into this buffer.
            ///
            /// If the source string is longer than this buffer's capacity,
            /// it is truncated.
            #[inline]
            pub fn copy_from_pstr(&mut self, src: &pstr) {
                // Use volatile reads directly from the pstr's raw bytes
                // to avoid DST pointer issues on PowerPC
                let src_bytes = src.as_raw_bytes();

                // Read length from source and write to destination
                unsafe {
                    let actual_len = core::ptr::read_volatile(&src_bytes[0]) as usize;
                    let copy_len = actual_len.min($max_len);
                    core::ptr::write_volatile(&mut self.data[0], copy_len as u8);

                    // Copy character bytes
                    for i in 0..copy_len {
                        let byte = core::ptr::read_volatile(&src_bytes[i + 1]);
                        core::ptr::write_volatile(&mut self.data[i + 1], byte);
                    }
                }
            }

            /// Copies a Pascal string from a raw pointer into this buffer.
            ///
            /// This is useful when you have a raw pointer from a Toolbox call
            /// and want to avoid creating a `&pstr` reference, which can have
            /// issues with DST fat pointers on some platforms.
            ///
            /// If the source string is longer than this buffer's capacity,
            /// it is truncated.
            ///
            /// # Safety
            ///
            /// The caller must ensure that `src` points to a valid Pascal string
            /// (length byte followed by that many character bytes).
            #[inline(never)]
            pub unsafe fn copy_from_ptr(&mut self, src: *const u8) {
                let src_len = core::ptr::read_volatile(src) as usize;
                let len = src_len.min($max_len);
                core::ptr::write_volatile(&mut self.data[0], len as u8);
                // Copy character bytes one at a time using volatile reads/writes
                // to prevent optimizer from removing the operations
                for i in 0..len {
                    let byte = core::ptr::read_volatile(src.add(i + 1));
                    core::ptr::write_volatile(&mut self.data[i + 1], byte);
                }
            }

            /// Clears the string, setting its length to zero.
            #[inline]
            pub fn clear(&mut self) {
                self.data[0] = 0;
            }

            /// Makes a Pascal string from characters that are only known when
            /// the program runs, such as bytes received from a network.
            ///
            /// `content` is the characters themselves (MacRoman), without a
            /// length byte. What does not fit is left out.
            ///
            /// For text written in the source, use the `p!` macro, which makes
            /// the string when the program is compiled.
            #[inline]
            pub fn from_content(content: &[u8]) -> Self {
                let mut s = Self::new();
                s.set_from_bytes(content);
                s
            }

            /// Adds one character to the end. Returns `false`, and adds
            /// nothing, when the string is full.
            #[inline]
            pub fn push(&mut self, byte: u8) -> bool {
                let len = self.data[0] as usize;
                if len >= $max_len {
                    return false;
                }
                self.data[len + 1] = byte;
                self.data[0] = (len + 1) as u8;
                true
            }

            /// Adds characters (MacRoman) to the end, as many as fit. Returns
            /// how many were added.
            #[inline]
            pub fn push_bytes(&mut self, bytes: &[u8]) -> usize {
                let len = self.data[0] as usize;
                let count = bytes.len().min($max_len - len);
                self.data[len + 1..len + 1 + count].copy_from_slice(&bytes[..count]);
                self.data[0] = (len + count) as u8;
                count
            }
        }

        impl Default for $name {
            #[inline]
            fn default() -> Self {
                Self::new()
            }
        }

        impl core::ops::Deref for $name {
            type Target = pstr;

            #[inline]
            fn deref(&self) -> &pstr {
                self.as_pstr()
            }
        }

        impl core::ops::DerefMut for $name {
            #[inline]
            fn deref_mut(&mut self) -> &mut pstr {
                self.as_pstr_mut()
            }
        }

        impl AsRef<pstr> for $name {
            #[inline]
            fn as_ref(&self) -> &pstr {
                self.as_pstr()
            }
        }

        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(f, concat!(stringify!($name), "({:?})"), self.as_pstr())
            }
        }

        impl core::fmt::Display for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::Display::fmt(self.as_pstr(), f)
            }
        }

        /// A copy of a Pascal string, such as one from `p!`; what does not
        /// fit is left out.
        impl From<&pstr> for $name {
            #[inline]
            fn from(source: &pstr) -> Self {
                Self::from_content(source.as_bytes())
            }
        }

        impl PartialEq for $name {
            #[inline]
            fn eq(&self, other: &Self) -> bool {
                self.as_pstr() == other.as_pstr()
            }
        }

        impl Eq for $name {}

        impl PartialEq<pstr> for $name {
            #[inline]
            fn eq(&self, other: &pstr) -> bool {
                self.as_pstr() == other
            }
        }

        impl PartialEq<$name> for pstr {
            #[inline]
            fn eq(&self, other: &$name) -> bool {
                self == other.as_pstr()
            }
        }

        impl core::borrow::Borrow<pstr> for $name {
            #[inline]
            fn borrow(&self) -> &pstr {
                self.as_pstr()
            }
        }

        impl core::fmt::Write for $name {
            /// Text is stored as MacRoman, one byte a character; what does
            /// not fit is left out.
            fn write_str(&mut self, s: &str) -> core::fmt::Result {
                if s.is_ascii() {
                    self.push_bytes(s.as_bytes());
                } else {
                    for c in s.chars() {
                        if !self.push(char_to_mac(c)) {
                            break;
                        }
                    }
                }
                Ok(())
            }
        }
    };
}

// Generate all the standard Mac OS Pascal string buffer types

define_pstr_buffer!(
    /// A 256-byte buffer for Pascal strings (`Str255` equivalent).
    ///
    /// This is the most common Pascal string type, used for general-purpose
    /// strings throughout the Mac OS Toolbox. It can hold up to 255 characters.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox::strings::Pstr255;
    ///
    /// // Load a string from resources
    /// let mut buf = Pstr255::new();
    /// ErrorStrings::FileNotFound.load_into(&mut buf);
    /// port.draw_string(&buf);  // Pstr255 derefs to &pstr
    /// ```
    Pstr255, 255, 256
);

define_pstr_buffer!(
    /// A 64-byte buffer for Pascal strings (`Str63` equivalent).
    ///
    /// Used for file names in the File Manager. Can hold up to 63 characters,
    /// which is the maximum length for HFS file names.
    Pstr63, 63, 64
);

define_pstr_buffer!(
    /// A 33-byte buffer for Pascal strings (`Str32` equivalent).
    ///
    /// Used for font names and some resource names. Can hold up to 32 characters.
    Pstr32, 32, 33
);

define_pstr_buffer!(
    /// A 32-byte buffer for Pascal strings (`Str31` equivalent).
    ///
    /// Used for volume names in the File Manager. Can hold up to 31 characters,
    /// which is the maximum length for HFS volume names.
    Pstr31, 31, 32
);

define_pstr_buffer!(
    /// A 28-byte buffer for Pascal strings (`Str27` equivalent).
    ///
    /// Used in Finder info structures. Can hold up to 27 characters.
    Pstr27, 27, 28
);

define_pstr_buffer!(
    /// A 16-byte buffer for Pascal strings (`Str15` equivalent).
    ///
    /// Used for short strings throughout the Toolbox. Can hold up to 15 characters.
    Pstr15, 15, 16
);

// ============================================================================
// Toolbox interop: text from Rust (`&str`, UTF-8) and bytes into the
// Toolbox's strings, and back (see "Toolbox interop" in the crate's docs).
// Pure code (no Toolbox call), so it is tested on the development computer
// too (`host-tests/`).
// ============================================================================

pub use interop_impls::TextError;

/// The Mac OS Roman byte of `c`: `None` for a character it lacks (without
/// the feature `utf8`, any character that is not ASCII).
#[inline]
pub fn macroman_byte(c: char) -> Option<u8> {
    if c.is_ascii() {
        return Some(c as u8);
    }
    #[cfg(feature = "utf8")]
    {
        crate::encoding::char_to_macroman(c)
    }
    #[cfg(not(feature = "utf8"))]
    {
        None
    }
}

/// The character of a Mac OS Roman byte. Without the feature `utf8` a byte
/// above 0x7F, which has no table to look in, is U+FFFD (the replacement
/// character).
#[inline]
pub fn macroman_char(byte: u8) -> char {
    if byte < 0x80 {
        return byte as char;
    }
    #[cfg(feature = "utf8")]
    {
        macroman_to_char(byte)
    }
    #[cfg(not(feature = "utf8"))]
    {
        char::REPLACEMENT_CHARACTER
    }
}

/// How many bytes `text` takes in Mac OS Roman (one a character), or the
/// first character it lacks.
#[inline]
pub fn macroman_len(text: &str) -> Result<usize, TextError> {
    let mut len = 0;
    for (at, ch) in text.char_indices() {
        if macroman_byte(ch).is_none() {
            return Err(TextError::Unmappable { ch, at });
        }
        len += 1;
    }
    Ok(len)
}

/// Writes `text` into `out` in Mac OS Roman, all or nothing: the number of
/// bytes written, or why it does not go (a character Mac OS Roman lacks, or
/// more characters than `out` holds; then `out` may hold part of it).
#[inline]
pub fn encode_macroman(text: &str, out: &mut [u8]) -> Result<usize, TextError> {
    let mut n = 0;
    for (at, ch) in text.char_indices() {
        let byte = macroman_byte(ch).ok_or(TextError::Unmappable { ch, at })?;
        if n == out.len() {
            // The length the error gives is the whole text's.
            let len = n + text[at..].chars().count();
            return Err(TextError::TooLong { len, max: out.len() });
        }
        out[n] = byte;
        n += 1;
    }
    Ok(n)
}

/// Writes as much of `text` as fits into `out` in Mac OS Roman, a character
/// it lacks as `?`: the number of bytes written.
#[inline]
pub fn encode_macroman_lossy(text: &str, out: &mut [u8]) -> usize {
    let mut n = 0;
    for ch in text.chars() {
        if n == out.len() {
            break;
        }
        out[n] = macroman_byte(ch).unwrap_or(b'?');
        n += 1;
    }
    n
}

/// `text` in Mac OS Roman, for the Toolbox calls that take any length
/// (TextEdit, `mstr`): the bytes, or the first character it lacks.
#[cfg(feature = "std")]
#[inline]
pub fn to_macroman(text: &str) -> Result<std::vec::Vec<u8>, TextError> {
    let mut out = std::vec![0u8; macroman_len(text)?];
    let n = encode_macroman(text, &mut out)?;
    out.truncate(n);
    Ok(out)
}

/// `text` in Mac OS Roman, a character it lacks as `?`.
#[cfg(feature = "std")]
#[inline]
pub fn to_macroman_lossy(text: &str) -> std::vec::Vec<u8> {
    text.chars().map(|ch| macroman_byte(ch).unwrap_or(b'?')).collect()
}

/// Mac OS Roman bytes as a `String` (UTF-8): every byte is a character.
#[cfg(feature = "std")]
#[inline]
pub fn from_macroman(bytes: &[u8]) -> std::string::String {
    bytes.iter().map(|&b| macroman_char(b)).collect()
}

// `TextError` and the impls in a module of their own: an `impl` (or a
// derive) written here would come before the macro-made impls above in the order the compiler numbers
// them, and change their symbols in every program (a no_std program's
// binary must not change).
mod interop_impls {
    use super::*;

    /// Why text could not become a Toolbox string.
    ///
    /// A Toolbox string is Mac OS Roman, one byte a character; a Pascal string
    /// holds at most 255 of them (a [`Pstr31`] 31, and so on).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum TextError {
        /// The text is `len` characters (or bytes, for bytes), more than the `max`
        /// that the string holds.
        TooLong {
            /// The text's length in Mac OS Roman, one byte a character.
            len: usize,
            /// The most the string holds.
            max: usize,
        },
        /// A character that Mac OS Roman does not have (without the feature
        /// `utf8`, any character that is not ASCII), at byte `at` of the text.
        Unmappable {
            /// The character.
            ch: char,
            /// Its byte offset in the text.
            at: usize,
        },
    }

    impl core::fmt::Display for TextError {
        #[inline]
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            match *self {
                TextError::TooLong { len, max } => {
                    write!(f, "text of {len} characters, longer than the {max} the string holds")
                }
                TextError::Unmappable { ch, at } => {
                    write!(f, "{ch:?} (at byte {at}) is not in Mac OS Roman")
                }
            }
        }
    }

    #[cfg(feature = "std")]
    impl std::error::Error for TextError {}

    #[cfg(feature = "std")]
    impl From<&mstr> for std::string::String {
        /// The text in UTF-8 (every Mac OS Roman byte is a character).
        #[inline]
        fn from(text: &mstr) -> Self {
            from_macroman(text.as_bytes())
        }
    }

    #[cfg(feature = "std")]
    impl From<&pstr> for std::string::String {
        /// The text in UTF-8 (every Mac OS Roman byte is a character).
        #[inline]
        fn from(text: &pstr) -> Self {
            from_macroman(text.as_bytes())
        }
    }

    /// The conversions of a Pascal string buffer (`Pstr255`, ...): from `&str`
    /// and from Mac OS Roman bytes, all or nothing (`TryFrom`, `FromStr`), or as
    /// much as fits (`from_str_lossy`).
    macro_rules! pstr_buffer_interop {
        ($($name:ident),*) => {$(
            impl TryFrom<&str> for $name {
                type Error = TextError;

                /// The text in Mac OS Roman, or why it does not go: too long,
                /// or a character Mac OS Roman lacks.
                #[inline]
                fn try_from(text: &str) -> Result<Self, TextError> {
                    let mut s = Self::new();
                    let n = encode_macroman(text, &mut s.data[1..])?;
                    s.data[0] = n as u8;
                    Ok(s)
                }
            }

            impl TryFrom<&[u8]> for $name {
                type Error = TextError;

                /// Mac OS Roman bytes, without a length byte; too many is an
                /// error ([`from_content`](Self::from_content) leaves them out).
                #[inline]
                fn try_from(content: &[u8]) -> Result<Self, TextError> {
                    if content.len() > Self::MAX_LEN {
                        return Err(TextError::TooLong { len: content.len(), max: Self::MAX_LEN });
                    }
                    Ok(Self::from_content(content))
                }
            }

            impl core::str::FromStr for $name {
                type Err = TextError;

                /// As `TryFrom<&str>`: `"text".parse::<Pstr255>()`.
                #[inline]
                fn from_str(text: &str) -> Result<Self, TextError> {
                    Self::try_from(text)
                }
            }

            impl $name {
                /// As much of `text` as fits, a character Mac OS Roman lacks as
                /// `?`: for text that is only shown, where losing the end is
                /// better than nothing.
                #[inline]
                pub fn from_str_lossy(text: &str) -> Self {
                    let mut s = Self::new();
                    let n = encode_macroman_lossy(text, &mut s.data[1..]);
                    s.data[0] = n as u8;
                    s
                }
            }
        )*};
    }

    pstr_buffer_interop!(Pstr255, Pstr63, Pstr32, Pstr31, Pstr27, Pstr15);
}

/// # Toolbox interop: std's text and bytes, and the Toolbox's
///
/// One rule: **std types on any thread, Toolbox types on the main thread,
/// convert on the main thread.** A worker thread makes `String`, `Vec<u8>`
/// and `std::fs` data and sends it (`std::sync::mpsc`) to the main thread;
/// there it becomes a Pascal string, a MacRoman string or a handle and goes
/// to the Toolbox. A Toolbox type is never sent to a worker (the handles are
/// not `Send`); its data goes as a `String` or a `Vec<u8>`.
///
/// | From | To | How |
/// |---|---|---|
/// | `&str` | [`Pstr255`](super::Pstr255) (and `Pstr63` ... `Pstr15`) | `Pstr255::try_from(s)` or `s.parse()`: all or nothing, [`TextError`](super::TextError) says why not; `Pstr255::from_str_lossy(s)`: as much as fits, `?` for a missing character |
/// | `&str` | `Vec<u8>` of MacRoman, for [`mstr`](super::mstr) (TextEdit) | `to_macroman` (std), `to_macroman_lossy`; [`encode_macroman`](super::encode_macroman) into a buffer |
/// | `&str` | `MacString`, `StringHandle` | `MacString::try_from(s)`, `StringHandle::try_from(s)` |
/// | `&[u8]` (MacRoman) | `Pstr255`, `StringHandle`, `MacString` | `try_from` (too long is [`TextError::TooLong`](super::TextError::TooLong)), `MacString::from` |
/// | `&[u8]` (a `Vec<u8>`'s) | `HVec<T>`, `RawHandle` | `HVec::try_from(v.as_slice())`, `RawHandle::try_from_bytes(&v)` |
/// | `&pstr`, `&mstr`, `&MacString`, `&StringHandle` | `String` | `String::from(..)` (std) |
/// | `&HVec<T>`, `&RawHandle`, a `Resource` | `Vec` | `Vec::from(..)`, `resource.to_vec()` (std) |
///
/// The Toolbox calls that take text from Rust: `WindowHandle::set_title`,
/// `draw_string` (a `&pstr`), `Menu::set_item_text`, `dialogs::param_text`,
/// `TextEditHandle::insert` and `set_text` (a `&mstr`).
///
/// Encoding: the Toolbox's text is Mac OS Roman, one byte a character. With
/// the feature `utf8` (on with `std`) every Mac OS Roman character converts
/// both ways ([`macroman_byte`](super::macroman_byte), [`macroman_char`](super::macroman_char)); without it only ASCII
/// does, and a byte above 0x7F reads as U+FFFD. A character Mac OS Roman lacks
/// (`'✓'`, most of Unicode) is [`TextError::Unmappable`](super::TextError::Unmappable) in the strict
/// conversions and `?` in the lossy ones. A Pascal string holds 255 bytes;
/// TextEdit 32,767 (`textedit::MAX_TEXT_LEN`).
///
/// What the conversions leave to the program:
///
/// - **Line ends.** A conversion changes no ASCII character: Rust's line end
///   `"\n"` stays byte 0x0A, and the Toolbox's line end is `"\r"` (0x0D).
///   TextEdit breaks lines at `"\r"` only and draws `"\n"` as a box; a
///   Mac text file has `"\r"` too. Convert first, by choice:
///   [`to_mac_line_ends`](super::to_mac_line_ends) (`"\n"` and `"\r\n"` to
///   `"\r"`) before the conversion, and
///   [`from_mac_line_ends`](super::from_mac_line_ends) (`"\r"` and `"\r\n"`
///   to `"\n"`) for text that comes from TextEdit or a Mac file (std).
/// - **The euro sign.** `'€'` is byte 0xDB, as in Mac OS 8.5 and later. An
///   older system's fonts have the currency sign `'¤'` there, or nothing
///   (System 7.6.1 draws a box).
/// - **Composed characters.** Mac OS Roman has `'é'` as one character
///   (U+00E9). The same letter written as `e` and a combining accent
///   (U+0301), as macOS file names are, is
///   [`TextError::Unmappable`](super::TextError::Unmappable) for the accent.
pub mod toolbox_interop {}

// ============================================================================
// Line ends (opt-in): Rust's "\n" and the Mac's "\r"
// ============================================================================

/// `text` with the Mac's line ends: each `"\r\n"` and each `"\n"` becomes
/// `"\r"` (0x0D), the line end of TextEdit, the Dialog Manager's static text
/// and Mac text files. Borrowed when there is no `"\n"` (std).
///
/// Nothing converts line ends by itself: [`to_macroman`],
/// `Pstr255::try_from` and the other conversions keep every ASCII character
/// as it is, so a program calls this first for text the Toolbox shows on
/// several lines, `to_macroman(&to_mac_line_ends(&text))`. A lone `"\r"`
/// stays. Give it the whole text: of a `"\r\n"` cut in two between calls
/// (text read in pieces) each half becomes a line end, here and in
/// [`from_mac_line_ends`].
#[cfg(feature = "std")]
#[inline]
pub fn to_mac_line_ends(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains('\n') {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = std::string::String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\n') {
        let line = &rest[..at];
        out.push_str(line.strip_suffix('\r').unwrap_or(line));
        out.push('\r');
        rest = &rest[at + 1..];
    }
    out.push_str(rest);
    std::borrow::Cow::Owned(out)
}

/// `text` with Rust's line ends: each `"\r\n"` and each lone `"\r"` becomes
/// `"\n"`, for text that comes from TextEdit, a dialog item or a Mac text
/// file (after [`from_macroman`] or `String::from(&pstr)`). Borrowed when
/// there is no `"\r"` (std).
#[cfg(feature = "std")]
#[inline]
pub fn from_mac_line_ends(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains('\r') {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = std::string::String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\r') {
        out.push_str(&rest[..at]);
        out.push('\n');
        rest = &rest[at + 1..];
        if let Some(after) = rest.strip_prefix('\n') {
            rest = after;
        }
    }
    out.push_str(rest);
    std::borrow::Cow::Owned(out)
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pstr_from_bytes() {
        let bytes = [5, b'H', b'e', b'l', b'l', b'o'];
        let s = pstr::from_bytes(&bytes).unwrap();
        assert_eq!(s.len(), 5);
        assert_eq!(s.as_bytes(), b"Hello");
    }

    #[test]
    fn test_pstr_from_bytes_empty() {
        let bytes = [0u8];
        let s = pstr::from_bytes(&bytes).unwrap();
        assert_eq!(s.len(), 0);
        assert!(s.is_empty());
    }

    #[test]
    fn test_pstr_from_bytes_invalid_empty_slice() {
        let bytes: [u8; 0] = [];
        assert!(pstr::from_bytes(&bytes).is_none());
    }

    #[test]
    fn test_pstr_from_bytes_invalid_length() {
        // Length byte says 10, but only 5 bytes available
        let bytes = [10, b'H', b'e', b'l', b'l', b'o'];
        assert!(pstr::from_bytes(&bytes).is_none());
    }

    #[test]
    fn test_pstr255_new() {
        let buf = Pstr255::new();
        assert_eq!(buf.len(), 0);
        assert!(buf.is_empty());
    }

    #[test]
    fn test_pstr255_set_from_bytes() {
        let mut buf = Pstr255::new();
        buf.set_from_bytes(b"Hello");
        assert_eq!(buf.len(), 5);
        assert_eq!(buf.as_pstr().as_bytes(), b"Hello");
    }

    #[test]
    fn test_pstr15_set_from_bytes() {
        let mut buf = Pstr15::new();
        buf.set_from_bytes(b"Hello");
        assert_eq!(buf.len(), 5);
        assert_eq!(buf.as_pstr().as_bytes(), b"Hello");
    }

    #[test]
    fn test_pstr15_set_from_bytes_truncation() {
        let mut buf = Pstr15::new();
        buf.set_from_bytes(b"This is a very long string that exceeds 15 chars");
        assert_eq!(buf.len(), 15);
        assert_eq!(buf.as_pstr().as_bytes(), b"This is a very ");
    }

    #[test]
    fn test_copy_from_ptr_basic() {
        // Create a source Pstr255 with "Hello"
        let mut src = Pstr255::new();
        src.set_from_bytes(b"Hello");

        // Copy to destination using copy_from_ptr
        let mut dst = Pstr15::new();
        unsafe {
            dst.copy_from_ptr(src.as_ptr());
        }

        assert_eq!(dst.len(), 5);
        assert_eq!(dst.as_pstr().as_bytes(), b"Hello");
    }

    #[test]
    fn test_copy_from_ptr_truncation() {
        // Create a source with "File not found" (14 chars)
        let mut src = Pstr255::new();
        src.set_from_bytes(b"File not found");
        assert_eq!(src.len(), 14);

        // Copy to Pstr15 (max 15 chars) - should fit
        let mut dst = Pstr15::new();
        unsafe {
            dst.copy_from_ptr(src.as_ptr());
        }

        assert_eq!(dst.len(), 14);
        assert_eq!(dst.as_pstr().as_bytes(), b"File not found");
    }

    #[test]
    fn test_copy_from_ptr_truncation_needed() {
        // Create a source with a long string (40 chars)
        let mut src = Pstr255::new();
        src.set_from_bytes(b"This string is longer than 15 characters");
        assert_eq!(src.len(), 40);

        // Copy to Pstr15 - should truncate to 15
        let mut dst = Pstr15::new();
        unsafe {
            dst.copy_from_ptr(src.as_ptr());
        }

        assert_eq!(dst.len(), 15);
        assert_eq!(dst.as_pstr().as_bytes(), b"This string is ");
    }

    #[test]
    fn test_copy_from_pstr_basic() {
        // Create a source Pstr255 with "Hello"
        let mut src = Pstr255::new();
        src.set_from_bytes(b"Hello");

        // Copy using copy_from_pstr (which internally uses copy_from_ptr)
        let mut dst = Pstr15::new();
        dst.copy_from_pstr(src.as_pstr());

        assert_eq!(dst.len(), 5);
        assert_eq!(dst.as_pstr().as_bytes(), b"Hello");
    }

    #[test]
    fn test_copy_from_pstr_file_not_found() {
        // Simulate what happens with "File not found" from GetIndString
        let mut src = Pstr255::new();
        src.set_from_bytes(b"File not found");

        let mut dst = Pstr15::new();
        dst.copy_from_pstr(src.as_pstr());

        assert_eq!(dst.len(), 14);
        assert_eq!(dst.as_pstr().as_bytes(), b"File not found");
    }

    #[test]
    fn test_raw_bytes_layout() {
        // Verify the raw byte layout of a Pascal string buffer
        let mut buf = Pstr255::new();
        buf.set_from_bytes(b"Test");

        // The buffer with its length byte (`as_bytes` gives the characters only).
        let raw = buf.as_raw_buffer();
        assert_eq!(raw[0], 4); // Length byte
        assert_eq!(raw[1], b'T');
        assert_eq!(raw[2], b'e');
        assert_eq!(raw[3], b's');
        assert_eq!(raw[4], b't');
    }

    #[test]
    fn test_as_ptr_returns_length_byte() {
        let mut buf = Pstr255::new();
        buf.set_from_bytes(b"Hello");

        let ptr = buf.as_ptr();
        unsafe {
            assert_eq!(*ptr, 5); // Length byte should be 5
            assert_eq!(*ptr.add(1), b'H');
            assert_eq!(*ptr.add(2), b'e');
        }
    }

    #[test]
    fn test_pstr_as_ptr_matches_buffer() {
        let mut buf = Pstr255::new();
        buf.set_from_bytes(b"Hello");

        // Get pointer via buffer directly
        let buf_ptr = buf.as_ptr();

        // Get pointer via as_pstr()
        let pstr_ptr = buf.as_pstr().as_ptr();

        // They should point to the same location
        assert_eq!(buf_ptr, pstr_ptr);

        // And both should read the same data
        unsafe {
            assert_eq!(*buf_ptr, *pstr_ptr);
            assert_eq!(*buf_ptr.add(1), *pstr_ptr.add(1));
        }
    }
}
