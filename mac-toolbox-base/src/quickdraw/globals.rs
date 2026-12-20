//! QuickDraw globals storage and initialization.

use super::types::Pattern;
use crate::sys;
use core::ptr;

/// QuickDraw globals structure.
///
/// This structure provides storage for QuickDraw's global state. The Mac OS
/// Toolbox writes directly into this structure during [`init_graf`], so it
/// must have the exact C layout expected by the system.
///
/// # Memory Layout
///
/// The structure is 206 bytes total:
/// - `privates[76]`: Private QuickDraw data
/// - `rand_seed`: Random seed (4 bytes)
/// - `screen_bits`: Screen BitMap (14 bytes)
/// - `arrow`: Arrow cursor (68 bytes)
/// - `dk_gray`, `lt_gray`, `gray`, `black`, `white`: Patterns (8 bytes each)
/// - `the_port`: Current GrafPort pointer (4 bytes)
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::quickdraw::{QDGlobals, init_graf};
///
/// // Declare as static for program lifetime
/// static mut QD: QDGlobals = QDGlobals::new();
///
/// unsafe {
///     init_graf(&mut QD);
///
///     // Access the screen bitmap
///     let screen = QD.screen_bits();
///
///     // Access initialized patterns
///     let gray = QD.gray();
/// }
/// ```
#[repr(transparent)]
pub struct QDGlobals(pub(crate) sys::QDGlobals);

impl QDGlobals {
    /// Create a new zeroed QDGlobals structure.
    ///
    /// The structure will be properly initialized when passed to [`init_graf`].
    pub const fn new() -> Self {
        Self(sys::QDGlobals {
            privates: [0; 76],
            randSeed: 0,
            screenBits: sys::BitMap {
                baseAddr: ptr::null_mut(),
                rowBytes: 0,
                bounds: sys::Rect {
                    top: 0,
                    left: 0,
                    bottom: 0,
                    right: 0,
                },
            },
            arrow: sys::Cursor {
                data: [0; 16],
                mask: [0; 16],
                hotSpot: 0, // Point is now u32: (v << 16) | h
            },
            dkGray: sys::Pattern { pat: [0; 8], _align: [] },
            ltGray: sys::Pattern { pat: [0; 8], _align: [] },
            gray: sys::Pattern { pat: [0; 8], _align: [] },
            black: sys::Pattern { pat: [0; 8], _align: [] },
            white: sys::Pattern { pat: [0; 8], _align: [] },
            thePort: ptr::null_mut(),
        })
    }

    /// Get the screen bitmap.
    ///
    /// After initialization, this contains information about the main screen.
    #[inline]
    pub fn screen_bits(&self) -> &sys::BitMap {
        &self.0.screenBits
    }

    /// Get the standard arrow cursor.
    ///
    /// This is the default cursor initialized by QuickDraw.
    /// Returns a copy since QDGlobals is packed and we can't return a reference.
    #[inline]
    pub fn arrow(&self) -> sys::Cursor {
        // QDGlobals is packed(2), so we need to copy the field to avoid UB
        self.0.arrow
    }

    /// Get the random seed.
    #[inline]
    pub fn rand_seed(&self) -> i32 {
        self.0.randSeed
    }

    /// Set the random seed.
    #[inline]
    pub fn set_rand_seed(&mut self, seed: i32) {
        self.0.randSeed = seed;
    }

    /// Get a mutable pointer to the random seed.
    ///
    /// This is useful for passing to GetDateTime to seed the random number generator.
    #[inline]
    pub fn rand_seed_ptr(&mut self) -> *mut u32 {
        core::ptr::addr_of_mut!(self.0.randSeed) as *mut u32
    }

    /// Get the screen bounds as a Rect.
    ///
    /// After initialization, this contains the bounds of the main screen.
    #[inline]
    pub fn screen_bounds(&self) -> super::Rect {
        super::Rect(self.0.screenBits.bounds)
    }

    /// Get the current graphics port pointer.
    ///
    /// Returns `None` if no port is set.
    #[inline]
    pub fn the_port(&self) -> Option<sys::GrafPtr> {
        if self.0.thePort.is_null() {
            None
        } else {
            Some(self.0.thePort)
        }
    }

    // ========================================================================
    // Pattern accessors (return references to Toolbox-initialized patterns)
    // ========================================================================

    /// Get the black pattern from QuickDraw globals.
    #[inline]
    pub fn black(&self) -> &Pattern {
        // Safety: Pattern is repr(transparent) over sys::Pattern
        unsafe { &*(&self.0.black as *const sys::Pattern as *const Pattern) }
    }

    /// Get the white pattern from QuickDraw globals.
    #[inline]
    pub fn white(&self) -> &Pattern {
        unsafe { &*(&self.0.white as *const sys::Pattern as *const Pattern) }
    }

    /// Get the gray pattern from QuickDraw globals.
    #[inline]
    pub fn gray(&self) -> &Pattern {
        unsafe { &*(&self.0.gray as *const sys::Pattern as *const Pattern) }
    }

    /// Get the light gray pattern from QuickDraw globals.
    #[inline]
    pub fn lt_gray(&self) -> &Pattern {
        unsafe { &*(&self.0.ltGray as *const sys::Pattern as *const Pattern) }
    }

    /// Get the dark gray pattern from QuickDraw globals.
    #[inline]
    pub fn dk_gray(&self) -> &Pattern {
        unsafe { &*(&self.0.dkGray as *const sys::Pattern as *const Pattern) }
    }
}

impl Default for QDGlobals {
    fn default() -> Self {
        Self::new()
    }
}

/// Initialize QuickDraw graphics.
///
/// This function must be called before using any QuickDraw functions.
/// It initializes the provided [`QDGlobals`] structure with QuickDraw's
/// internal state, including the screen bitmap, standard patterns, and
/// the arrow cursor.
///
/// # Safety
///
/// - The `QDGlobals` storage must remain valid for the program's lifetime
/// - This should only be called once during program initialization
/// - The storage is typically a `static mut` variable
/// - The pointer must be valid and properly aligned
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::quickdraw::{QDGlobals, init_graf};
///
/// static mut QD: QDGlobals = QDGlobals::new();
///
/// unsafe {
///     init_graf(&raw mut QD);
///     // QuickDraw is now ready for use
/// }
/// ```
///
/// This is the raw call: it starts QuickDraw every time. With the feature
/// `std`, where the console window may start QuickDraw first, start it
/// through [`crate::init::init_graf`] (or `AppBuilder`, `MacApp`,
/// mac-toolbox-gui), which uses the program's globals and calls this once.
#[inline]
pub unsafe fn init_graf(qd: *mut QDGlobals) {
    // InitGraf expects a pointer to thePort field.
    // QuickDraw offsets backwards from this to find the rest of the structure.
    let the_port_ptr = ptr::addr_of_mut!((*qd).0.thePort);
    sys::InitGraf(the_port_ptr as *mut sys::GrafPtr);
}

// ============================================================================
// Raw pointer accessors for use with static mut
// ============================================================================

/// Get the screen bounds from a raw pointer to QDGlobals.
///
/// # Safety
/// The pointer must be valid and the QDGlobals must have been initialized.
#[inline]
pub unsafe fn qd_screen_bounds(qd: *const QDGlobals) -> super::Rect {
    super::Rect((*qd).0.screenBits.bounds)
}

/// Get a pointer to the random seed for use with GetDateTime.
///
/// # Safety
/// The pointer must be valid.
#[inline]
pub unsafe fn qd_rand_seed_ptr(qd: *mut QDGlobals) -> *mut u32 {
    ptr::addr_of_mut!((*qd).0.randSeed) as *mut u32
}

/// Get the black pattern from a raw pointer to QDGlobals.
///
/// # Safety
/// The pointer must be valid and the QDGlobals must have been initialized.
#[inline]
pub unsafe fn qd_black(qd: *const QDGlobals) -> &'static Pattern {
    &*(ptr::addr_of!((*qd).0.black) as *const Pattern)
}

/// Get the white pattern from a raw pointer to QDGlobals.
///
/// # Safety
/// The pointer must be valid and the QDGlobals must have been initialized.
#[inline]
pub unsafe fn qd_white(qd: *const QDGlobals) -> &'static Pattern {
    &*(ptr::addr_of!((*qd).0.white) as *const Pattern)
}

/// Get the gray pattern from a raw pointer to QDGlobals.
///
/// # Safety
/// The pointer must be valid and the QDGlobals must have been initialized.
#[inline]
pub unsafe fn qd_gray(qd: *const QDGlobals) -> &'static Pattern {
    &*(ptr::addr_of!((*qd).0.gray) as *const Pattern)
}

/// Get the light gray pattern from a raw pointer to QDGlobals.
///
/// # Safety
/// The pointer must be valid and the QDGlobals must have been initialized.
#[inline]
pub unsafe fn qd_lt_gray(qd: *const QDGlobals) -> &'static Pattern {
    &*(ptr::addr_of!((*qd).0.ltGray) as *const Pattern)
}

/// Get the dark gray pattern from a raw pointer to QDGlobals.
///
/// # Safety
/// The pointer must be valid and the QDGlobals must have been initialized.
#[inline]
pub unsafe fn qd_dk_gray(qd: *const QDGlobals) -> &'static Pattern {
    &*(ptr::addr_of!((*qd).0.dkGray) as *const Pattern)
}
