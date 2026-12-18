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
        Self(sys::Pattern { pat: bytes, _align: [] })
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

// ============================================================================
// RGB Color (for Color QuickDraw)
// ============================================================================

/// An RGB color for Color QuickDraw.
///
/// Each component (red, green, blue) is a 16-bit value where 0 is minimum
/// intensity and 0xFFFF is maximum intensity.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::quickdraw::RGBColor;
///
/// // Use predefined constants
/// let red = RGBColor::RED;
/// let white = RGBColor::WHITE;
///
/// // Or create a custom color
/// let purple = RGBColor::new(0x8000, 0x0000, 0x8000);
///
/// // Invert a color
/// let inverted = purple.inverted();
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RGBColor(pub(crate) sys::RGBColor);

impl RGBColor {
    /// Create a new RGB color.
    #[inline]
    pub const fn new(red: u16, green: u16, blue: u16) -> Self {
        Self(sys::RGBColor { red, green, blue })
    }

    /// Get the red component.
    #[inline]
    pub const fn red(&self) -> u16 {
        self.0.red
    }

    /// Get the green component.
    #[inline]
    pub const fn green(&self) -> u16 {
        self.0.green
    }

    /// Get the blue component.
    #[inline]
    pub const fn blue(&self) -> u16 {
        self.0.blue
    }

    /// Get a raw pointer for Toolbox calls.
    #[inline]
    pub const fn as_ptr(&self) -> *const sys::RGBColor {
        &self.0
    }

    /// Get a mutable raw pointer for Toolbox calls.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut sys::RGBColor {
        &mut self.0
    }

    /// Convert to the FFI RGBColor struct. (Public for `mac_toolbox_core`'s
    /// TextEdit styles.)
    #[doc(hidden)]
    #[inline]
    pub const fn to_sys(&self) -> sys::RGBColor {
        self.0
    }

    /// Create from FFI RGBColor struct. (Public for `mac_toolbox_core`'s
    /// TextEdit styles.)
    #[doc(hidden)]
    #[inline]
    pub const fn from_sys(sys_color: sys::RGBColor) -> Self {
        Self(sys_color)
    }

    /// Invert the color in place.
    ///
    /// This calls the Toolbox InvertColor function.
    #[inline]
    pub fn invert(&mut self) {
        crate::main_thread::assert_main("quickdraw::RGBColor::invert");
        if crate::compat::has_color_quickdraw() || crate::compat::trap_available(0xAA35) {
            unsafe { sys::InvertColor(&mut self.0) };
        } else {
            // No Color QuickDraw (InvertColor, AA35, is not there): the
            // complement of each component, what InvertColor gives with
            // the default color table.
            self.0.red = !self.0.red;
            self.0.green = !self.0.green;
            self.0.blue = !self.0.blue;
        }
    }

    /// Return an inverted copy of the color.
    ///
    /// This calls the Toolbox InvertColor function.
    #[inline]
    pub fn inverted(&self) -> Self {
        let mut copy = *self;
        copy.invert();
        copy
    }

    // ========================================================================
    // Color constants
    // ========================================================================

    /// Black (all components at minimum).
    pub const BLACK: Self = Self::new(0, 0, 0);

    /// White (all components at maximum).
    pub const WHITE: Self = Self::new(0xFFFF, 0xFFFF, 0xFFFF);

    /// Pure red.
    pub const RED: Self = Self::new(0xFFFF, 0, 0);

    /// Pure green.
    pub const GREEN: Self = Self::new(0, 0xFFFF, 0);

    /// Pure blue.
    pub const BLUE: Self = Self::new(0, 0, 0xFFFF);

    /// Yellow (red + green).
    pub const YELLOW: Self = Self::new(0xFFFF, 0xFFFF, 0);

    /// Cyan (green + blue).
    pub const CYAN: Self = Self::new(0, 0xFFFF, 0xFFFF);

    /// Magenta (red + blue).
    pub const MAGENTA: Self = Self::new(0xFFFF, 0, 0xFFFF);
}
