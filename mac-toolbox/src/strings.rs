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
/// let buf = ErrorStrings::FileNotFound.get_pstr();
/// let msg = pstr::from_bytes(&buf).unwrap();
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
            #[inline]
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

            /// Returns the raw buffer.
            #[inline]
            pub fn as_bytes(&self) -> &[u8; $buf_size] {
                &self.data
            }

            /// Returns a mutable reference to the raw buffer.
            #[inline]
            pub fn as_bytes_mut(&mut self) -> &mut [u8; $buf_size] {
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

            /// Clears the string, setting its length to zero.
            #[inline]
            pub fn clear(&mut self) {
                self.data[0] = 0;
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
    /// let msg = ErrorStrings::FileNotFound.get_pstr();
    /// port.draw_string(&msg);  // Pstr255 derefs to &pstr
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
// Shared string resource support (for p_rsrc! macro)
// ============================================================================

/// Resource ID for the shared string list used by `p_rsrc!` macro.
pub const SHARED_STR_RSRC_ID: i16 = 32000;

/// Resource ID for the hash lookup table used by `p_rsrc!` macro.
pub const SHARED_STR_LOOKUP_ID: i16 = 32001;

/// Lookup table loaded from resource fork.
///
/// This is initialized on first use from STR# 32001 which contains
/// a binary lookup table of (hash, index) pairs sorted by hash.
static mut LOOKUP_TABLE: Option<&'static [(u16, u16)]> = None;

/// Initialize the lookup table from the resource fork.
///
/// Loads STR# 32001 which contains a raw binary lookup table.
/// The table is a sequence of (hash: u16, index: u16) pairs sorted by hash.
fn init_lookup_table() -> &'static [(u16, u16)] {
    // Load the lookup table resource as raw bytes
    // For now, return empty table - will be populated by macpak at build time
    //
    // The actual implementation will:
    // 1. Call GetResource('STR#', SHARED_STR_LOOKUP_ID)
    // 2. Lock the handle
    // 3. Parse the binary data as (u16, u16) pairs
    // 4. Return a static reference (resource handles are never purged if locked)
    //
    // TODO: Implement actual resource loading once we have Handle support
    static EMPTY: [(u16, u16); 0] = [];
    &EMPTY
}

/// Find the 1-based string index for a given hash.
///
/// This function is called by `p_rsrc!` macro-generated code to convert
/// a compile-time string hash into a runtime 1-based STR# index.
///
/// Uses binary search on the sorted lookup table for O(log n) lookup.
///
/// # Returns
///
/// The 1-based index into STR# 32000, or 0 if the hash is not found.
/// A return value of 0 indicates a hash collision or missing string,
/// and `GetIndString` will return an empty string.
#[inline]
pub fn lookup_shared_string(hash: u16) -> i16 {
    // Safety: We only read/write LOOKUP_TABLE in single-threaded Classic Mac OS
    // and the write only happens once during initialization.
    let table = unsafe {
        let ptr = core::ptr::addr_of_mut!(LOOKUP_TABLE);
        match (*ptr).as_ref() {
            Some(t) => *t,
            None => {
                let t = init_lookup_table();
                *ptr = Some(t);
                t
            }
        }
    };

    // Binary search for hash
    match table.binary_search_by_key(&hash, |&(h, _)| h) {
        Ok(i) => table[i].1 as i16,
        Err(_) => 0, // Not found - return invalid index
    }
}
