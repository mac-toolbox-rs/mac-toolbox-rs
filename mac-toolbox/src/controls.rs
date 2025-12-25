//! Control Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for the Control Manager API.
//!
//! # Control Types
//!
//! This module uses a Handle + Id pattern for safety:
//!
//! - [`ControlHandle`]: Non-Copy ownership token
//! - [`ControlId`]: Copy identifier from events, for comparison only
//!
//! # Control-Window Relationship
//!
//! Controls belong to windows and are automatically disposed when their
//! owning window closes. This means:
//!
//! - You do NOT need to dispose controls manually (unless explicitly needed)
//! - When you close a window, all its controls become invalid
//! - Store `Option<ControlHandle>` and set to `None` when window closes
//!
//! # Standard Control Types
//!
//! | Control | Proc ID | Description |
//! |---------|---------|-------------|
//! | Push Button | 0 | Standard click button |
//! | Check Box | 1 | Toggle with checkmark |
//! | Radio Button | 2 | Mutually exclusive selection |
//! | Scroll Bar | 16 | Vertical or horizontal scrollbar |
//! | Popup Menu | 1008 | Drop-down menu control |
//!
//! # Example
//!
//! ```rust,ignore
//! struct MyApp {
//!     window: Option<WindowHandle>,
//!     ok_button: Option<ControlHandle>,
//! }
//!
//! // Handle click
//! if let Some(hit) = ctx.find_control(&window, local_pt) {
//!     if hit.track(local_pt) != 0 {
//!         if self.ok_button == hit.control {
//!             // OK button was clicked
//!         }
//!     }
//! }
//!
//! // Close window - clear control refs first
//! fn close_window(&mut self, ctx: &mut EventContext) {
//!     self.ok_button = None;  // Controls auto-dispose with window
//!     ctx.close_window(self.window.take().unwrap());
//! }
//! ```

use crate::quickdraw::Point;
use crate::sys;

// ============================================================================
// Control Procedure IDs
// ============================================================================

/// Standard control procedure IDs.
pub mod proc_id {
    /// Push button - standard click button.
    pub const PUSH_BUTTON: i16 = 0;
    /// Check box - toggle control with checkmark.
    pub const CHECK_BOX: i16 = 1;
    /// Radio button - mutually exclusive selection.
    pub const RADIO_BUTTON: i16 = 2;
    /// Use window font for button text (add to other proc IDs).
    pub const USE_WFONT: i16 = 8;
    /// Scroll bar - vertical or horizontal.
    pub const SCROLL_BAR: i16 = 16;
    /// Popup menu control (System 7+).
    pub const POPUP_MENU: i16 = 1008;
}

// ============================================================================
// Control Part Codes
// ============================================================================

/// Control part codes returned by FindControl and TrackControl.
pub mod part_code {
    /// No part hit (miss).
    pub const NONE: i16 = 0;
    /// Push button or simple control.
    pub const BUTTON: i16 = 10;
    /// Check box control.
    pub const CHECK_BOX: i16 = 11;
    /// Up arrow of scroll bar.
    pub const UP_BUTTON: i16 = 20;
    /// Down arrow of scroll bar.
    pub const DOWN_BUTTON: i16 = 21;
    /// Page-up region of scroll bar.
    pub const PAGE_UP: i16 = 22;
    /// Page-down region of scroll bar.
    pub const PAGE_DOWN: i16 = 23;
    /// Indicator/thumb of scroll bar.
    pub const INDICATOR: i16 = 129;
    /// Alias for indicator.
    pub const THUMB: i16 = 129;
    /// Inactive (dimmed) control.
    pub const INACTIVE: i16 = 255;
}

// ============================================================================
// ControlId - Copy identifier from events
// ============================================================================

/// A control identifier for event handling.
///
/// `ControlId` is a lightweight, `Copy` type used to identify controls during
/// event processing. It contains the raw control handle for comparison purposes.
///
/// Use `ControlId` to:
/// - Compare against your stored `ControlHandle` to identify which control was clicked
/// - Perform temporary operations on the control
///
/// `ControlId` does NOT represent ownership.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ControlId(sys::ControlHandle);

impl ControlId {
    /// Create a ControlId from a raw handle.
    #[inline]
    pub(crate) fn from_raw(handle: sys::ControlHandle) -> Self {
        Self(handle)
    }

    /// Get the raw ControlHandle.
    #[inline]
    pub fn as_raw(&self) -> sys::ControlHandle {
        self.0
    }

    /// Get the control's current value.
    #[inline]
    pub fn value(&self) -> i16 {
        unsafe { sys::GetControlValue(self.0) }
    }

    /// Set the control's value.
    #[inline]
    pub fn set_value(&self, value: i16) {
        unsafe { sys::SetControlValue(self.0, value) }
    }

    /// Get the control's minimum value.
    #[inline]
    pub fn min(&self) -> i16 {
        unsafe { sys::GetControlMinimum(self.0) }
    }

    /// Set the control's minimum value.
    #[inline]
    pub fn set_min(&self, min: i16) {
        unsafe { sys::SetControlMinimum(self.0, min) }
    }

    /// Get the control's maximum value.
    #[inline]
    pub fn max(&self) -> i16 {
        unsafe { sys::GetControlMaximum(self.0) }
    }

    /// Set the control's maximum value.
    #[inline]
    pub fn set_max(&self, max: i16) {
        unsafe { sys::SetControlMaximum(self.0, max) }
    }

    /// Show the control.
    #[inline]
    pub fn show(&self) {
        unsafe { sys::ShowControl(self.0) }
    }

    /// Hide the control.
    #[inline]
    pub fn hide(&self) {
        unsafe { sys::HideControl(self.0) }
    }

    /// Draw this control.
    #[inline]
    pub fn draw(&self) {
        unsafe { sys::Draw1Control(self.0) }
    }

    /// Highlight the control.
    ///
    /// Common values:
    /// - 0: Normal (no highlight)
    /// - 1-253: Various highlight states
    /// - 254: Inactive but still tracks
    /// - 255: Inactive (dimmed)
    #[inline]
    pub fn hilite(&self, part: i16) {
        unsafe { sys::HiliteControl(self.0, part) }
    }

    /// Enable the control (remove highlight).
    #[inline]
    pub fn enable(&self) {
        unsafe { sys::HiliteControl(self.0, 0) }
    }

    /// Disable the control (dim it).
    #[inline]
    pub fn disable(&self) {
        unsafe { sys::HiliteControl(self.0, 255) }
    }

    /// Track a click in the control.
    ///
    /// This handles mouse tracking until the button is released.
    /// Returns the part code where the mouse was released, or 0 if
    /// the mouse was released outside the control.
    ///
    /// Uses -1 as the actionProc to invoke the control's built-in
    /// action procedure. This is required for popup menus and scroll bars.
    #[inline]
    pub fn track(&self, start: Point) -> i16 {
        // Pass -1 as actionProc to use the control's built-in action procedure.
        // This is required for popup menus and other controls that handle their own tracking.
        unsafe { sys::TrackControl(self.0, start.to_sys(), -1isize as *mut _) }
    }

    /// Test which part of the control contains a point.
    #[inline]
    pub fn test(&self, point: Point) -> i16 {
        unsafe { sys::TestControl(self.0, point.to_sys()) }
    }

    /// Move the control to a new location.
    #[inline]
    pub fn move_to(&self, h: i16, v: i16) {
        unsafe { sys::MoveControl(self.0, h, v) }
    }

    /// Resize the control.
    #[inline]
    pub fn resize(&self, width: i16, height: i16) {
        unsafe { sys::SizeControl(self.0, width, height) }
    }

    /// Set the control's reference constant (user data).
    #[inline]
    pub fn set_ref_con(&self, data: i32) {
        unsafe { sys::SetControlReference(self.0, data) }
    }

    /// Get the control's reference constant (user data).
    #[inline]
    pub fn get_ref_con(&self) -> i32 {
        unsafe { sys::GetControlReference(self.0) }
    }

    /// Toggle a checkbox or radio button.
    ///
    /// Flips the value between 0 and 1.
    #[inline]
    pub fn toggle(&self) {
        let new_val = if self.value() == 0 { 1 } else { 0 };
        self.set_value(new_val);
    }

    /// Check if a checkbox or radio button is selected.
    #[inline]
    pub fn is_checked(&self) -> bool {
        self.value() != 0
    }
}

// ============================================================================
// ControlHandle - Ownership token (NOT Copy)
// ============================================================================

/// An ownership handle to a control.
///
/// `ControlHandle` represents ownership of a control. It is intentionally NOT `Copy`
/// to enable compile-time safety.
///
/// # Important: Window Ownership
///
/// Controls are automatically disposed when their owning window closes.
/// You do NOT need to manually dispose controls in most cases. When the
/// window closes, set your stored `Option<ControlHandle>` to `None`.
///
/// # Example
///
/// ```rust,ignore
/// struct MyApp {
///     main_window: Option<WindowHandle>,
///     ok_button: Option<ControlHandle>,
///     cancel_button: Option<ControlHandle>,
/// }
///
/// impl MyApp {
///     fn close_window(&mut self, ctx: &mut EventContext) {
///         // Controls are auto-disposed with the window - just clear references
///         self.ok_button = None;
///         self.cancel_button = None;
///         ctx.close_window(self.main_window.take().unwrap());
///     }
/// }
/// ```
#[derive(Debug)]
#[repr(transparent)]
pub struct ControlHandle(sys::ControlHandle);

impl ControlHandle {
    /// Create a ControlHandle from a raw pointer.
    #[inline]
    pub(crate) fn new(handle: sys::ControlHandle) -> Self {
        Self(handle)
    }

    /// Get the raw ControlHandle.
    #[inline]
    pub fn as_raw(&self) -> sys::ControlHandle {
        self.0
    }

    /// Get a ControlId for this handle (for comparison purposes).
    #[inline]
    pub fn id(&self) -> ControlId {
        ControlId(self.0)
    }

    // Delegate all operations to ControlId methods

    /// Get the control's current value.
    #[inline]
    pub fn value(&self) -> i16 {
        self.id().value()
    }

    /// Set the control's value.
    #[inline]
    pub fn set_value(&self, value: i16) {
        self.id().set_value(value)
    }

    /// Get the control's minimum value.
    #[inline]
    pub fn min(&self) -> i16 {
        self.id().min()
    }

    /// Set the control's minimum value.
    #[inline]
    pub fn set_min(&self, min: i16) {
        self.id().set_min(min)
    }

    /// Get the control's maximum value.
    #[inline]
    pub fn max(&self) -> i16 {
        self.id().max()
    }

    /// Set the control's maximum value.
    #[inline]
    pub fn set_max(&self, max: i16) {
        self.id().set_max(max)
    }

    /// Show the control.
    #[inline]
    pub fn show(&self) {
        self.id().show()
    }

    /// Hide the control.
    #[inline]
    pub fn hide(&self) {
        self.id().hide()
    }

    /// Draw this control.
    #[inline]
    pub fn draw(&self) {
        self.id().draw()
    }

    /// Highlight the control.
    #[inline]
    pub fn hilite(&self, part: i16) {
        self.id().hilite(part)
    }

    /// Enable the control.
    #[inline]
    pub fn enable(&self) {
        self.id().enable()
    }

    /// Disable the control (dim it).
    #[inline]
    pub fn disable(&self) {
        self.id().disable()
    }

    /// Track a click in the control.
    #[inline]
    pub fn track(&self, start: Point) -> i16 {
        self.id().track(start)
    }

    /// Test which part of the control contains a point.
    #[inline]
    pub fn test(&self, point: Point) -> i16 {
        self.id().test(point)
    }

    /// Move the control to a new location.
    #[inline]
    pub fn move_to(&self, h: i16, v: i16) {
        self.id().move_to(h, v)
    }

    /// Resize the control.
    #[inline]
    pub fn resize(&self, width: i16, height: i16) {
        self.id().resize(width, height)
    }

    /// Set the control's reference constant.
    #[inline]
    pub fn set_ref_con(&self, data: i32) {
        self.id().set_ref_con(data)
    }

    /// Get the control's reference constant.
    #[inline]
    pub fn get_ref_con(&self) -> i32 {
        self.id().get_ref_con()
    }

    /// Toggle a checkbox or radio button.
    #[inline]
    pub fn toggle(&self) {
        self.id().toggle()
    }

    /// Check if a checkbox or radio button is selected.
    #[inline]
    pub fn is_checked(&self) -> bool {
        self.id().is_checked()
    }
}

// PartialEq implementations for ControlHandle <-> ControlId comparison
impl PartialEq<ControlId> for ControlHandle {
    fn eq(&self, other: &ControlId) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<ControlHandle> for ControlId {
    fn eq(&self, other: &ControlHandle) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<ControlId> for Option<ControlHandle> {
    fn eq(&self, other: &ControlId) -> bool {
        match self {
            Some(handle) => handle.0 == other.0,
            None => false,
        }
    }
}

impl PartialEq<Option<ControlHandle>> for ControlId {
    fn eq(&self, other: &Option<ControlHandle>) -> bool {
        match other {
            Some(handle) => self.0 == handle.0,
            None => false,
        }
    }
}

// ============================================================================
// Control trait
// ============================================================================

/// Trait for types that can provide control operations.
pub trait Control {
    /// Get the raw system control handle.
    fn as_raw(&self) -> sys::ControlHandle;
}

impl Control for ControlHandle {
    fn as_raw(&self) -> sys::ControlHandle {
        self.0
    }
}

impl Control for ControlId {
    fn as_raw(&self) -> sys::ControlHandle {
        self.0
    }
}

impl Control for &ControlHandle {
    fn as_raw(&self) -> sys::ControlHandle {
        self.0
    }
}

impl Control for &ControlId {
    fn as_raw(&self) -> sys::ControlHandle {
        self.0
    }
}

// ============================================================================
// FindControl result type
// ============================================================================

/// Result of finding a control at a point.
#[derive(Clone, Copy, Debug)]
pub struct ControlHit {
    /// The control that was hit.
    pub control: ControlId,
    /// The part of the control that was hit.
    pub part: i16,
}

impl ControlHit {
    /// Track the control click until the mouse is released.
    ///
    /// Returns the final part code (or 0 if released outside).
    #[inline]
    pub fn track(self, start: Point) -> i16 {
        self.control.track(start)
    }

    /// Check if the hit was on the button part of a simple control.
    #[inline]
    pub fn is_button(&self) -> bool {
        self.part == part_code::BUTTON
    }

    /// Check if the hit was on a scroll bar arrow.
    #[inline]
    pub fn is_arrow(&self) -> bool {
        self.part == part_code::UP_BUTTON || self.part == part_code::DOWN_BUTTON
    }

    /// Check if the hit was on a scroll bar page region.
    #[inline]
    pub fn is_page(&self) -> bool {
        self.part == part_code::PAGE_UP || self.part == part_code::PAGE_DOWN
    }

    /// Check if the hit was on the scroll bar thumb.
    #[inline]
    pub fn is_thumb(&self) -> bool {
        self.part == part_code::THUMB
    }
}
