//! Window Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for the Window Manager API.

use crate::quickdraw::Rect;
use crate::strings::pstr;
use crate::sys;
use core::ptr;

/// Window procedure IDs for standard window types.
pub mod proc_id {
    /// Standard document window with title bar, close box, and drag region.
    pub const DOCUMENT_PROC: i16 = 0;
    /// Document window with zoom box.
    pub const DOCUMENT_ZOOM_PROC: i16 = 8;
    /// Plain dialog box (no title bar).
    pub const D_BOX_PROC: i16 = 1;
    /// Dialog with shadow.
    pub const PLAIN_D_BOX_PROC: i16 = 2;
    /// Alert box (thick border).
    pub const ALT_D_BOX_PROC: i16 = 3;
    /// No-grow document window.
    pub const NO_GROW_DOC_PROC: i16 = 4;
    /// Movable modal dialog.
    pub const MOVABLE_D_BOX_PROC: i16 = 5;
    /// Zoomable no-grow document.
    pub const ZOOM_NO_GROW: i16 = 12;
    /// Rounded corner window.
    pub const R_DOC_PROC: i16 = 16;
}

/// A window handle.
///
/// This is a thin wrapper around `WindowRef` that provides safe methods
/// for window operations. The window is NOT automatically disposed when
/// this struct is dropped - use [`dispose`](Window::dispose) explicitly.
#[derive(Clone, Copy)]
pub struct Window(sys::WindowRef);

impl Window {
    /// Create a new window.
    ///
    /// # Arguments
    /// * `bounds` - The window's content region bounds in global coordinates
    /// * `title` - The window title (Pascal string)
    /// * `visible` - Whether the window is initially visible
    /// * `proc_id` - Window definition ID (see [`proc_id`] module)
    /// * `go_away` - Whether the window has a close box
    ///
    /// # Returns
    /// `Some(Window)` on success, `None` if window creation failed.
    ///
    /// # Safety
    /// The Window Manager must be initialized via [`init_windows`] before calling this.
    pub fn new(
        bounds: &Rect,
        title: &pstr,
        visible: bool,
        proc_id: i16,
        go_away: bool,
    ) -> Option<Self> {
        let window_ref = unsafe {
            sys::NewWindow(
                ptr::null_mut(),            // wStorage - let system allocate
                &bounds.0 as *const sys::Rect,
                title.as_ptr(),
                if visible { 1 } else { 0 },
                proc_id,
                -1i32 as sys::WindowRef,    // behind = -1 means frontmost
                if go_away { 1 } else { 0 },
                0,                          // refCon
            )
        };

        if window_ref.is_null() {
            None
        } else {
            Some(Window(window_ref))
        }
    }

    /// Create a Window from a raw WindowRef pointer.
    ///
    /// # Safety
    /// The caller must ensure the pointer is valid.
    #[inline]
    pub fn from_ptr(ptr: sys::WindowRef) -> Self {
        Window(ptr)
    }

    /// Get the raw WindowRef pointer.
    #[inline]
    pub fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }

    /// Show the window.
    #[inline]
    pub fn show(&self) {
        unsafe { sys::ShowWindow(self.0) }
    }

    /// Hide the window.
    #[inline]
    pub fn hide(&self) {
        unsafe { sys::HideWindow(self.0) }
    }

    /// Select this window (bring to front and activate).
    #[inline]
    pub fn select(&self) {
        unsafe { sys::SelectWindow(self.0) }
    }

    /// Bring window to front without activating.
    #[inline]
    pub fn bring_to_front(&self) {
        unsafe { sys::BringToFront(self.0) }
    }

    /// Set this window as the current graphics port for drawing.
    ///
    /// After calling this, QuickDraw operations will draw into this window.
    /// In Classic Mac OS, a WindowPtr is the same as a GrafPtr.
    #[inline]
    pub fn set_port(&self) {
        // In Classic Mac OS (non-Carbon), WindowPtr == GrafPtr
        // so we can call SetPort directly
        unsafe { sys::SetPort(self.0) }
    }

    /// Set the window's title.
    #[inline]
    pub fn set_title(&self, title: &pstr) {
        unsafe { sys::SetWTitle(self.0, title.as_ptr()) }
    }

    /// Set the window's reference constant (user data).
    #[inline]
    pub fn set_ref_con(&self, data: i32) {
        unsafe { sys::SetWRefCon(self.0, data) }
    }

    /// Get the window's reference constant (user data).
    #[inline]
    pub fn get_ref_con(&self) -> i32 {
        unsafe { sys::GetWRefCon(self.0) }
    }

    /// Begin an update operation.
    ///
    /// Call this at the start of handling an update event.
    /// This sets the visible region to the update region.
    #[inline]
    pub fn begin_update(&self) {
        unsafe { sys::BeginUpdate(self.0) }
    }

    /// End an update operation.
    ///
    /// Call this after drawing in response to an update event.
    #[inline]
    pub fn end_update(&self) {
        unsafe { sys::EndUpdate(self.0) }
    }

    /// Draw the grow icon in the lower-right corner.
    #[inline]
    pub fn draw_grow_icon(&self) {
        unsafe { sys::DrawGrowIcon(self.0) }
    }

    /// Dispose of the window and free its memory.
    ///
    /// After calling this, the Window handle is invalid and must not be used.
    #[inline]
    pub fn dispose(self) {
        unsafe { sys::DisposeWindow(self.0) }
    }
}

/// Initialize the Window Manager.
///
/// This must be called before creating any windows, typically after
/// [`init_graf`](crate::quickdraw::init_graf).
#[inline]
pub fn init_windows() {
    unsafe { sys::InitWindows() }
}

/// Get the frontmost window.
///
/// Returns `None` if there are no windows.
#[inline]
pub fn front_window() -> Option<Window> {
    let ptr = unsafe { sys::FrontWindow() };
    if ptr.is_null() {
        None
    } else {
        Some(Window(ptr))
    }
}
