//! Graphics port context for QuickDraw drawing operations.
//!
//! The graphics port types represent the current graphics port and provide
//! all QuickDraw drawing methods. This makes the drawing context explicit and
//! eliminates "unbound" function calls.
//!
//! # Port Types
//!
//! There are two kinds of graphics ports:
//! - [`GraphicsPen`]: Color port from a [`Window`](crate::windows::Window) (Color QuickDraw, the default)
//! - [`BWGraphicsPen`]: Black-and-white port from a [`BWWindow`](crate::windows::BWWindow) (legacy)
//!
//! Color-specific APIs like `rgb_fore_color()` are only available on [`GraphicsPen`].
//!
//! # Port Exclusivity
//!
//! Classic Mac OS only supports one "current" graphics port at a time (`thePort`).
//! The [`MacApp::set_port`](mac_toolbox_app::MacApp::set_port) method enforces this by
//! requiring `&mut MacApp` - the borrow checker ensures only one port exists.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::{MacApp, p};
//! use mac_toolbox::quickdraw::RGBColor;
//!
//! let mut app = MacApp::new().init_all();
//! let bounds = app.screen_bounds().inset_by(50, 50);
//! let window = app.new_window(&bounds, p!("Demo"), true);
//!
//! // Get exclusive drawing access - qd() borrows &mut app
//! let port = app.set_port(&window);  // GraphicsPen
//! port.rgb_fore_color(&RGBColor::RED);
//! port.paint_oval(&bounds.to_local());
//! // port dropped here, app is no longer borrowed
//! ```

use super::drawing::{Point, Rect};
use super::types::{Pattern, RGBColor};
use crate::strings::pstr;
use crate::sys;
use core::marker::PhantomData;

// ============================================================================
// BWGraphicsPen (legacy black-and-white)
// ============================================================================

/// A black-and-white graphics port pen for QuickDraw drawing operations (legacy).
///
/// This type is returned by [`MacApp::set_bw_port`](mac_toolbox_app::MacApp::set_bw_port)
/// when called with a [`BWWindow`](crate::windows::BWWindow) and provides standard
/// QuickDraw drawing methods.
///
/// For most Mac OS 8/9 applications, use [`GraphicsPen`] with a
/// [`Window`](crate::windows::Window) instead for Color QuickDraw support.
///
/// # Lifetime
///
/// The lifetime parameter ties the port to the `MacApp` that created it,
/// ensuring only one port exists at a time.
pub struct BWGraphicsPen<'a> {
    _marker: PhantomData<&'a ()>,
    _main_only: crate::main_thread::MainThreadOnly,
}

impl<'a> BWGraphicsPen<'a> {
    /// Create a new black-and-white BWGraphicsPen.
    ///
    /// # Safety
    ///
    /// The caller must ensure that a valid graphics port has been set.
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            _marker: PhantomData,
            _main_only: crate::main_thread::MainThreadOnly,
        }
    }
}

// ============================================================================
// GraphicsPen (Color QuickDraw)
// ============================================================================

/// A color graphics port pen for Color QuickDraw drawing operations.
///
/// This type is returned by [`MacApp::set_port`](mac_toolbox_app::MacApp::set_port)
/// when called with a [`Window`](crate::windows::Window) and provides
/// both standard QuickDraw methods and color-specific operations like
/// [`rgb_fore_color`](Self::rgb_fore_color).
///
/// # Lifetime
///
/// The lifetime parameter ties the port to the `MacApp` that created it,
/// ensuring only one port exists at a time.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::{MacApp, p};
/// use mac_toolbox::quickdraw::RGBColor;
///
/// let mut app = MacApp::new().init_all();
/// let bounds = app.screen_bounds().inset_by(50, 50);
/// let window = app.new_window(&bounds, p!("Demo"), true);
///
/// let port = app.set_port(&window);
/// port.rgb_fore_color(&RGBColor::RED);
/// port.paint_oval(&bounds.to_local());
/// ```
pub struct GraphicsPen<'a> {
    _marker: PhantomData<&'a ()>,
    _main_only: crate::main_thread::MainThreadOnly,
}

impl<'a> GraphicsPen<'a> {
    /// Create a new color GraphicsPen.
    ///
    /// # Safety
    ///
    /// The caller must ensure that a valid color graphics port has been set.
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            _marker: PhantomData,
            _main_only: crate::main_thread::MainThreadOnly,
        }
    }
}

// ============================================================================
// Common drawing operations - implemented via macro to avoid duplication
// ============================================================================

/// Implements common QuickDraw drawing operations for a port type.
macro_rules! impl_common_port_ops {
    ($port_type:ty) => {
        impl<'a> $port_type {
            // ================================================================
            // Pen operations
            // ================================================================

            /// Move the pen to an absolute position without drawing.
            #[inline]
            pub fn move_to(&self, h: i16, v: i16) {
                unsafe { sys::MoveTo(h, v) }
            }

            /// Move the pen by a relative offset without drawing.
            #[inline]
            pub fn move_by(&self, dh: i16, dv: i16) {
                unsafe { sys::Move(dh, dv) }
            }

            /// Draw a line from the current pen position by a relative offset.
            #[inline]
            pub fn line(&self, dh: i16, dv: i16) {
                unsafe { sys::Line(dh, dv) }
            }

            /// Draw a line from the current pen position to an absolute position.
            #[inline]
            pub fn line_to(&self, h: i16, v: i16) {
                unsafe { sys::LineTo(h, v) }
            }

            /// Get the current pen position.
            #[inline]
            pub fn get_pen(&self) -> Point {
                let mut pt = Point::new(0, 0);
                unsafe { sys::GetPen(pt.as_mut_ptr()) };
                pt
            }

            /// Set the pen size.
            #[inline]
            pub fn pen_size(&self, width: i16, height: i16) {
                unsafe { sys::PenSize(width, height) }
            }

            /// Set the pen transfer mode.
            #[inline]
            pub fn pen_mode(&self, mode: i16) {
                unsafe { sys::PenMode(mode) }
            }

            /// Set the pen pattern.
            #[inline]
            pub fn pen_pat(&self, pat: &Pattern) {
                unsafe { sys::PenPat(pat.as_ptr()) }
            }

            /// Reset the pen to its default state (1x1 size, black, patCopy mode).
            #[inline]
            pub fn pen_normal(&self) {
                unsafe { sys::PenNormal() }
            }

            // ================================================================
            // Rectangle operations
            // ================================================================

            /// Draw the outline of a rectangle.
            #[inline]
            pub fn frame_rect(&self, r: &Rect) {
                unsafe { sys::FrameRect(r.as_ptr()) }
            }

            /// Paint a rectangle with the current pen pattern.
            #[inline]
            pub fn paint_rect(&self, r: &Rect) {
                unsafe { sys::PaintRect(r.as_ptr()) }
            }

            /// Erase a rectangle (fill with background pattern).
            #[inline]
            pub fn erase_rect(&self, r: &Rect) {
                unsafe { sys::EraseRect(r.as_ptr()) }
            }

            // ================================================================
            // Oval operations
            // ================================================================

            /// Draw the outline of an oval inscribed in the given rectangle.
            #[inline]
            pub fn frame_oval(&self, r: &Rect) {
                unsafe { sys::FrameOval(r.as_ptr()) }
            }

            /// Paint an oval with the current pen pattern.
            #[inline]
            pub fn paint_oval(&self, r: &Rect) {
                unsafe { sys::PaintOval(r.as_ptr()) }
            }

            /// Erase an oval (fill with background pattern).
            #[inline]
            pub fn erase_oval(&self, r: &Rect) {
                unsafe { sys::EraseOval(r.as_ptr()) }
            }

            /// Invert the pixels in an oval.
            #[inline]
            pub fn invert_oval(&self, r: &Rect) {
                unsafe { sys::InvertOval(r.as_ptr()) }
            }

            /// Fill an oval with the specified pattern.
            #[inline]
            pub fn fill_oval(&self, r: &Rect, pat: &Pattern) {
                unsafe { sys::FillOval(r.as_ptr(), pat.as_ptr()) }
            }

            // ================================================================
            // Round rectangle operations
            // ================================================================

            /// Draw the outline of a round rectangle.
            #[inline]
            pub fn frame_round_rect(&self, r: &Rect, oval_width: i16, oval_height: i16) {
                unsafe { sys::FrameRoundRect(r.as_ptr(), oval_width, oval_height) }
            }

            /// Paint a round rectangle with the current pen pattern.
            #[inline]
            pub fn paint_round_rect(&self, r: &Rect, oval_width: i16, oval_height: i16) {
                unsafe { sys::PaintRoundRect(r.as_ptr(), oval_width, oval_height) }
            }

            /// Erase a round rectangle (fill with background pattern).
            #[inline]
            pub fn erase_round_rect(&self, r: &Rect, oval_width: i16, oval_height: i16) {
                unsafe { sys::EraseRoundRect(r.as_ptr(), oval_width, oval_height) }
            }

            /// Invert the pixels in a round rectangle.
            #[inline]
            pub fn invert_round_rect(&self, r: &Rect, oval_width: i16, oval_height: i16) {
                unsafe { sys::InvertRoundRect(r.as_ptr(), oval_width, oval_height) }
            }

            /// Fill a round rectangle with the specified pattern.
            #[inline]
            pub fn fill_round_rect(
                &self,
                r: &Rect,
                oval_width: i16,
                oval_height: i16,
                pat: &Pattern,
            ) {
                unsafe { sys::FillRoundRect(r.as_ptr(), oval_width, oval_height, pat.as_ptr()) }
            }

            // ================================================================
            // Text operations
            // ================================================================

            /// Set the text size in points.
            #[inline]
            pub fn text_size(&self, size: i16) {
                unsafe { sys::TextSize(size) }
            }

            /// Set the text font by ID.
            #[inline]
            pub fn text_font(&self, font: i16) {
                unsafe { sys::TextFont(font) }
            }

            /// Draw a Pascal string at the current pen position.
            #[inline]
            pub fn draw_string(&self, s: &pstr) {
                unsafe { sys::DrawString(s.as_ptr()) }
            }

            /// Get the width of a string in pixels.
            #[inline]
            pub fn string_width(&self, s: &pstr) -> i16 {
                unsafe { sys::StringWidth(s.as_ptr()) }
            }

            /// Draw text of any length (MacRoman bytes) at the current pen
            /// position, and move the pen past it: `DrawText`. The bytes may
            /// come from a handle through its guard (`HVec::lock`), which
            /// keeps the block where it is while QuickDraw draws (drawing can
            /// load a font, and so move memory).
            #[inline]
            pub fn draw_text(&self, text: &[u8]) {
                // DrawText counts bytes in 16 bits.
                for chunk in text.chunks(i16::MAX as usize) {
                    // Safety: `chunk` is borrowed for the call, which only reads it.
                    unsafe { sys::DrawText(chunk.as_ptr() as sys::Ptr, 0, chunk.len() as i16) }
                }
            }

            /// The width in pixels of text (MacRoman bytes) in the current
            /// font: `TextWidth`. Saturates at `i16::MAX`.
            #[inline]
            pub fn text_width(&self, text: &[u8]) -> i16 {
                let mut width: i16 = 0;
                for chunk in text.chunks(i16::MAX as usize) {
                    // Safety: as in `draw_text`.
                    let w = unsafe { sys::TextWidth(chunk.as_ptr() as sys::Ptr, 0, chunk.len() as i16) };
                    width = width.saturating_add(w);
                }
                width
            }

            // ================================================================
            // Icons
            // ================================================================

            /// Draw an icon (`ICON` resource) in a rectangle. Returns `false`
            /// when there is no icon with this ID, or it cannot be loaded (no
            /// memory; the low-space state, `mem::low_space`).
            #[inline]
            pub fn plot_icon(&self, r: &Rect, icon_id: i16) -> bool {
                let icon = crate::mem::program_alloc(core::ptr::null_mut(), || unsafe { sys::GetIcon(icon_id) });
                if icon.is_null() {
                    return false;
                }
                unsafe { sys::PlotIcon(r.as_ptr(), icon) };
                true
            }

            // ================================================================
            // Clipping
            // ================================================================

            /// Set the clipping rectangle.
            #[inline]
            pub fn clip_rect(&self, r: &Rect) {
                unsafe { sys::ClipRect(r.as_ptr() as *mut sys::Rect) }
            }
        }
    };
}

// Apply the macro to both port types
impl_common_port_ops!(BWGraphicsPen<'a>);
impl_common_port_ops!(GraphicsPen<'a>);

// ============================================================================
// Color QuickDraw operations (only available on GraphicsPen)
// ============================================================================

impl<'a> GraphicsPen<'a> {
    /// Set the foreground color for subsequent drawing.
    ///
    /// This is only available on color graphics ports (from [`Window`](crate::windows::Window)).
    #[inline]
    pub fn rgb_fore_color(&self, color: &RGBColor) {
        if has_rgb_color() {
            unsafe { sys::RGBForeColor(color.as_ptr() as *mut sys::RGBColor) }
        } else {
            unsafe { sys::ForeColor(classic_color(color)) }
        }
    }

    /// Set the background color.
    ///
    /// This is only available on color graphics ports (from [`Window`](crate::windows::Window)).
    #[inline]
    pub fn rgb_back_color(&self, color: &RGBColor) {
        if has_rgb_color() {
            unsafe { sys::RGBBackColor(color.as_ptr() as *mut sys::RGBColor) }
        } else {
            unsafe { sys::BackColor(classic_color(color)) }
        }
    }
}

/// True when `RGBForeColor` and `RGBBackColor` are there: Color QuickDraw,
/// or System 7 on a Macintosh without it.
#[inline]
pub(super) fn has_rgb_color() -> bool {
    crate::compat::has_color_quickdraw() || crate::compat::trap_available(0xAA14)
}

/// The original QuickDraw's color nearest to `color` (each component on
/// or off at half intensity), for `ForeColor`/`BackColor` on a Macintosh
/// without Color QuickDraw (the 128K to the SE: on its screen any color but
/// white draws black).
#[inline]
fn classic_color(color: &RGBColor) -> i32 {
    let c = unsafe { &*color.as_ptr() };
    let (r, g, b) = (c.red >= 0x8000, c.green >= 0x8000, c.blue >= 0x8000);
    match (r, g, b) {
        (false, false, false) => 33, // blackColor
        (true, true, true) => 30,    // whiteColor
        (true, false, false) => 205, // redColor
        (false, true, false) => 341, // greenColor
        (false, false, true) => 409, // blueColor
        (false, true, true) => 273,  // cyanColor
        (true, false, true) => 137,  // magentaColor
        (true, true, false) => 69,   // yellowColor
    }
}

// ============================================================================
// Standalone port functions (for use without the framework)
// ============================================================================

use crate::windows::Window;

/// Set the current graphics port to the given window.
///
/// This is a convenience function for use without the framework. It sets the
/// window as the current port and returns a [`GraphicsPen`] for drawing.
///
/// # Safety Note
///
/// The returned `GraphicsPen` borrows the window. Don't close the window
/// while the pen is in use. The borrow checker enforces this at compile time.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_core::init;
/// use mac_toolbox_core::windows::new_color_window;
/// use mac_toolbox_core::quickdraw::{Rect, set_port};
/// use mac_toolbox_core::p;
///
/// init::init_all();
/// let bounds = Rect::new(50, 50, 300, 400);
/// let window = new_color_window(&bounds, p!("My Window"), true).unwrap();
/// window.show();
///
/// let port = set_port(&window);
/// port.erase_rect(&bounds.to_local());
/// port.frame_rect(&bounds.to_local().inset_by(10, 10));
/// ```
#[inline]
pub fn set_port<'a>(window: &'a impl Window) -> GraphicsPen<'a> {
    crate::main_thread::assert_main("quickdraw::set_port");
    unsafe {
        sys::SetPort(window.as_ptr());
        GraphicsPen::new()
    }
}

// ============================================================================
// Text styles and measures (at the end: see the crate's note on panic
// locations).
// ============================================================================

/// The measures of a font in one size and style, in pixels
/// ([`GraphicsPen::font_info`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FontInfo {
    /// From the baseline to the top of the tallest characters.
    pub ascent: i16,
    /// From the baseline to the bottom of the lowest ones.
    pub descent: i16,
    /// The width of the widest character.
    pub widest: i16,
    /// The space between the lowest of one line and the tallest of the next.
    pub leading: i16,
}

impl FontInfo {
    /// The distance from one line's baseline to the next one's.
    #[inline]
    pub fn line_height(&self) -> i16 {
        self.ascent + self.descent + self.leading
    }
}

macro_rules! impl_text_style_ops {
    ($port_type:ty) => {
        impl<'a> $port_type {
            /// Set the style of the text drawn from now on (`TextFace`):
            /// `FaceStyle::BOLD` and the others of `textedit::FaceStyle`, or
            /// QuickDraw's bits (1 bold, 2 italic, 4 underline, ...).
            #[inline]
            pub fn text_face(&self, face: impl Into<u8>) {
                unsafe { sys::TextFace(face.into() as _) }
            }

            /// Set how text is drawn over what is there (`TextMode`): one of
            /// the `SRC_` modes, `SRC_OR` in a new window.
            #[inline]
            pub fn text_mode(&self, mode: i16) {
                unsafe { sys::TextMode(mode) }
            }

            /// The measures of the current font, size and style
            /// (`GetFontInfo`).
            #[inline]
            pub fn font_info(&self) -> FontInfo {
                let mut info = sys::FontInfo::default();
                unsafe { sys::GetFontInfo(&mut info) };
                FontInfo { ascent: info.ascent, descent: info.descent, widest: info.widMax, leading: info.leading }
            }

            /// The width of each of the 256 characters in the current font,
            /// size and style, for a program that breaks lines itself: one
            /// lookup a character, where [`text_width`](Self::text_width)
            /// is a Toolbox call. Without fractional widths (the default)
            /// a text is as wide as its characters together.
            #[inline]
            pub fn char_widths(&self) -> [u8; 256] {
                let mut widths = [0; 256];
                for (code, width) in widths.iter_mut().enumerate() {
                    *width = self.text_width(&[code as u8]).clamp(0, 255) as u8;
                }
                widths
            }
        }
    };
}

impl_text_style_ops!(BWGraphicsPen<'a>);
impl_text_style_ops!(GraphicsPen<'a>);

macro_rules! impl_scroll_ops {
    ($port_type:ty) => {
        impl<'a> $port_type {
            /// Moves what is drawn in `area` by (`right`, `down`) points and
            /// clears what that leaves (`ScrollRect`). Gives the rectangle to
            /// draw again: the cleared strip, or more of `area` when a part
            /// of what should have moved was behind another window.
            #[inline]
            pub fn scroll(&self, area: &Rect, right: i16, down: i16) -> Rect {
                // SAFETY: the region is this function's own.
                unsafe {
                    let region = crate::mem::program_alloc(core::ptr::null_mut(), || sys::NewRgn());
                    if region.is_null() {
                        return *area;
                    }
                    sys::ScrollRect(area.as_ptr() as *mut _, right as _, down as _, region);
                    let left = Rect((**region).rgnBBox);
                    sys::DisposeRgn(region);
                    left
                }
            }
        }
    };
}

impl_scroll_ops!(BWGraphicsPen<'a>);
impl_scroll_ops!(GraphicsPen<'a>);
