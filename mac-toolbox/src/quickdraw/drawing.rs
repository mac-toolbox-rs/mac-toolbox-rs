//! QuickDraw drawing primitives.
//!
//! This module provides safe wrappers for QuickDraw's pen and shape drawing functions.

use super::types::Pattern;
use crate::sys;

/// A rectangle for QuickDraw operations.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect(pub(crate) sys::Rect);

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
}

/// A point for QuickDraw operations.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point(pub(crate) sys::Point);

impl Point {
    /// Create a new point.
    #[inline]
    pub const fn new(h: i16, v: i16) -> Self {
        Self(sys::Point { v, h })
    }

    /// Get the horizontal coordinate.
    #[inline]
    pub const fn h(&self) -> i16 {
        self.0.h
    }

    /// Get the vertical coordinate.
    #[inline]
    pub const fn v(&self) -> i16 {
        self.0.v
    }
}

// ============================================================================
// Rectangle utility functions
// ============================================================================

/// Shrink or expand a rectangle by the specified amounts.
///
/// Positive values shrink the rectangle (inset), negative values expand it.
#[inline]
pub fn inset_rect(r: &mut Rect, dh: i16, dv: i16) {
    unsafe { sys::InsetRect(&mut r.0 as *mut sys::Rect, dh, dv) }
}

/// Offset a rectangle by the specified amounts.
#[inline]
pub fn offset_rect(r: &mut Rect, dh: i16, dv: i16) {
    unsafe { sys::OffsetRect(&mut r.0 as *mut sys::Rect, dh, dv) }
}

/// Set a rectangle's coordinates.
#[inline]
pub fn set_rect(r: &mut Rect, left: i16, top: i16, right: i16, bottom: i16) {
    unsafe { sys::SetRect(&mut r.0 as *mut sys::Rect, left, top, right, bottom) }
}

// ============================================================================
// Pen operations
// ============================================================================

/// Move the pen to an absolute position without drawing.
#[inline]
pub fn move_to(h: i16, v: i16) {
    unsafe { sys::MoveTo(h, v) }
}

/// Move the pen by a relative offset without drawing.
#[inline]
pub fn move_by(dh: i16, dv: i16) {
    unsafe { sys::Move(dh, dv) }
}

/// Draw a line from the current pen position by a relative offset.
#[inline]
pub fn line(dh: i16, dv: i16) {
    unsafe { sys::Line(dh, dv) }
}

/// Draw a line from the current pen position to an absolute position.
#[inline]
pub fn line_to(h: i16, v: i16) {
    unsafe { sys::LineTo(h, v) }
}

/// Get the current pen position.
#[inline]
pub fn get_pen() -> Point {
    let mut pt = sys::Point { v: 0, h: 0 };
    unsafe { sys::GetPen(&mut pt) };
    Point(pt)
}

/// Set the pen size.
#[inline]
pub fn pen_size(width: i16, height: i16) {
    unsafe { sys::PenSize(width, height) }
}

/// Set the pen transfer mode.
#[inline]
pub fn pen_mode(mode: i16) {
    unsafe { sys::PenMode(mode) }
}

/// Set the pen pattern.
#[inline]
pub fn pen_pat(pat: &Pattern) {
    unsafe { sys::PenPat(&pat.0 as *const sys::Pattern) }
}

/// Reset the pen to its default state (1x1 size, black, patCopy mode).
#[inline]
pub fn pen_normal() {
    unsafe { sys::PenNormal() }
}

// ============================================================================
// Rectangle operations
// ============================================================================

/// Draw the outline of a rectangle.
#[inline]
pub fn frame_rect(r: &Rect) {
    unsafe { sys::FrameRect(&r.0 as *const sys::Rect) }
}

/// Paint a rectangle with the current pen pattern.
#[inline]
pub fn paint_rect(r: &Rect) {
    unsafe { sys::PaintRect(&r.0 as *const sys::Rect) }
}

/// Erase a rectangle (fill with background pattern).
#[inline]
pub fn erase_rect(r: &Rect) {
    unsafe { sys::EraseRect(&r.0 as *const sys::Rect) }
}

// ============================================================================
// Oval operations
// ============================================================================

/// Draw the outline of an oval inscribed in the given rectangle.
#[inline]
pub fn frame_oval(r: &Rect) {
    unsafe { sys::FrameOval(&r.0 as *const sys::Rect) }
}

/// Paint an oval with the current pen pattern.
#[inline]
pub fn paint_oval(r: &Rect) {
    unsafe { sys::PaintOval(&r.0 as *const sys::Rect) }
}

/// Erase an oval (fill with background pattern).
#[inline]
pub fn erase_oval(r: &Rect) {
    unsafe { sys::EraseOval(&r.0 as *const sys::Rect) }
}

/// Invert the pixels in an oval.
#[inline]
pub fn invert_oval(r: &Rect) {
    unsafe { sys::InvertOval(&r.0 as *const sys::Rect) }
}

/// Fill an oval with the specified pattern.
#[inline]
pub fn fill_oval(r: &Rect, pat: &Pattern) {
    unsafe { sys::FillOval(&r.0 as *const sys::Rect, &pat.0 as *const sys::Pattern) }
}

// ============================================================================
// Round rectangle operations
// ============================================================================

/// Draw the outline of a round rectangle.
#[inline]
pub fn frame_round_rect(r: &Rect, oval_width: i16, oval_height: i16) {
    unsafe { sys::FrameRoundRect(&r.0 as *const sys::Rect, oval_width, oval_height) }
}

/// Paint a round rectangle with the current pen pattern.
#[inline]
pub fn paint_round_rect(r: &Rect, oval_width: i16, oval_height: i16) {
    unsafe { sys::PaintRoundRect(&r.0 as *const sys::Rect, oval_width, oval_height) }
}

/// Erase a round rectangle (fill with background pattern).
#[inline]
pub fn erase_round_rect(r: &Rect, oval_width: i16, oval_height: i16) {
    unsafe { sys::EraseRoundRect(&r.0 as *const sys::Rect, oval_width, oval_height) }
}

/// Invert the pixels in a round rectangle.
#[inline]
pub fn invert_round_rect(r: &Rect, oval_width: i16, oval_height: i16) {
    unsafe { sys::InvertRoundRect(&r.0 as *const sys::Rect, oval_width, oval_height) }
}

/// Fill a round rectangle with the specified pattern.
#[inline]
pub fn fill_round_rect(r: &Rect, oval_width: i16, oval_height: i16, pat: &Pattern) {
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
    unsafe { sys::ClipRect(&r.0 as *const sys::Rect) }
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
