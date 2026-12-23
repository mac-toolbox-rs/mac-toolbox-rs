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
///
/// **It can outlive its control** (closing a window disposes of its
/// controls): each method first checks that the control is still in an open
/// window's control list, and for one that is gone does nothing (a method
/// that gives a value gives 0 or false). [`is_live`](Self::is_live) asks.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ControlId(sys::ControlHandle);

impl ControlId {
    /// Create a ControlId from a raw handle.
    ///
    /// # Safety
    /// The handle must be a control of an open window, from the Toolbox:
    /// every method reads or changes the control through it.
    #[inline]
    pub unsafe fn from_raw(handle: sys::ControlHandle) -> Self {
        crate::main_thread::assert_main("controls::ControlId::from_raw");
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
        let Some(w) = self.live() else { return Default::default() };
        unsafe { sys::GetControlValue(w) }
    }

    /// Set the control's value.
    #[inline]
    pub fn set_value(&self, value: i16) {
        let Some(w) = self.live() else { return };
        unsafe { sys::SetControlValue(w, value) }
    }

    /// Get the control's minimum value.
    #[inline]
    pub fn min(&self) -> i16 {
        let Some(w) = self.live() else { return Default::default() };
        unsafe { sys::GetControlMinimum(w) }
    }

    /// Set the control's minimum value.
    #[inline]
    pub fn set_min(&self, min: i16) {
        let Some(w) = self.live() else { return };
        unsafe { sys::SetControlMinimum(w, min) }
    }

    /// Get the control's maximum value.
    #[inline]
    pub fn max(&self) -> i16 {
        let Some(w) = self.live() else { return Default::default() };
        unsafe { sys::GetControlMaximum(w) }
    }

    /// Set the control's maximum value.
    #[inline]
    pub fn set_max(&self, max: i16) {
        let Some(w) = self.live() else { return };
        unsafe { sys::SetControlMaximum(w, max) }
    }

    /// Show the control.
    #[inline]
    pub fn show(&self) {
        let Some(w) = self.live() else { return };
        unsafe { sys::ShowControl(w) }
    }

    /// Hide the control.
    #[inline]
    pub fn hide(&self) {
        let Some(w) = self.live() else { return };
        unsafe { sys::HideControl(w) }
    }

    /// Draw this control.
    #[inline]
    pub fn draw(&self) {
        let Some(w) = self.live() else { return };
        // The 64K ROM has no Draw1Control (A96D): all the window's controls.
        if crate::compat::is_64k_rom() {
            unsafe { sys::DrawControls((**w).contrlOwner) };
            return;
        }
        unsafe { sys::Draw1Control(w) }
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
        let Some(w) = self.live() else { return };
        unsafe { sys::HiliteControl(w, part) }
    }

    /// Enable the control (remove highlight).
    #[inline]
    pub fn enable(&self) {
        let Some(w) = self.live() else { return };
        unsafe { sys::HiliteControl(w, 0) }
    }

    /// Disable the control (dim it).
    #[inline]
    pub fn disable(&self) {
        let Some(w) = self.live() else { return };
        unsafe { sys::HiliteControl(w, 255) }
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
        let Some(w) = self.live() else { return Default::default() };
        // Pass -1 as actionProc to use the control's built-in action procedure.
        // This is required for popup menus and other controls that handle their own tracking.
        unsafe { sys::TrackControl(w, start.to_sys(), -1isize as *mut _) }
    }

    /// Track a click in the control, calling `action` again and again while
    /// the mouse button is held in a part of it.
    ///
    /// `action` gets the control and the part the mouse is in now (0 when it
    /// has left the part that was clicked). It is an ordinary closure, so it
    /// can change the program's own state; no callback function or `unsafe`
    /// is needed.
    ///
    /// Use this for the arrows and page areas of a scroll bar; for a scroll
    /// bar as a whole, [`ControlHit::track_scroll`] does the stepping too.
    ///
    /// ```rust,ignore
    /// let mut repeats = 0;
    /// control.track_with(point, |control, part| {
    ///     if part == part_code::DOWN_BUTTON {
    ///         control.set_value(control.value() + 1);
    ///         repeats += 1;
    ///     }
    /// });
    /// ```
    #[inline]
    pub fn track_with(&self, start: Point, mut action: impl FnMut(ControlId, i16)) -> i16 {
        let Some(w) = self.live() else { return Default::default() };
        action::track(w, start, &mut action)
    }

    /// Test which part of the control contains a point.
    #[inline]
    pub fn test(&self, point: Point) -> i16 {
        let Some(w) = self.live() else { return Default::default() };
        unsafe { sys::TestControl(w, point.to_sys()) }
    }

    /// Move the control to a new location.
    #[inline]
    pub fn move_to(&self, h: i16, v: i16) {
        let Some(w) = self.live() else { return };
        unsafe { sys::MoveControl(w, h, v) }
    }

    /// Resize the control.
    #[inline]
    pub fn resize(&self, width: i16, height: i16) {
        let Some(w) = self.live() else { return };
        unsafe { sys::SizeControl(w, width, height) }
    }

    /// Set the control's reference constant (user data).
    #[inline]
    pub fn set_ref_con(&self, data: i32) {
        let Some(w) = self.live() else { return };
        unsafe { sys::SetControlReference(w, data) }
    }

    /// Get the control's reference constant (user data).
    #[inline]
    pub fn get_ref_con(&self) -> i32 {
        let Some(w) = self.live() else { return Default::default() };
        unsafe { sys::GetControlReference(w) }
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
/// window closes, set your stored `Option<ControlHandle>` to `None`. A
/// handle kept after that is harmless: its methods check that the control
/// still exists ([`is_live`](Self::is_live)) and do nothing (or give 0)
/// once it is gone, as [`ControlId`]'s do.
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
    /// Create a ControlHandle from a raw pointer: the handle owns the
    /// control and disposes of it when dropped.
    ///
    /// # Safety
    /// The handle must be a control just made by the Toolbox, of an open
    /// window, that nothing else owns: every method reads through it, and it
    /// is disposed of when the `ControlHandle` is dropped.
    #[inline]
    pub unsafe fn new(handle: sys::ControlHandle) -> Self {
        crate::main_thread::assert_main("controls::ControlHandle::new");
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

    /// Track a click in the control, calling `action` while the mouse button
    /// is held in a part of it. See [`ControlId::track_with`].
    #[inline]
    pub fn track_with(&self, start: Point, action: impl FnMut(ControlId, i16)) -> i16 {
        self.id().track_with(start, action)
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

    /// Track the click, calling `action` while the mouse button is held in a
    /// part of the control. See [`ControlId::track_with`].
    #[inline]
    pub fn track_with(self, start: Point, action: impl FnMut(ControlId, i16)) -> i16 {
        self.control.track_with(start, action)
    }

    /// Follow a click in a scroll bar until the mouse button is released.
    ///
    /// While the button is held in an arrow the value moves by `line`, and in
    /// a page area by `page`, again and again; a drag of the thumb sets the
    /// value when it is released. The Control Manager keeps the value between
    /// the control's minimum and maximum and redraws the thumb.
    ///
    /// `on_change` is called with the new value each time it changes, which
    /// is the place to scroll the window's contents.
    ///
    /// Returns the part the click ended in, or 0 if the mouse was released
    /// outside the part it started in.
    ///
    /// ```rust,ignore
    /// if let Some(hit) = windows.find_control(&window, point) {
    ///     if hit.control == self.scroll_bar {
    ///         hit.track_scroll(point, 1, 10, |value| self.top_line = value);
    ///     }
    /// }
    /// ```
    pub fn track_scroll(self, start: Point, line: i16, page: i16, mut on_change: impl FnMut(i16)) -> i16 {
        let control = self.control;
        if self.is_thumb() {
            // The Control Manager drags the thumb itself and sets the value.
            let Some(raw) = control.live() else { return 0 };
            let before = control.value();
            let part = action::track_plain(raw, start);
            let after = control.value();
            if after != before {
                on_change(after);
            }
            return part;
        }
        control.track_with(start, |control, part| {
            let step = match part {
                part_code::UP_BUTTON => -line,
                part_code::DOWN_BUTTON => line,
                part_code::PAGE_UP => -page,
                part_code::PAGE_DOWN => page,
                _ => return,
            };
            let before = control.value();
            control.set_value(before.saturating_add(step));
            let after = control.value();
            if after != before {
                on_change(after);
            }
        })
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

// ============================================================================
// Action procedures
// ============================================================================

/// How a Rust closure becomes a Control Manager action procedure.
///
/// `TrackControl` takes a function it calls while the mouse button is down.
/// There is one such function here for the whole program; it calls the closure
/// of the `track_with` call that is running. `TrackControl` returns before
/// `track_with` does, so the closure may borrow from its caller.
mod action {
    use super::ControlId;
    use crate::quickdraw::Point;
    use crate::sys;
    use core::ptr::{self, addr_of_mut};

    type Action = *mut (dyn FnMut(ControlId, i16) + 'static);

    /// The closure of the `track_with` call in progress, if any. Classic Mac
    /// OS runs one thing at a time, and the action procedure is only called
    /// from inside `TrackControl`, so this needs no lock.
    static mut CURRENT: Option<Action> = None;

    /// What `TrackControl` takes for `trampoline`: made once, on first use.
    static mut UPP: sys::ControlActionUPP = ptr::null_mut();

    unsafe extern "pascal" fn trampoline(control: sys::ControlHandle, part: i16) {
        // Taken out while it runs: if the closure tracks another control, the
        // two never share the slot.
        let slot = addr_of_mut!(CURRENT);
        if let Some(action) = (*slot).take() {
            (*action)(ControlId::from_raw(control), part);
            *slot = Some(action);
        }
    }

    /// Puts back the closure that was current before, when tracking ends.
    struct Restore(Option<Action>);

    impl Drop for Restore {
        fn drop(&mut self) {
            unsafe { *addr_of_mut!(CURRENT) = self.0 };
        }
    }

    pub(super) fn track(control: sys::ControlHandle, start: Point, action: &mut dyn FnMut(ControlId, i16)) -> i16 {
        unsafe {
            let upp = addr_of_mut!(UPP);
            if (*upp).is_null() {
                *upp = sys::NewControlActionUPP(Some(trampoline));
            }
            // Only the lifetime changes: the pointer is used during the
            // TrackControl call below and forgotten before this returns.
            let action: Action = core::mem::transmute(action as *mut dyn FnMut(ControlId, i16));
            let _restore = Restore(ptr::replace(addr_of_mut!(CURRENT), Some(action)));
            sys::TrackControl(control, start.to_sys(), *upp)
        }
    }

    /// Tracks with no action procedure at all, as the thumb of a scroll bar needs.
    pub(super) fn track_plain(control: sys::ControlHandle, start: Point) -> i16 {
        unsafe { sys::TrackControl(control, start.to_sys(), ptr::null_mut()) }
    }
}

// ============================================================================
// Making a control without the app framework. At the end (see the crate's
// note on panic locations).
// ============================================================================

mod create_impls {
    use super::*;

    impl ControlHandle {
        /// A new control in `window` (`NewControl`): `proc_id` is one of
        /// [`proc_id`]'s, `title` its text (empty for a scroll bar).
        /// `None` when there is no memory for it. The control belongs to
        /// the window and goes with it.
        #[allow(clippy::too_many_arguments)]
        #[inline]
        pub fn create(
            window: &impl crate::windows::Window,
            bounds: &crate::quickdraw::Rect,
            title: &crate::strings::pstr,
            visible: bool,
            value: i16,
            min: i16,
            max: i16,
            proc_id: i16,
        ) -> Option<ControlHandle> {
            crate::main_thread::assert_main("controls::ControlHandle::create");
            if !crate::mem::has_room_for_control(proc_id, title.len()) {
                return None;
            }
            let handle = unsafe {
                sys::NewControl(window.as_ptr(), &bounds.0, title.as_ptr(), visible as u8, value, min, max, proc_id, 0)
            };
            if handle.is_null() {
                None
            } else {
                Some(ControlHandle(handle))
            }
        }
    }
}

// ============================================================================
// Is a control still there? (At the end: see the crate's note on panic
// locations.)
// ============================================================================

mod live_impls {
    use super::*;

    impl ControlId {
        /// True while the control exists: it is in the control list of an
        /// open window (see `windows::is_live_control`). Closing a window
        /// disposes of its controls.
        #[inline]
        pub fn is_live(&self) -> bool {
            crate::windows::is_live_control(self.0)
        }

        /// The control, while it exists.
        #[inline]
        pub(super) fn live(&self) -> Option<sys::ControlHandle> {
            if self.is_live() { Some(self.0) } else { None }
        }
    }

    impl ControlHandle {
        /// True while the control exists (see [`ControlId::is_live`]): its
        /// window has not been closed, and it has not been disposed of.
        #[inline]
        pub fn is_live(&self) -> bool {
            crate::windows::is_live_control(self.0)
        }
    }
}

// ============================================================================
// A control's title, and a button pressed from the keyboard (at the end: see
// the crate's note on panic locations).
// ============================================================================

mod title_impls {
    use super::*;

    /// How long [`ControlId::flash`] shows the button pressed, in ticks:
    /// what Apple's own dialog filter uses.
    const FLASH_TICKS: i32 = 8;

    impl ControlId {
        /// Change the control's title and redraw it (`SetCTitle`). `false`,
        /// and nothing changed, when the control is gone, the heap has no
        /// room for the title, or in the low-space state.
        #[inline]
        pub fn set_title(&self, title: &crate::strings::pstr) -> bool {
            let Some(control) = self.live() else { return false };
            if !crate::mem::has_room(title.len() + 64) {
                return false;
            }
            unsafe { sys::SetControlTitle(control, title.as_ptr()) };
            true
        }

        /// Show a push button pressed for a moment, as the user expects when
        /// a key stands for a click in it. The program waits meanwhile (8
        /// ticks). `false`, and nothing drawn, for a control that is gone or
        /// dimmed: its key should then do nothing either.
        #[inline]
        pub fn flash(&self) -> bool {
            let Some(control) = self.live() else { return false };
            // Safety: a live control's record, read at once.
            if unsafe { (**control).contrlHilite } == part_code::INACTIVE as u8 {
                return false;
            }
            let mut end = 0;
            unsafe {
                sys::HiliteControl(control, part_code::BUTTON);
                sys::Delay(FLASH_TICKS, &mut end);
                sys::HiliteControl(control, 0);
            }
            true
        }
    }

    impl ControlHandle {
        /// Change the control's title (see [`ControlId::set_title`]).
        #[inline]
        pub fn set_title(&self, title: &crate::strings::pstr) -> bool {
            self.id().set_title(title)
        }

        /// Show a push button pressed for a moment (see
        /// [`ControlId::flash`]).
        #[inline]
        pub fn flash(&self) -> bool {
            self.id().flash()
        }
    }
}

mod default_impls {
    use super::*;

    mac_toolbox_base::__shared_calls! {
        Calls from b"\x0DAppearanceLib" {
            set_data = b"\x0ESetControlData": fn(sys::ControlHandle, i16, u32, i32, sys::Ptr) -> u32;
        }
    }

    impl ControlId {
        /// Gives a push button in a window the outline of the one that Return
        /// presses, or takes it away; the program handles the key. (In a
        /// dialog, `wait_for_item_or_key` does it.) `false`, and nothing
        /// changed, without the Appearance Manager (before Mac OS 8).
        pub fn set_default(&self, default: bool) -> bool {
            /// gestaltAppearanceExists
            const EXISTS: i32 = 1;
            const TAG: u32 = u32::from_be_bytes(*b"dflt");
            let Some(control) = self.live() else { return false };
            if crate::os::gestalt(*b"appr").is_none_or(|has| has & EXISTS == 0) {
                return false;
            }
            let mut on = default as sys::Boolean;
            let data: sys::Ptr = (&raw mut on).cast();
            // Safety: a live control, and the one byte the tag takes.
            #[cfg(not(target_arch = "m68k"))]
            let error = Calls::get().map_or(-1, |calls| unsafe { (calls.set_data)(control, 0, TAG, 1, data) } as i16);
            #[cfg(target_arch = "m68k")]
            let error = {
                let _ = Calls::get;
                unsafe { sys::SetControlData(control, 0, TAG as _, 1, data) }
            };
            error == 0
        }
    }

    impl ControlHandle {
        /// Give a push button the default button's outline (see
        /// [`ControlId::set_default`]).
        #[inline]
        pub fn set_default(&self, default: bool) -> bool {
            self.id().set_default(default)
        }
    }
}
