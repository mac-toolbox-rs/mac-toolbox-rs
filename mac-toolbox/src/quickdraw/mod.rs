//! QuickDraw graphics support for Classic Mac OS.
//!
//! QuickDraw is the graphics system used by Classic Mac OS. This module provides
//! safe wrappers for QuickDraw operations.
//!
//! # Using with MacApp
//!
//! The recommended way to use QuickDraw is through [`MacApp`](crate::app::MacApp),
//! which handles initialization and provides access to screen bounds and patterns:
//!
//! ```rust,ignore
//! use mac_toolbox::app::MacApp;
//! use mac_toolbox::quickdraw::{Pattern, RGBColor};
//!
//! let mut app = MacApp::new().init_all();
//!
//! // Access screen bounds and patterns through qd()
//! let screen = app.qd().screen_bounds();
//! let black = app.qd().black();
//!
//! // Or use compile-time constants
//! let white = Pattern::WHITE;
//! let red = RGBColor::RED;
//! ```
//!
//! # Drawing with Graphics Ports
//!
//! Drawing operations are performed through a graphics port, which you get
//! via [`MacApp::qd()`](crate::app::MacApp::qd):
//!
//! ```rust,ignore
//! // For color windows
//! let port = app.qd().set_color_port(&window);
//! port.rgb_fore_color(&RGBColor::RED);
//! port.paint_oval(&ball_rect);
//!
//! // For B&W windows
//! let port = app.qd().set_port(&bw_window);
//! port.paint_oval(&ball_rect);
//! ```

mod drawing;
mod globals;
pub(crate) mod port;
mod types;

use crate::sys;
use core::ptr;

// ============================================================================
// Static QDGlobals storage
// ============================================================================

/// Global storage for QuickDraw globals.
/// Classic Mac OS requires this to be at a stable memory address for the
/// program's lifetime - it cannot be on the stack.
pub(crate) static mut QD_GLOBALS: globals::QDGlobals = globals::QDGlobals::new();

/// Get a mutable pointer to QD_GLOBALS for initialization.
#[inline]
pub(crate) fn qd_globals_mut_ptr() -> *mut globals::QDGlobals {
    ptr::addr_of_mut!(QD_GLOBALS)
}

/// Get a const pointer to QD_GLOBALS for reading.
#[inline]
fn qd_globals_ptr() -> *const globals::QDGlobals {
    ptr::addr_of!(QD_GLOBALS)
}

pub use drawing::{
    clip_rect, erase_oval, erase_rect, erase_round_rect, fill_oval, fill_round_rect, frame_oval,
    frame_rect, frame_round_rect, get_pen, invert_oval, invert_round_rect, line, line_to, move_by,
    move_to, paint_oval, paint_rect, paint_round_rect, pen_mode, pen_normal, pen_pat, pen_size,
    Point, Rect, PAT_BIC, PAT_COPY, PAT_OR, PAT_XOR, SRC_BIC, SRC_COPY, SRC_OR, SRC_XOR,
};
pub use globals::{
    init_graf, qd_black, qd_dk_gray, qd_gray, qd_lt_gray, qd_rand_seed_ptr, qd_screen_bounds,
    qd_white, QDGlobals,
};
pub use port::{ColorGraphicsPort, GraphicsPort};
pub use types::{Pattern, RGBColor};

/// Generate a pseudo-random number.
///
/// Returns a value in the range 0..=32767. The random number generator
/// is seeded from the system time when `MacApp::init_cursor()` is called.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::quickdraw::random;
///
/// // Get a random number 0..=32767
/// let r = random();
///
/// // Get a random number in a specific range (e.g., 0..100)
/// let in_range = (random() as u32 * 100 / 32768) as i16;
/// ```
#[inline]
pub fn random() -> i16 {
    unsafe { sys::Random() }
}

// ============================================================================
// QuickDraw API handle
// ============================================================================

/// QuickDraw drawing API.
///
/// This type provides access to QuickDraw globals like screen bounds and
/// standard patterns. It is obtained via [`MacApp::qd()`](crate::app::MacApp::qd).
///
/// For drawing operations, use [`MacApp::set_port()`](crate::app::MacApp::set_port)
/// or [`MacApp::set_color_port()`](crate::app::MacApp::set_color_port) which
/// return a graphics port for drawing.
///
/// # Example
///
/// ```rust,ignore
/// let mut app = MacApp::new().init_all();
///
/// // Access QuickDraw globals (can be called multiple times)
/// let screen = app.qd().screen_bounds();
/// let black = app.qd().black();
///
/// // Create a window
/// let bounds = app.qd().screen_bounds().inset_by(50, 50);
/// let window = app.new_color_window(&bounds, p!("My Window"), true);
///
/// // Get exclusive drawing access via set_color_port
/// let port = app.set_color_port(&window);
/// port.rgb_fore_color(&RGBColor::RED);
/// port.paint_oval(&bounds.to_local());
/// ```
pub struct QuickDraw {
    // Zero-sized type - just a namespace for QD globals access
    _private: (),
}

impl QuickDraw {
    /// Create a new QuickDraw handle.
    ///
    /// This should only be called after MacApp has initialized QuickDraw.
    #[inline]
    pub(crate) fn new() -> Self {
        Self { _private: () }
    }

    // ========================================================================
    // QDGlobals accessors
    // ========================================================================

    /// Get the screen bounds.
    #[inline]
    pub fn screen_bounds(&self) -> Rect {
        // Safety: QD_GLOBALS was initialized in MacApp::new()
        unsafe { qd_screen_bounds(qd_globals_ptr()) }
    }

    /// Get the black pattern from QDGlobals.
    #[inline]
    pub fn black(&self) -> &'static Pattern {
        // Safety: QD_GLOBALS was initialized in MacApp::new()
        unsafe { qd_black(qd_globals_ptr()) }
    }

    /// Get the white pattern from QDGlobals.
    #[inline]
    pub fn white(&self) -> &'static Pattern {
        // Safety: QD_GLOBALS was initialized in MacApp::new()
        unsafe { qd_white(qd_globals_ptr()) }
    }

    /// Get the gray pattern from QDGlobals.
    #[inline]
    pub fn gray(&self) -> &'static Pattern {
        // Safety: QD_GLOBALS was initialized in MacApp::new()
        unsafe { qd_gray(qd_globals_ptr()) }
    }

    /// Get the light gray pattern from QDGlobals.
    #[inline]
    pub fn lt_gray(&self) -> &'static Pattern {
        // Safety: QD_GLOBALS was initialized in MacApp::new()
        unsafe { qd_lt_gray(qd_globals_ptr()) }
    }

    /// Get the dark gray pattern from QDGlobals.
    #[inline]
    pub fn dk_gray(&self) -> &'static Pattern {
        // Safety: QD_GLOBALS was initialized in MacApp::new()
        unsafe { qd_dk_gray(qd_globals_ptr()) }
    }
}
