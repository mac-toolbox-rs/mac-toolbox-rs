//! QuickDraw drawing primitives.
//!
//! This module provides safe wrappers for QuickDraw's pen and shape drawing functions.

use super::types::Pattern;
use crate::sys;

/// A rectangle for QuickDraw operations.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect(pub sys::Rect);

impl Rect {
    /// Create a new rectangle from coordinates.
    #[inline]
    pub const fn new(top: i16, left: i16, bottom: i16, right: i16) -> Self {
        Self(sys::Rect {
            top,
            left,
            bottom,
            right,
        })
    }

    /// Create a rectangle with origin at (0, 0) with the given width and height.
    #[inline]
    pub const fn from_size(width: i16, height: i16) -> Self {
        Self::new(0, 0, height, width)
    }

    /// Get the top coordinate.
    #[inline]
    pub const fn top(&self) -> i16 {
        self.0.top
    }

    /// Get the left coordinate.
    #[inline]
    pub const fn left(&self) -> i16 {
        self.0.left
    }

    /// Get the bottom coordinate.
    #[inline]
    pub const fn bottom(&self) -> i16 {
        self.0.bottom
    }

    /// Get the right coordinate.
    #[inline]
    pub const fn right(&self) -> i16 {
        self.0.right
    }

    /// Get the width of the rectangle.
    #[inline]
    pub const fn width(&self) -> i16 {
        self.0.right - self.0.left
    }

    /// Get the height of the rectangle.
    #[inline]
    pub const fn height(&self) -> i16 {
        self.0.bottom - self.0.top
    }

    /// Get a pointer to the underlying sys::Rect for FFI calls.
    #[inline]
    pub fn as_ptr(&self) -> *const sys::Rect {
        &self.0 as *const sys::Rect
    }

    // ========================================================================
    // Rectangle manipulation methods
    // ========================================================================

    /// Shrink or expand the rectangle by the specified amounts.
    ///
    /// Positive values shrink the rectangle (inset), negative values expand it.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut r = Rect::new(0, 0, 100, 100);
    /// r.inset(10, 10);  // Now 10, 10, 90, 90
    /// ```
    #[inline]
    pub fn inset(&mut self, dh: i16, dv: i16) {
        unsafe { sys::InsetRect(&mut self.0 as *mut sys::Rect, dh, dv) }
    }

    /// Return a new rectangle shrunk or expanded by the specified amounts.
    ///
    /// Positive values shrink the rectangle (inset), negative values expand it.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let r = Rect::new(0, 0, 100, 100);
    /// let smaller = r.inset_by(10, 10);  // 10, 10, 90, 90
    /// ```
    #[inline]
    pub fn inset_by(&self, dh: i16, dv: i16) -> Self {
        let mut copy = *self;
        copy.inset(dh, dv);
        copy
    }

    /// Offset the rectangle by the specified amounts.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut r = Rect::new(0, 0, 100, 100);
    /// r.offset(50, 50);  // Now 50, 50, 150, 150
    /// ```
    #[inline]
    pub fn offset(&mut self, dh: i16, dv: i16) {
        unsafe { sys::OffsetRect(&mut self.0 as *mut sys::Rect, dh, dv) }
    }

    /// Return a new rectangle offset by the specified amounts.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let r = Rect::new(0, 0, 100, 100);
    /// let moved = r.offset_by(50, 50);  // 50, 50, 150, 150
    /// ```
    #[inline]
    pub fn offset_by(&self, dh: i16, dv: i16) -> Self {
        let mut copy = *self;
        copy.offset(dh, dv);
        copy
    }

    /// Convert to local coordinates (origin at 0,0).
    ///
    /// This creates a new rectangle with the same size but with
    /// top-left at (0, 0). Useful for converting global screen
    /// coordinates to window-local coordinates.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let screen_rect = Rect::new(50, 50, 300, 400);
    /// let local = screen_rect.to_local();  // 0, 0, 250, 350
    /// ```
    #[inline]
    pub const fn to_local(&self) -> Self {
        Self::new(0, 0, self.height(), self.width())
    }
}

/// A point for QuickDraw operations.
///
/// Wraps `sys::Point` (which is `u32`) with a packed `(v << 16) | (h & 0xFFFF)` layout.
/// This matches the PowerPC Mac OS ABI for passing Point values in registers.
#[repr(transparent)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Point(sys::Point);

impl Point {
    /// Create a new point from horizontal and vertical coordinates.
    #[inline]
    pub const fn new(h: i16, v: i16) -> Self {
        let v_bits = v as u16 as u32;
        let h_bits = h as u16 as u32;
        Self((v_bits << 16) | h_bits)
    }

    /// Create a point from a `sys::Point` value.
    #[inline]
    pub const fn from_sys(pt: sys::Point) -> Self {
        Self(pt)
    }

    /// Get the horizontal coordinate.
    #[inline]
    pub const fn h(&self) -> i16 {
        (self.0 & 0xFFFF) as i16
    }

    /// Get the vertical coordinate.
    #[inline]
    pub const fn v(&self) -> i16 {
        (self.0 >> 16) as i16
    }

    /// Get the `sys::Point` representation for FFI calls.
    #[inline]
    pub const fn to_sys(&self) -> sys::Point {
        self.0
    }

    /// Get a mutable pointer for FFI functions that take `*mut sys::Point`.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut sys::Point {
        &mut self.0
    }

    /// Convert this point from global (screen) to local (current port) coordinates.
    ///
    /// **Important**: The current graphics port must be set to the window before calling this.
    /// Use `ctx.set_port(&window)` first.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let _port = ctx.set_port(&window);
    /// let local_pt = event.location().to_local();
    /// ```
    #[inline]
    pub fn to_local(mut self) -> Self {
        crate::main_thread::assert_main("quickdraw::Point::to_local");
        unsafe { sys::GlobalToLocal(self.as_mut_ptr()) };
        self
    }

    /// Convert this point from local (current port) to global (screen) coordinates.
    ///
    /// **Important**: The current graphics port must be set to the window before calling this.
    #[inline]
    pub fn to_global(mut self) -> Self {
        crate::main_thread::assert_main("quickdraw::Point::to_global");
        unsafe { sys::LocalToGlobal(self.as_mut_ptr()) };
        self
    }
}

impl core::fmt::Debug for Point {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Point")
            .field("h", &self.h())
            .field("v", &self.v())
            .finish()
    }
}

// ============================================================================
// Pen operations
// ============================================================================

/// Move the pen to an absolute position without drawing.
#[inline]
pub fn move_to(h: i16, v: i16) {
    crate::main_thread::assert_main("quickdraw::move_to");
    unsafe { sys::MoveTo(h, v) }
}

/// Move the pen by a relative offset without drawing.
#[inline]
pub fn move_by(dh: i16, dv: i16) {
    crate::main_thread::assert_main("quickdraw::move_by");
    unsafe { sys::Move(dh, dv) }
}

/// Draw a line from the current pen position by a relative offset.
#[inline]
pub fn line(dh: i16, dv: i16) {
    crate::main_thread::assert_main("quickdraw::line");
    unsafe { sys::Line(dh, dv) }
}

/// Draw a line from the current pen position to an absolute position.
#[inline]
pub fn line_to(h: i16, v: i16) {
    crate::main_thread::assert_main("quickdraw::line_to");
    unsafe { sys::LineTo(h, v) }
}

/// Get the current pen position.
#[inline]
pub fn get_pen() -> Point {
    crate::main_thread::assert_main("quickdraw::get_pen");
    let mut pt = Point::new(0, 0);
    unsafe { sys::GetPen(pt.as_mut_ptr()) };
    pt
}

/// Set the pen size.
#[inline]
pub fn pen_size(width: i16, height: i16) {
    crate::main_thread::assert_main("quickdraw::pen_size");
    unsafe { sys::PenSize(width, height) }
}

/// Set the pen transfer mode.
#[inline]
pub fn pen_mode(mode: i16) {
    crate::main_thread::assert_main("quickdraw::pen_mode");
    unsafe { sys::PenMode(mode) }
}

/// Set the pen pattern.
#[inline]
pub fn pen_pat(pat: &Pattern) {
    crate::main_thread::assert_main("quickdraw::pen_pat");
    unsafe { sys::PenPat(&pat.0 as *const sys::Pattern) }
}

/// Reset the pen to its default state (1x1 size, black, patCopy mode).
#[inline]
pub fn pen_normal() {
    crate::main_thread::assert_main("quickdraw::pen_normal");
    unsafe { sys::PenNormal() }
}

// ============================================================================
// Rectangle operations (low-level)
// ============================================================================
//
// These free functions operate on the current graphics port.
// For safer, more explicit drawing, prefer using GraphicsPen methods:
//
//     let port = ctx.set_port(window);
//     port.frame_rect(&bounds);
//
// ============================================================================

/// Draw the outline of a rectangle on the current port.
///
/// **Note:** Prefer using [`GraphicsPen::frame_rect`](crate::quickdraw::GraphicsPen::frame_rect)
/// for explicit port management.
#[inline]
pub fn frame_rect(r: &Rect) {
    crate::main_thread::assert_main("quickdraw::frame_rect");
    unsafe { sys::FrameRect(&r.0 as *const sys::Rect) }
}

/// Paint a rectangle with the current pen pattern on the current port.
///
/// **Note:** Prefer using [`GraphicsPen::paint_rect`](crate::quickdraw::GraphicsPen::paint_rect)
/// for explicit port management.
#[inline]
pub fn paint_rect(r: &Rect) {
    crate::main_thread::assert_main("quickdraw::paint_rect");
    unsafe { sys::PaintRect(&r.0 as *const sys::Rect) }
}

/// Erase a rectangle (fill with background pattern) on the current port.
///
/// **Note:** Prefer using [`GraphicsPen::erase_rect`](crate::quickdraw::GraphicsPen::erase_rect)
/// for explicit port management.
#[inline]
pub fn erase_rect(r: &Rect) {
    crate::main_thread::assert_main("quickdraw::erase_rect");
    unsafe { sys::EraseRect(&r.0 as *const sys::Rect) }
}

// ============================================================================
// Oval operations (low-level)
// ============================================================================

/// Draw the outline of an oval inscribed in the given rectangle on the current port.
///
/// **Note:** Prefer using [`GraphicsPen::frame_oval`](crate::quickdraw::GraphicsPen::frame_oval)
/// for explicit port management.
#[inline]
pub fn frame_oval(r: &Rect) {
    crate::main_thread::assert_main("quickdraw::frame_oval");
    unsafe { sys::FrameOval(&r.0 as *const sys::Rect) }
}

/// Paint an oval with the current pen pattern on the current port.
///
/// **Note:** Prefer using [`GraphicsPen::paint_oval`](crate::quickdraw::GraphicsPen::paint_oval)
/// for explicit port management.
#[inline]
pub fn paint_oval(r: &Rect) {
    crate::main_thread::assert_main("quickdraw::paint_oval");
    unsafe { sys::PaintOval(&r.0 as *const sys::Rect) }
}

/// Erase an oval (fill with background pattern) on the current port.
///
/// **Note:** Prefer using [`GraphicsPen::erase_oval`](crate::quickdraw::GraphicsPen::erase_oval)
/// for explicit port management.
#[inline]
pub fn erase_oval(r: &Rect) {
    crate::main_thread::assert_main("quickdraw::erase_oval");
    unsafe { sys::EraseOval(&r.0 as *const sys::Rect) }
}

/// Invert the pixels in an oval on the current port.
///
/// **Note:** Prefer using [`GraphicsPen::invert_oval`](crate::quickdraw::GraphicsPen::invert_oval)
/// for explicit port management.
#[inline]
pub fn invert_oval(r: &Rect) {
    crate::main_thread::assert_main("quickdraw::invert_oval");
    unsafe { sys::InvertOval(&r.0 as *const sys::Rect) }
}

/// Fill an oval with the specified pattern.
#[inline]
pub fn fill_oval(r: &Rect, pat: &Pattern) {
    crate::main_thread::assert_main("quickdraw::fill_oval");
    unsafe { sys::FillOval(&r.0 as *const sys::Rect, &pat.0 as *const sys::Pattern) }
}

// ============================================================================
// Round rectangle operations
// ============================================================================

/// Draw the outline of a round rectangle.
#[inline]
pub fn frame_round_rect(r: &Rect, oval_width: i16, oval_height: i16) {
    crate::main_thread::assert_main("quickdraw::frame_round_rect");
    unsafe { sys::FrameRoundRect(&r.0 as *const sys::Rect, oval_width, oval_height) }
}

/// Paint a round rectangle with the current pen pattern.
#[inline]
pub fn paint_round_rect(r: &Rect, oval_width: i16, oval_height: i16) {
    crate::main_thread::assert_main("quickdraw::paint_round_rect");
    unsafe { sys::PaintRoundRect(&r.0 as *const sys::Rect, oval_width, oval_height) }
}

/// Erase a round rectangle (fill with background pattern).
#[inline]
pub fn erase_round_rect(r: &Rect, oval_width: i16, oval_height: i16) {
    crate::main_thread::assert_main("quickdraw::erase_round_rect");
    unsafe { sys::EraseRoundRect(&r.0 as *const sys::Rect, oval_width, oval_height) }
}

/// Invert the pixels in a round rectangle.
#[inline]
pub fn invert_round_rect(r: &Rect, oval_width: i16, oval_height: i16) {
    crate::main_thread::assert_main("quickdraw::invert_round_rect");
    unsafe { sys::InvertRoundRect(&r.0 as *const sys::Rect, oval_width, oval_height) }
}

/// Fill a round rectangle with the specified pattern.
#[inline]
pub fn fill_round_rect(r: &Rect, oval_width: i16, oval_height: i16, pat: &Pattern) {
    crate::main_thread::assert_main("quickdraw::fill_round_rect");
    unsafe {
        sys::FillRoundRect(
            &r.0 as *const sys::Rect,
            oval_width,
            oval_height,
            &pat.0 as *const sys::Pattern,
        )
    }
}

// ============================================================================
// Clipping
// ============================================================================

/// Set the clipping rectangle.
#[inline]
pub fn clip_rect(r: &Rect) {
    crate::main_thread::assert_main("quickdraw::clip_rect");
    unsafe { sys::ClipRect(&r.0 as *const sys::Rect as *mut sys::Rect) }
}

// ============================================================================
// Transfer mode constants
// ============================================================================

/// Copy source pixels directly.
pub const SRC_COPY: i16 = 0;
/// OR source with destination.
pub const SRC_OR: i16 = 1;
/// XOR source with destination.
pub const SRC_XOR: i16 = 2;
/// BIC (bit clear) source with destination.
pub const SRC_BIC: i16 = 3;
/// Copy pattern directly.
pub const PAT_COPY: i16 = 8;
/// OR pattern with destination.
pub const PAT_OR: i16 = 9;
/// XOR pattern with destination.
pub const PAT_XOR: i16 = 10;
/// BIC pattern with destination.
pub const PAT_BIC: i16 = 11;

/// True when the pixel at (`h`, `v`), in the current port's local
/// coordinates, is black (`GetPixel`; on a color screen: not the
/// background). For a program that checks what it drew.
#[inline]
pub fn get_pixel(h: i16, v: i16) -> bool {
    crate::main_thread::assert_main("quickdraw::get_pixel");
    unsafe { sys::GetPixel(h, v) != 0 }
}

/// Inverts the pixels of a rectangle (`InverRect`).
#[inline]
pub fn invert_rect(r: &Rect) {
    crate::main_thread::assert_main("quickdraw::invert_rect");
    unsafe { sys::InvertRect(&r.0) }
}

/// Runs `draw` with the current port's drawing kept inside `rect`; the port's
/// clipping is put back after it, also when `draw` panics. `draw` has to
/// leave the port current that it began with: in another one's place that
/// port stays clipped, since it may be gone. With too little memory to
/// remember the clipping, `draw` runs unclipped.
#[inline]
pub fn with_clip<R>(rect: &Rect, draw: impl FnOnce() -> R) -> R {
    crate::main_thread::assert_main("quickdraw::with_clip");
    struct Restore(sys::GrafPtr, sys::RgnHandle);
    impl Drop for Restore {
        fn drop(&mut self) {
            // SAFETY: the region is ours. The clipping is put back only in
            // the port it is from.
            unsafe {
                let mut port: sys::GrafPtr = core::ptr::null_mut();
                sys::GetPort(&mut port);
                if port == self.0 {
                    sys::SetClip(self.1);
                }
                sys::DisposeRgn(self.1);
            }
        }
    }
    // SAFETY: a port is current once QuickDraw is started; the region is new.
    let _restore = unsafe {
        let before = crate::mem::guarded(|| sys::NewRgn());
        if before.is_null() {
            return draw();
        }
        let mut port: sys::GrafPtr = core::ptr::null_mut();
        sys::GetPort(&mut port);
        sys::GetClip(before);
        Restore(port, before)
    };
    clip_rect(rect);
    draw()
}

/// Shows `rect` as selected, in the highlight color the user has chosen
/// (black and white on a Mac without Color QuickDraw). The same again takes
/// it back.
#[inline]
pub fn highlight_rect(rect: &Rect) {
    crate::main_thread::assert_main("quickdraw::highlight_rect");
    if crate::compat::has_color_quickdraw() {
        // SAFETY: with this bit of `HiliteMode` clear, the next inversion
        // swaps the background and the highlight color, and sets it again.
        unsafe { sys::LMSetHiliteMode(sys::LMGetHiliteMode() & 0x7F) };
    }
    invert_rect(rect);
}

/// The color the user has chosen for selected text (black on a Mac without
/// Color QuickDraw).
#[inline]
pub fn highlight_color() -> super::RGBColor {
    crate::main_thread::assert_main("quickdraw::highlight_color");
    if !crate::compat::has_color_quickdraw() {
        return super::RGBColor::new(0, 0, 0);
    }
    // SAFETY: a low-memory global of Color QuickDraw.
    let color = unsafe { sys::LMGetHiliteRGB() };
    super::RGBColor::new(color.red, color.green, color.blue)
}

/// The color of a pixel of the current port, in its (local) coordinates;
/// black or white without Color QuickDraw.
#[inline]
pub fn pixel_color(h: i16, v: i16) -> super::RGBColor {
    crate::main_thread::assert_main("quickdraw::pixel_color");
    let level = if get_pixel(h, v) { 0 } else { 0xFFFF };
    let mut color = super::RGBColor::new(level, level, level);
    if crate::compat::has_color_quickdraw() {
        // SAFETY: a place for the result.
        unsafe { sys::GetCPixel(h as _, v as _, color.as_mut_ptr()) };
    }
    color
}
