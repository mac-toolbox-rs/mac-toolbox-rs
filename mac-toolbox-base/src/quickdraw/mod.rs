//! QuickDraw graphics support for Classic Mac OS.
//!
//! QuickDraw is the graphics system used by Classic Mac OS. This module provides
//! safe wrappers for QuickDraw operations.
//!
//! # Using with MacApp
//!
//! The recommended way to use QuickDraw is through [`MacApp`](mac_toolbox_app::MacApp),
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
//! via [`MacApp::qd()`](mac_toolbox_app::MacApp::qd):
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
pub mod port;
mod types;

use crate::sys;
#[cfg(not(target_os = "aux"))]
use core::ptr;

// ============================================================================
// Static QDGlobals storage
// ============================================================================

/// Global storage for QuickDraw globals.
/// Classic Mac OS requires this to be at a stable memory address for the
/// program's lifetime - it cannot be on the stack.
#[cfg(not(target_os = "aux"))]
pub(crate) static mut QD_GLOBALS: globals::QDGlobals = globals::QDGlobals::new();

// A/UX: the globals are the ones its Toolbox library keeps for every program
// (`qd` in A/UX's C headers is `*__tb_qdVars`). They must not be in the
// program's own data. When a program ends, A/UX's Macintosh environment closes
// its windows from another UNIX process, with A5 still the dead program's, and
// QuickDraw follows (A5) to the globals: the library's are at the same address
// in every process, the program's own data is not there any more.
#[cfg(target_os = "aux")]
unsafe extern "C" {
    static __tb_qdVars: *mut globals::QDGlobals;
}

/// Get a mutable pointer to QD_GLOBALS for initialization.
///
/// This is used by [`init_graf`] to initialize QuickDraw with the
/// crate's internal QDGlobals storage.
#[inline]
pub fn qd_globals_mut_ptr() -> *mut globals::QDGlobals {
    #[cfg(not(target_os = "aux"))]
    return ptr::addr_of_mut!(QD_GLOBALS);
    #[cfg(target_os = "aux")]
    return unsafe { __tb_qdVars };
}

/// Whether the Window Manager has been started through this crate's
/// QuickDraw globals (`thePort` is set: `InitWindows` opened its port), so
/// that `WaitNextEvent` and `SystemTask` may be called. False before
/// `init::init_all` (or the app frameworks' start-up).
pub fn toolbox_started() -> bool {
    // SAFETY: a read of a field of the crate's own globals (or A/UX's); the
    // Toolbox writes `thePort` only on this thread.
    unsafe { !core::ptr::read_volatile(core::ptr::addr_of!((*qd_globals_ptr()).0.thePort)).is_null() }
}

/// Get a const pointer to QD_GLOBALS for reading.
#[inline]
fn qd_globals_ptr() -> *const globals::QDGlobals {
    qd_globals_mut_ptr()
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
pub use port::{set_port, BWGraphicsPen, GraphicsPen};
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
    crate::main_thread::assert_main("quickdraw::random");
    unsafe { sys::Random() }
}

// ============================================================================
// Cursor Management
// ============================================================================

/// System cursor resource IDs.
pub mod cursor_id {
    /// I-beam cursor (text editing cursor).
    pub const I_BEAM: i16 = 1;
    /// Crosshair cursor.
    pub const CROSS: i16 = 2;
    /// Plus sign cursor.
    pub const PLUS: i16 = 3;
    /// Watch cursor (busy indicator).
    pub const WATCH: i16 = 4;
}

/// A handle to a cursor resource.
///
/// Cursors are loaded from system resources using [`get_cursor`] and set
/// as the current cursor using [`set_cursor`].
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::quickdraw::{get_cursor, set_cursor, set_arrow_cursor, cursor_id};
///
/// // Load and set the I-beam cursor for text editing
/// if let Some(ibeam) = get_cursor(cursor_id::I_BEAM) {
///     set_cursor(&ibeam);
/// }
///
/// // Later, restore the arrow cursor
/// set_arrow_cursor();
/// ```
#[derive(Clone, Copy)]
pub struct CursorHandle(sys::CursHandle);

impl CursorHandle {
    /// Get the raw cursor handle.
    #[inline]
    pub fn as_raw(&self) -> sys::CursHandle {
        self.0
    }

    /// Check if the handle is valid (non-null).
    #[inline]
    pub fn is_valid(&self) -> bool {
        !self.0.is_null()
    }
}

/// Load a cursor from resources.
///
/// Returns `None` if the cursor cannot be loaded.
///
/// # Common cursor IDs
///
/// - `cursor_id::I_BEAM` (1): I-beam cursor for text editing
/// - `cursor_id::CROSS` (2): Crosshair cursor
/// - `cursor_id::PLUS` (3): Plus sign cursor
/// - `cursor_id::WATCH` (4): Watch cursor (busy)
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::quickdraw::{get_cursor, set_cursor, cursor_id};
///
/// if let Some(ibeam) = get_cursor(cursor_id::I_BEAM) {
///     set_cursor(&ibeam);
/// }
/// ```
#[inline]
pub fn get_cursor(id: i16) -> Option<CursorHandle> {
    crate::main_thread::assert_main("quickdraw::get_cursor");
    // Loads the CURS resource: the program's allocation (`mem::program_alloc`).
    let handle = crate::mem::program_alloc(core::ptr::null_mut(), || unsafe { sys::GetCursor(id) });
    if handle.is_null() {
        None
    } else {
        Some(CursorHandle(handle))
    }
}

/// Set the current cursor from a cursor handle.
///
/// # Example
///
/// ```rust,ignore
/// if let Some(ibeam) = get_cursor(cursor_id::I_BEAM) {
///     set_cursor(&ibeam);
/// }
/// ```
#[inline]
pub fn set_cursor(cursor: &CursorHandle) {
    crate::main_thread::assert_main("quickdraw::set_cursor");
    unsafe {
        // Dereference the handle to get the Cursor pointer
        let cursor_ptr = *cursor.0;
        if !cursor_ptr.is_null() {
            sys::SetCursor(cursor_ptr);
        }
    }
}

/// Set the cursor to the standard arrow.
///
/// This restores the default arrow cursor. The arrow cursor data is
/// stored in QDGlobals after QuickDraw initialization.
#[inline]
pub fn set_arrow_cursor() {
    crate::main_thread::assert_main("quickdraw::set_arrow_cursor");
    unsafe {
        let qd = qd_globals_ptr();
        // Get the arrow cursor from QDGlobals and set it
        let arrow = (*qd).arrow();
        sys::SetCursor(&arrow as *const sys::Cursor as *mut sys::Cursor);
    }
}

/// Hide the cursor.
///
/// The cursor becomes invisible. Each call to `hide_cursor` must be
/// balanced by a call to `show_cursor`.
#[inline]
pub fn hide_cursor() {
    crate::main_thread::assert_main("quickdraw::hide_cursor");
    unsafe { sys::HideCursor() }
}

/// Show the cursor.
///
/// Makes the cursor visible again after `hide_cursor`.
#[inline]
pub fn show_cursor() {
    crate::main_thread::assert_main("quickdraw::show_cursor");
    unsafe { sys::ShowCursor() }
}

/// Obscure the cursor.
///
/// Hides the cursor until the mouse moves. Useful when the user is typing.
#[inline]
pub fn obscure_cursor() {
    crate::main_thread::assert_main("quickdraw::obscure_cursor");
    unsafe { sys::ObscureCursor() }
}

// ============================================================================
// QuickDraw API handle
// ============================================================================

/// QuickDraw drawing API.
///
/// This type provides access to QuickDraw globals like screen bounds and
/// standard patterns. It is obtained via [`MacApp::qd()`](mac_toolbox_app::MacApp::qd).
///
/// For drawing operations, use [`MacApp::set_port()`](mac_toolbox_app::MacApp::set_port)
/// or [`MacApp::set_color_port()`](mac_toolbox_app::MacApp::set_color_port) which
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
    _main_only: crate::main_thread::MainThreadOnly,
}

impl QuickDraw {
    /// Create a new QuickDraw handle.
    ///
    /// This should only be called after MacApp has initialized QuickDraw.
    #[inline]
    pub fn new() -> Self {
        crate::main_thread::assert_main("quickdraw::QuickDraw::new");
        Self { _private: (), _main_only: crate::main_thread::MainThreadOnly }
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

// Reading a pixel back, inverting a rectangle (added at the end)
pub use drawing::{get_pixel, invert_rect};

// Drawing off the screen, and a font's measures (added at the end)
mod offscreen;
pub use offscreen::Offscreen;
pub use port::FontInfo;

// Clipping for a while (added at the end)
pub use drawing::with_clip;

// The user's highlight color (added at the end)
pub use drawing::{highlight_color, highlight_rect, pixel_color};

// Pixels that the program computes (added at the end)
mod pixel_buffer;
pub use pixel_buffer::{Pixel, PixelBuffer, Pixels};
