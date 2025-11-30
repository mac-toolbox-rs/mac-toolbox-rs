//! QuickDraw primitive types.

use crate::sys;

/// An 8-byte QuickDraw pattern.
///
/// Patterns are 8x8 pixel bitmaps used for fill and pen operations.
/// Each byte represents one row of 8 pixels, where set bits are drawn
/// in the foreground color and clear bits in the background color.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::quickdraw::Pattern;
///
/// // Use a predefined pattern constant
/// let black = Pattern::BLACK;
/// let gray = Pattern::GRAY;
///
/// // Or create a custom pattern
/// let stripes = Pattern::from_bytes([
///     0xFF, 0x00, 0xFF, 0x00,
///     0xFF, 0x00, 0xFF, 0x00,
/// ]);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Pattern(pub(crate) sys::Pattern);

impl Pattern {
    /// Create a pattern from raw bytes.
    ///
    /// Each byte represents one row of 8 pixels in the pattern.
    #[inline]
    pub const fn from_bytes(bytes: [u8; 8]) -> Self {
        Self(sys::Pattern { pat: bytes })
    }

    /// Get the pattern bytes.
    #[inline]
    pub const fn as_bytes(&self) -> &[u8; 8] {
        &self.0.pat
    }

    /// Get a raw pointer for Toolbox calls.
    #[inline]
    pub const fn as_ptr(&self) -> *const sys::Pattern {
        &self.0
    }

    // ========================================================================
    // Compile-time pattern constants
    // ========================================================================

    /// Solid black pattern (all pixels set).
    pub const BLACK: Self = Self::from_bytes([0xFF; 8]);

    /// Solid white pattern (no pixels set).
    pub const WHITE: Self = Self::from_bytes([0x00; 8]);

    /// 50% gray checkerboard pattern.
    pub const GRAY: Self = Self::from_bytes([0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55]);

    /// 25% light gray pattern.
    pub const LIGHT_GRAY: Self =
        Self::from_bytes([0x88, 0x22, 0x88, 0x22, 0x88, 0x22, 0x88, 0x22]);

    /// 75% dark gray pattern.
    pub const DARK_GRAY: Self = Self::from_bytes([0x77, 0xDD, 0x77, 0xDD, 0x77, 0xDD, 0x77, 0xDD]);
}

impl Default for Pattern {
    /// Returns the white (empty) pattern.
    fn default() -> Self {
        Self::WHITE
    }
}

impl core::fmt::Debug for Pattern {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // Show pattern as 8 hex bytes
        write!(f, "Pattern([")?;
        for (i, byte) in self.0.pat.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{:#04X}", byte)?;
        }
        write!(f, "])")
    }
}
