//! Window Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for the Window Manager API.
//!
//! # Window Types
//!
//! This module uses a Handle + Id pattern for lifetime safety:
//!
//! - [`WindowHandle`]: Non-Copy ownership token, consumed when closing
//! - [`WindowId`]: Copy identifier from events, for comparison only
//! - [`OwnedBWWindow`]: Owned black-and-white window (legacy, RAII)
//! - [`BWWindowRef`]: Non-owning black-and-white window reference (legacy)
//!
//! # Lifetime Safety
//!
//! The pattern ensures compile-time safety against use-after-close:
//!
//! ```rust,ignore
//! // Create window - returns non-Copy WindowHandle
//! let handle = ctx.create_window(&bounds, p!("Test"), true).unwrap();
//! handle.show();
//!
//! // Events return WindowId for comparison
//! match event.parse() {
//!     Event::Update(id) => {
//!         if self.main_window == id {  // Compare handle to id
//!             self.draw_main(&mut ctx);
//!         }
//!     }
//!     _ => {}
//! }
//!
//! // Closing consumes the handle - can't use it after!
//! ctx.close_window(handle);  // handle is moved
//! // handle.show();  // ERROR: use of moved value
//! ```
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::app::{MacApp, EventContext};
//! use mac_toolbox::p;
//! use mac_toolbox::quickdraw::Rect;
//!
//! struct MyApp {
//!     main_window: Option<WindowHandle>,
//! }
//!
//! impl MyApp {
//!     fn close_requested(&mut self, id: WindowId, ctx: &mut EventContext) {
//!         if self.main_window == id {
//!             // Take the handle out of Option and close it
//!             ctx.close_window(self.main_window.take().unwrap());
//!         }
//!     }
//! }
//! ```

use crate::quickdraw::Rect;
use crate::strings::pstr;
use crate::sys;
use core::ptr;

// ============================================================================
// Window trait - unified interface for window types
// ============================================================================

/// Trait for types that can provide window operations.
///
/// This trait is implemented by [`WindowHandle`] and [`WindowId`],
/// allowing APIs to accept any window type uniformly.
///
/// # Example
///
/// ```rust,ignore
/// fn draw_to_window(window: &impl Window, ctx: &mut EventContext) {
///     let port = ctx.set_port(window);
///     port.frame_rect(&bounds);
/// }
///
/// // Works with handles and ids
/// draw_to_window(&handle, ctx);
/// draw_to_window(&id, ctx);
/// ```
pub trait Window {
    /// Get the raw system window pointer.
    fn as_ptr(&self) -> sys::WindowRef;

    /// Draw all controls in this window.
    #[inline]
    fn draw_controls(&self) {
        unsafe { sys::DrawControls(self.as_ptr()) }
    }
}

/// Trait for types that can provide a black-and-white window reference (legacy).
pub trait BWWindow {
    /// Get the underlying black-and-white window reference.
    fn as_ref(&self) -> BWWindowRef;

    /// Get the raw system window pointer.
    fn as_ptr(&self) -> sys::WindowRef;
}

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

// ============================================================================
// BWWindowRef - Non-owning black-and-white window reference (legacy)
// ============================================================================

/// A non-owning reference to a black-and-white window (legacy).
///
/// For most Mac OS 8/9 applications, use [`WindowRef`] instead, which
/// supports Color QuickDraw.
///
/// It can outlive its window (it is `Copy`, and [`OwnedBWWindow`] disposes of
/// the window when dropped): as with [`WindowId`], each method does nothing
/// once the window is closed, and [`BWWindow::as_ptr`] panics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BWWindowRef(sys::WindowRef);

impl BWWindowRef {
    /// Create a BWWindowRef from a raw pointer.
    ///
    /// # Safety
    /// The pointer must be an open window from the Toolbox that stays open
    /// while the reference is used: every method reads through it.
    #[inline]
    pub unsafe fn from_ptr(ptr: sys::WindowRef) -> Self {
        crate::main_thread::assert_main("windows::BWWindowRef::from_ptr");
        BWWindowRef(ptr)
    }

    /// Get the raw WindowRef pointer.
    #[inline]
    pub fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }

    /// Show the window.
    #[inline]
    pub fn show(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::ShowWindow(w) }
    }

    /// Hide the window.
    #[inline]
    pub fn hide(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::HideWindow(w) }
    }

    /// Select this window (bring to front and activate).
    #[inline]
    pub fn select(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::SelectWindow(w) }
    }

    /// Bring window to front without activating.
    #[inline]
    pub fn bring_to_front(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::BringToFront(w) }
    }

    /// Set this window as the current graphics port.
    #[inline]
    pub fn set_port_internal(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::SetPort(w) }
    }

    /// Set the window's title. `false`, and the title unchanged, when the
    /// heap has no room for it and for redrawing the frame, or in the
    /// low-space state (`mem::low_space`).
    #[inline]
    pub fn set_title(&self, title: &pstr) -> bool {
        let Some(w) = self.open() else { return Default::default() };
        set_window_title(w, title)
    }

    /// Set the window's reference constant (user data).
    #[inline]
    pub fn set_ref_con(&self, data: i32) {
        let Some(w) = self.open() else { return };
        unsafe { sys::SetWRefCon(w, data) }
    }

    /// Get the window's reference constant (user data).
    #[inline]
    pub fn get_ref_con(&self) -> i32 {
        let Some(w) = self.open() else { return Default::default() };
        unsafe { sys::GetWRefCon(w) }
    }

    /// Begin an update operation.
    #[inline]
    pub fn begin_update(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::BeginUpdate(w) }
    }

    /// End an update operation.
    #[inline]
    pub fn end_update(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::EndUpdate(w) }
    }

    /// Draw the grow icon in the lower-right corner.
    #[inline]
    pub fn draw_grow_icon(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::DrawGrowIcon(w) }
    }

    /// Drag the window, following the mouse until released.
    #[inline]
    pub fn drag(&self, start: crate::quickdraw::Point, bounds: &Rect) {
        let Some(w) = self.open() else { return };
        unsafe { sys::DragWindow(w, start.to_sys(), &bounds.0) }
    }

    /// Track a click in the grow box and return the new size.
    #[inline]
    pub fn grow(&self, start: crate::quickdraw::Point, size_limits: &Rect) -> (i16, i16) {
        let Some(w) = self.open() else { return Default::default() };
        let result = unsafe { sys::GrowWindow(w, start.to_sys(), &size_limits.0) };
        let width = (result & 0xFFFF) as i16;
        let height = ((result >> 16) & 0xFFFF) as i16;
        (width, height)
    }

    /// Resize the window to the specified dimensions.
    #[inline]
    pub fn size(&self, width: i16, height: i16, update: bool) {
        let Some(w) = self.open() else { return };
        unsafe { sys::SizeWindow(w, width, height, if update { 1 } else { 0 }) }
    }

    /// Zoom the window in or out.
    #[inline]
    pub fn zoom(&self, part_code: i16, front: bool) {
        let Some(w) = self.open() else { return };
        // The 64K ROM has no zoom box (ZoomWindow, A83A): nothing to do.
        if crate::compat::is_64k_rom() {
            return;
        }
        unsafe { sys::ZoomWindow(w, part_code, if front { 1 } else { 0 }) }
    }

    /// Invalidate a rectangle in the window, adding it to the update region.
    #[inline]
    pub fn inval_rect(&self, rect: &Rect) {
        if self.open().is_none() {
            return;
        }
        self.set_port_internal();
        unsafe { sys::InvalRect(&rect.0) }
    }

    /// Track a click in the close box until the mouse is released.
    #[inline]
    pub fn track_go_away(&self, start: crate::quickdraw::Point) -> bool {
        let Some(w) = self.open() else { return Default::default() };
        unsafe { sys::TrackGoAway(w, start.to_sys()) != 0 }
    }

    /// Track a click in the zoom box until the mouse is released.
    ///
    /// Returns true if the mouse was released inside the zoom box.
    /// The `part_code` should be the part code from FindWindow (inZoomIn or inZoomOut).
    #[inline]
    pub fn track_box(&self, start: crate::quickdraw::Point, part_code: i16) -> bool {
        let Some(w) = self.open() else { return Default::default() };
        // The 64K ROM has no zoom box (TrackBox, A83B).
        if crate::compat::is_64k_rom() {
            return false;
        }
        unsafe { sys::TrackBox(w, start.to_sys(), part_code) != 0 }
    }
}

impl BWWindow for BWWindowRef {
    #[inline]
    fn as_ref(&self) -> BWWindowRef {
        *self
    }

    /// The window; panics when it has been closed (see [`BWWindowRef`]).
    #[track_caller]
    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.open().expect("BWWindowRef: the window is closed")
    }
}

impl BWWindow for &BWWindowRef {
    #[inline]
    fn as_ref(&self) -> BWWindowRef {
        **self
    }

    #[inline]
    #[track_caller]
    fn as_ptr(&self) -> sys::WindowRef {
        BWWindow::as_ptr(*self)
    }
}

// ============================================================================
// BWWindow - Owning black-and-white window handle (legacy)
// ============================================================================

/// An owned black-and-white window that is automatically disposed when dropped (legacy).
///
/// For most Mac OS 8/9 applications, use color windows via [`EventContext`] instead,
/// which support Color QuickDraw.
pub struct OwnedBWWindow(sys::WindowRef);

impl OwnedBWWindow {
    /// Takes ownership of a window the Window Manager has made, which is
    /// disposed when the value is dropped. For `mac_toolbox_core`'s
    /// `WindowTemplate::create_bw`.
    ///
    /// # Safety
    /// `ptr` must be a live, non-null window that nothing else disposes.
    #[doc(hidden)]
    #[inline]
    pub unsafe fn from_raw(ptr: sys::WindowRef) -> Self {
        OwnedBWWindow(ptr)
    }

    /// Create a new black-and-white window.
    ///
    /// # Panics
    /// Panics if window creation fails.
    pub fn new(bounds: &Rect, title: &pstr, visible: bool, proc_id: i16, go_away: bool) -> Self {
        Self::try_new(bounds, title, visible, proc_id, go_away).expect("Failed to create window")
    }

    /// Try to create a new black-and-white window.
    ///
    /// Returns `None` if window creation failed.
    pub fn try_new(
        bounds: &Rect,
        title: &pstr,
        visible: bool,
        proc_id: i16,
        go_away: bool,
    ) -> Option<Self> {
        crate::main_thread::assert_main("windows::OwnedBWWindow::try_new");
        if !crate::mem::has_room_for_window(proc_id, title.len()) {
            return None;
        }
        let window_ref = unsafe {
            sys::NewWindow(
                ptr::null_mut(),
                &bounds.0 as *const sys::Rect,
                title.as_ptr(),
                if visible { 1 } else { 0 },
                proc_id,
                -1i32 as sys::WindowRef,
                if go_away { 1 } else { 0 },
                0,
            )
        };

        if window_ref.is_null() {
            None
        } else {
            Some(OwnedBWWindow(window_ref))
        }
    }

    /// Get a non-owning reference to this window.
    #[inline]
    pub fn as_ref(&self) -> BWWindowRef {
        BWWindowRef(self.0)
    }

    /// Convert this owned window into a non-owning reference.
    ///
    /// **Warning**: After calling this, the window will NOT be automatically disposed.
    /// You must manually dispose it or it will leak.
    #[inline]
    pub fn into_ref(self) -> BWWindowRef {
        let ptr = self.0;
        core::mem::forget(self); // Prevent Drop from running
        BWWindowRef(ptr)
    }

    /// Get the raw WindowRef pointer.
    #[inline]
    pub fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }

    // Delegate all operations to the inner BWWindowRef

    /// Show the window.
    #[inline]
    pub fn show(&self) {
        self.as_ref().show()
    }

    /// Hide the window.
    #[inline]
    pub fn hide(&self) {
        self.as_ref().hide()
    }

    /// Select this window (bring to front and activate).
    #[inline]
    pub fn select(&self) {
        self.as_ref().select()
    }

    /// Bring window to front without activating.
    #[inline]
    pub fn bring_to_front(&self) {
        self.as_ref().bring_to_front()
    }

    /// Set the window's title; see [`BWWindowRef::set_title`].
    #[inline]
    pub fn set_title(&self, title: &pstr) -> bool {
        self.as_ref().set_title(title)
    }

    /// Set the window's reference constant (user data).
    #[inline]
    pub fn set_ref_con(&self, data: i32) {
        self.as_ref().set_ref_con(data)
    }

    /// Get the window's reference constant (user data).
    #[inline]
    pub fn get_ref_con(&self) -> i32 {
        self.as_ref().get_ref_con()
    }

    /// Begin an update operation.
    #[inline]
    pub fn begin_update(&self) {
        self.as_ref().begin_update()
    }

    /// End an update operation.
    #[inline]
    pub fn end_update(&self) {
        self.as_ref().end_update()
    }

    /// Draw the grow icon in the lower-right corner.
    #[inline]
    pub fn draw_grow_icon(&self) {
        self.as_ref().draw_grow_icon()
    }

    /// Drag the window, following the mouse until released.
    #[inline]
    pub fn drag(&self, start: crate::quickdraw::Point, bounds: &Rect) {
        self.as_ref().drag(start, bounds)
    }

    /// Track a click in the grow box and return the new size.
    #[inline]
    pub fn grow(&self, start: crate::quickdraw::Point, size_limits: &Rect) -> (i16, i16) {
        self.as_ref().grow(start, size_limits)
    }

    /// Resize the window to the specified dimensions.
    #[inline]
    pub fn size(&self, width: i16, height: i16, update: bool) {
        self.as_ref().size(width, height, update)
    }

    /// Zoom the window in or out.
    #[inline]
    pub fn zoom(&self, part_code: i16, front: bool) {
        self.as_ref().zoom(part_code, front)
    }

    /// Invalidate a rectangle in the window, adding it to the update region.
    #[inline]
    pub fn inval_rect(&self, rect: &Rect) {
        self.as_ref().inval_rect(rect)
    }

    /// Track a click in the close box until the mouse is released.
    #[inline]
    pub fn track_go_away(&self, start: crate::quickdraw::Point) -> bool {
        self.as_ref().track_go_away(start)
    }

    /// Track a click in the zoom box until the mouse is released.
    #[inline]
    pub fn track_box(&self, start: crate::quickdraw::Point, part_code: i16) -> bool {
        self.as_ref().track_box(start, part_code)
    }
}

impl Drop for OwnedBWWindow {
    fn drop(&mut self) {
        crate::mem::__before_dispose();
        unsafe { sys::DisposeWindow(self.0) }
    }
}

impl core::fmt::Debug for OwnedBWWindow {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("OwnedBWWindow").field(&self.0).finish()
    }
}

impl BWWindow for OwnedBWWindow {
    #[inline]
    fn as_ref(&self) -> BWWindowRef {
        OwnedBWWindow::as_ref(self)
    }

    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

impl BWWindow for &OwnedBWWindow {
    #[inline]
    fn as_ref(&self) -> BWWindowRef {
        OwnedBWWindow::as_ref(*self)
    }

    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

// ============================================================================
// WindowId - Copy identifier from events
// ============================================================================

/// A window identifier returned from events.
///
/// `WindowId` is a lightweight, `Copy` type used to identify windows in event
/// handling. It contains the raw window pointer for comparison purposes only.
///
/// Use `WindowId` to:
/// - Compare against your stored `WindowHandle` to identify which window received an event
/// - Perform temporary operations on the window (show, hide, draw, etc.)
///
/// `WindowId` does NOT represent ownership - you cannot close a window with just an ID.
/// To close a window, you need the owning `WindowHandle`.
///
/// **An id can outlive its window** (it is `Copy`): each method first checks
/// that the window is still open (in the Window Manager's window list), and
/// for a closed one does nothing (a method that gives a value gives 0, false
/// or `(0, 0)`); [`Window::as_ptr`], through which every call that takes a
/// `Window` reaches it, panics. [`is_open`](Self::is_open) asks. A window
/// opened later may have the same address, and then the old id names it.
///
/// # Example
///
/// ```rust,ignore
/// match event.parse() {
///     Event::Update(id) => {
///         // Compare id to your stored handle
///         if self.main_window == id {
///             self.draw_main(ctx);
///         }
///     }
///     _ => {}
/// }
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct WindowId(sys::WindowRef);

impl WindowId {
    /// Create a WindowId from a raw pointer.
    ///
    /// This is used internally when returning window identifiers from events.
    ///
    /// # Safety
    /// The pointer must be an open window from the Toolbox (or the desk
    /// accessory's window an event names): every method reads through it.
    #[inline]
    pub unsafe fn from_ptr(ptr: sys::WindowRef) -> Self {
        crate::main_thread::assert_main("windows::WindowId::from_ptr");
        Self(ptr)
    }

    /// Get the raw WindowRef pointer.
    #[inline]
    pub fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }

    /// Show the window.
    #[inline]
    pub fn show(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::ShowWindow(w) }
    }

    /// Hide the window.
    #[inline]
    pub fn hide(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::HideWindow(w) }
    }

    /// Select this window (bring to front and activate).
    #[inline]
    pub fn select(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::SelectWindow(w) }
    }

    /// Bring window to front without activating.
    #[inline]
    pub fn bring_to_front(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::BringToFront(w) }
    }

    /// Set this window as the current graphics port.
    #[inline]
    pub fn set_port_internal(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::SetPort(w) }
    }

    /// Set the window's title. `false`, and the title unchanged, when the
    /// heap has no room for it and for redrawing the frame, or in the
    /// low-space state (`mem::low_space`).
    #[inline]
    pub fn set_title(&self, title: &pstr) -> bool {
        let Some(w) = self.open() else { return Default::default() };
        set_window_title(w, title)
    }

    /// Set the window's reference constant (user data).
    #[inline]
    pub fn set_ref_con(&self, data: i32) {
        let Some(w) = self.open() else { return };
        unsafe { sys::SetWRefCon(w, data) }
    }

    /// Get the window's reference constant (user data).
    #[inline]
    pub fn get_ref_con(&self) -> i32 {
        let Some(w) = self.open() else { return Default::default() };
        unsafe { sys::GetWRefCon(w) }
    }

    /// Begin an update operation.
    #[inline]
    pub fn begin_update(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::BeginUpdate(w) }
    }

    /// End an update operation.
    #[inline]
    pub fn end_update(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::EndUpdate(w) }
    }

    /// Draw the grow icon in the lower-right corner.
    #[inline]
    pub fn draw_grow_icon(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::DrawGrowIcon(w) }
    }

    /// Drag the window, following the mouse until released.
    #[inline]
    pub fn drag(&self, start: crate::quickdraw::Point, bounds: &Rect) {
        let Some(w) = self.open() else { return };
        unsafe { sys::DragWindow(w, start.to_sys(), &bounds.0) }
    }

    /// Track a click in the grow box and return the new size.
    #[inline]
    pub fn grow(&self, start: crate::quickdraw::Point, size_limits: &Rect) -> (i16, i16) {
        let Some(w) = self.open() else { return Default::default() };
        let result = unsafe { sys::GrowWindow(w, start.to_sys(), &size_limits.0) };
        let width = (result & 0xFFFF) as i16;
        let height = ((result >> 16) & 0xFFFF) as i16;
        (width, height)
    }

    /// Resize the window to the specified dimensions.
    #[inline]
    pub fn size(&self, width: i16, height: i16, update: bool) {
        let Some(w) = self.open() else { return };
        unsafe { sys::SizeWindow(w, width, height, if update { 1 } else { 0 }) }
    }

    /// Zoom the window in or out.
    #[inline]
    pub fn zoom(&self, part_code: i16, front: bool) {
        let Some(w) = self.open() else { return };
        // The 64K ROM has no zoom box (ZoomWindow, A83A): nothing to do.
        if crate::compat::is_64k_rom() {
            return;
        }
        unsafe { sys::ZoomWindow(w, part_code, if front { 1 } else { 0 }) }
    }

    /// Invalidate a rectangle in the window, adding it to the update region.
    #[inline]
    pub fn inval_rect(&self, rect: &Rect) {
        if self.open().is_none() {
            return;
        }
        self.set_port_internal();
        unsafe { sys::InvalRect(&rect.0) }
    }

    /// Track a click in the close box until the mouse is released.
    #[inline]
    pub fn track_go_away(&self, start: crate::quickdraw::Point) -> bool {
        let Some(w) = self.open() else { return Default::default() };
        unsafe { sys::TrackGoAway(w, start.to_sys()) != 0 }
    }

    /// Track a click in the zoom box until the mouse is released.
    ///
    /// Returns true if the mouse was released inside the zoom box.
    /// The `part_code` should be the part code from FindWindow (inZoomIn or inZoomOut).
    #[inline]
    pub fn track_box(&self, start: crate::quickdraw::Point, part_code: i16) -> bool {
        let Some(w) = self.open() else { return Default::default() };
        // The 64K ROM has no zoom box (TrackBox, A83B).
        if crate::compat::is_64k_rom() {
            return false;
        }
        unsafe { sys::TrackBox(w, start.to_sys(), part_code) != 0 }
    }

    /// Draw all controls in this window.
    #[inline]
    pub fn draw_controls(&self) {
        let Some(w) = self.open() else { return };
        unsafe { sys::DrawControls(w) }
    }
}

impl Window for WindowId {
    /// The window; panics when it has been closed (see [`WindowId`]), as
    /// everything that takes a `Window` uses the pointer.
    #[track_caller]
    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.open().expect("WindowId: the window is closed")
    }
}

impl Window for &WindowId {
    #[track_caller]
    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        Window::as_ptr(*self)
    }
}

// ============================================================================
// WindowHandle - Ownership token (NOT Copy)
// ============================================================================

/// An ownership handle to a window.
///
/// `WindowHandle` represents ownership of a window. It is intentionally NOT `Copy`
/// to enable compile-time lifetime safety - when you close a window, the handle
/// is consumed and cannot be used again.
///
/// Store `Option<WindowHandle>` in your application state, then use `.take()`
/// when closing to consume the handle.
///
/// # Operations
///
/// `WindowHandle` provides all window operations (show, hide, drag, etc.).
/// For event-driven code, compare your handle against the [`WindowId`] from events
/// using the `==` operator.
///
/// # Example
///
/// ```rust,ignore
/// struct MyApp {
///     main_window: Option<WindowHandle>,
/// }
///
/// impl MyApp {
///     fn close_requested(&mut self, id: WindowId, ctx: &mut EventContext) {
///         // Compare handle to event id
///         if self.main_window == id {
///             // Take ownership and close
///             ctx.close_window(self.main_window.take().unwrap());
///         }
///     }
/// }
/// ```
#[derive(Debug)]
#[repr(transparent)]
pub struct WindowHandle(sys::WindowRef);

impl WindowHandle {
    /// Create a WindowHandle from a raw pointer: the handle owns the window
    /// and disposes of it when dropped.
    ///
    /// # Safety
    /// The pointer must be a valid WindowRef from the Toolbox that nothing
    /// else owns (a window just made): it is disposed of when the handle is
    /// dropped, and every method reads through it.
    #[inline]
    pub unsafe fn new(ptr: sys::WindowRef) -> Self {
        crate::main_thread::assert_main("windows::WindowHandle::new");
        Self(ptr)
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

    /// Set this window as the current graphics port.
    #[inline]
    pub fn set_port_internal(&self) {
        unsafe { sys::SetPort(self.0) }
    }

    /// Set the window's title. `false`, and the title unchanged, when the
    /// heap has no room for it and for redrawing the frame, or in the
    /// low-space state (`mem::low_space`).
    #[inline]
    pub fn set_title(&self, title: &pstr) -> bool {
        set_window_title(self.0, title)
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
    #[inline]
    pub fn begin_update(&self) {
        unsafe { sys::BeginUpdate(self.0) }
    }

    /// End an update operation.
    #[inline]
    pub fn end_update(&self) {
        unsafe { sys::EndUpdate(self.0) }
    }

    /// Draw the grow icon in the lower-right corner.
    #[inline]
    pub fn draw_grow_icon(&self) {
        unsafe { sys::DrawGrowIcon(self.0) }
    }

    /// Drag the window, following the mouse until released.
    #[inline]
    pub fn drag(&self, start: crate::quickdraw::Point, bounds: &Rect) {
        unsafe { sys::DragWindow(self.0, start.to_sys(), &bounds.0) }
    }

    /// Track a click in the grow box and return the new size.
    #[inline]
    pub fn grow(&self, start: crate::quickdraw::Point, size_limits: &Rect) -> (i16, i16) {
        let result = unsafe { sys::GrowWindow(self.0, start.to_sys(), &size_limits.0) };
        let width = (result & 0xFFFF) as i16;
        let height = ((result >> 16) & 0xFFFF) as i16;
        (width, height)
    }

    /// Resize the window to the specified dimensions.
    #[inline]
    pub fn size(&self, width: i16, height: i16, update: bool) {
        unsafe { sys::SizeWindow(self.0, width, height, if update { 1 } else { 0 }) }
    }

    /// Zoom the window in or out.
    #[inline]
    pub fn zoom(&self, part_code: i16, front: bool) {
        // The 64K ROM has no zoom box (ZoomWindow, A83A): nothing to do.
        if crate::compat::is_64k_rom() {
            return;
        }
        unsafe { sys::ZoomWindow(self.0, part_code, if front { 1 } else { 0 }) }
    }

    /// Invalidate a rectangle in the window, adding it to the update region.
    #[inline]
    pub fn inval_rect(&self, rect: &Rect) {
        self.set_port_internal();
        unsafe { sys::InvalRect(&rect.0) }
    }

    /// Track a click in the close box until the mouse is released.
    #[inline]
    pub fn track_go_away(&self, start: crate::quickdraw::Point) -> bool {
        unsafe { sys::TrackGoAway(self.0, start.to_sys()) != 0 }
    }

    /// Track a click in the zoom box until the mouse is released.
    ///
    /// Returns true if the mouse was released inside the zoom box.
    /// The `part_code` should be the part code from FindWindow (inZoomIn or inZoomOut).
    #[inline]
    pub fn track_box(&self, start: crate::quickdraw::Point, part_code: i16) -> bool {
        // The 64K ROM has no zoom box (TrackBox, A83B).
        if crate::compat::is_64k_rom() {
            return false;
        }
        unsafe { sys::TrackBox(self.0, start.to_sys(), part_code) != 0 }
    }

    /// Draw all controls in this window.
    #[inline]
    pub fn draw_controls(&self) {
        unsafe { sys::DrawControls(self.0) }
    }

    /// Get a WindowId for this handle (for comparison purposes).
    #[inline]
    pub fn id(&self) -> WindowId {
        WindowId(self.0)
    }
}

// PartialEq implementations for WindowHandle <-> WindowId comparison
impl PartialEq<WindowId> for WindowHandle {
    fn eq(&self, other: &WindowId) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<WindowHandle> for WindowId {
    fn eq(&self, other: &WindowHandle) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<WindowId> for Option<WindowHandle> {
    fn eq(&self, other: &WindowId) -> bool {
        match self {
            Some(handle) => handle.0 == other.0,
            None => false,
        }
    }
}

impl PartialEq<Option<WindowHandle>> for WindowId {
    fn eq(&self, other: &Option<WindowHandle>) -> bool {
        match other {
            Some(handle) => self.0 == handle.0,
            None => false,
        }
    }
}

impl Window for WindowHandle {
    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

impl Window for &WindowHandle {
    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}


// ============================================================================
// Module-level functions
// ============================================================================

/// Initialize the Window Manager.
///
/// This must be called before creating any windows, typically after
/// [`init_graf`](crate::quickdraw::init_graf). With the feature `std` it is
/// [`crate::init::init_windows`], which starts the Window Manager once only.
#[inline]
pub fn init_windows() {
    crate::main_thread::assert_main("windows::init_windows");
    #[cfg(not(feature = "std"))]
    unsafe {
        sys::InitWindows()
    }
    #[cfg(feature = "std")]
    crate::init::init_windows()
}

/// Get the frontmost window.
///
/// Returns `None` if there are no windows.
///
/// Returns a [`WindowId`] since the caller doesn't own the window.
#[inline]
pub fn front_window() -> Option<WindowId> {
    crate::main_thread::assert_main("windows::front_window");
    let ptr = unsafe { sys::FrontWindow() };
    if ptr.is_null() {
        None
    } else {
        // Safety: `FrontWindow` gives an open window.
        Some(unsafe { WindowId::from_ptr(ptr) })
    }
}

// ============================================================================
// Standalone window functions (for use without the framework)
// ============================================================================

/// Create a new color window without using the framework.
///
/// This is a simple wrapper around NewCWindow for apps that don't need
/// the full EventContext/MacApp framework. The window is created invisibly;
/// call `show()` to display it.
///
/// # Arguments
///
/// * `bounds` - The window's bounding rectangle in global coordinates
/// * `title` - The window's title (Pascal string)
/// * `go_away` - Whether to include a close box
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_core::init;
/// use mac_toolbox_core::windows::new_color_window;
/// use mac_toolbox_core::quickdraw::Rect;
/// use mac_toolbox_core::p;
///
/// init::init_all();
/// let bounds = Rect::new(50, 50, 300, 400);
/// let window = new_color_window(&bounds, p!("My Window"), true).unwrap();
/// window.show();
/// ```
pub fn new_color_window(bounds: &Rect, title: &pstr, go_away: bool) -> Option<WindowHandle> {
    crate::main_thread::assert_main("windows::new_color_window");
    let ptr = unsafe {
        crate::compat::new_cwindow(
            ptr::null_mut(),
            &bounds.0,
            title.as_ptr(),
            0, // initially invisible
            proc_id::DOCUMENT_PROC,
            -1i32 as sys::WindowRef,
            if go_away { 1 } else { 0 },
            0,
        )
    };
    if ptr.is_null() {
        None
    } else {
        Some(unsafe { WindowHandle::new(ptr) })
    }
}

/// Close a window and dispose its memory.
///
/// This consumes the WindowHandle, ensuring it cannot be used after closing.
///
/// # Example
///
/// ```rust,ignore
/// let window = new_color_window(&bounds, p!("Test"), true).unwrap();
/// window.show();
/// // ... use the window ...
/// close_window(window);  // window is consumed, cannot be used after this
/// ```
pub fn close_window(handle: WindowHandle) {
    crate::main_thread::assert_main("windows::close_window");
    crate::mem::__before_dispose();
    unsafe { sys::DisposeWindow(handle.as_ptr()) }
}

/// `SetWTitle`, after a room check: the title's handle grows and the
/// window's frame is drawn again (regions). At the end (see the crate's note
/// on panic locations).
#[inline]
fn set_window_title(window: sys::WindowRef, title: &pstr) -> bool {
    if !crate::mem::has_room(title.len() + 512) {
        return false;
    }
    unsafe { sys::SetWTitle(window, title.as_ptr()) };
    true
}

// ============================================================================
// Is a window still open? (At the end: see the crate's note on panic
// locations.)
// ============================================================================

/// True while `window` is one of the program's open windows: in the Window
/// Manager's window list (`WindowList`, hidden windows and dialogs included).
/// A window id is `Copy` and can outlive its window; this is how its methods
/// know. Reads nothing through `window`.
#[inline]
pub fn is_open(window: sys::WindowRef) -> bool {
    crate::main_thread::assert_main("windows::is_open");
    if window.is_null() {
        return false;
    }
    // Safety: the list's records are the Window Manager's live windows.
    let mut each = unsafe { sys::LMGetWindowList() };
    while !each.is_null() {
        if each as sys::WindowRef == window {
            return true;
        }
        each = unsafe { (*each).nextWindow };
    }
    false
}

/// True while `control` is a control of one of the program's open windows:
/// in the control list of a window in the window list. Closing a window
/// disposes of its controls, and a control handle (`Copy` ids and the
/// handles in `mac_toolbox_core::controls`) can outlive it; this is how their
/// methods know. Reads nothing through `control`.
#[inline]
pub fn is_live_control(control: sys::ControlHandle) -> bool {
    crate::main_thread::assert_main("windows::is_live_control");
    if control.is_null() {
        return false;
    }
    // Safety: the window list and each window's control list are the
    // Toolbox's live records; nothing here moves memory.
    unsafe {
        let mut window = sys::LMGetWindowList();
        while !window.is_null() {
            let mut each = (*window).controlList;
            while !each.is_null() {
                if each == control {
                    return true;
                }
                each = (**each).nextControl;
            }
            window = (*window).nextWindow;
        }
    }
    false
}

mod open_impls {
    use super::*;

    impl WindowId {
        /// True while the window is open (see [`is_open`]).
        #[inline]
        pub fn is_open(&self) -> bool {
            is_open(self.0)
        }

        /// The window, while it is open.
        #[inline]
        pub(super) fn open(&self) -> Option<sys::WindowRef> {
            if is_open(self.0) { Some(self.0) } else { None }
        }
    }

    impl BWWindowRef {
        /// True while the window is open (see [`is_open`]).
        #[inline]
        pub fn is_open(&self) -> bool {
            is_open(self.0)
        }

        /// The window, while it is open.
        #[inline]
        pub(super) fn open(&self) -> Option<sys::WindowRef> {
            if is_open(self.0) { Some(self.0) } else { None }
        }
    }
}

// ============================================================================
// A window's content rectangle (at the end: see the crate's note on panic
// locations.)
// ============================================================================

mod port_rect_impls {
    use super::*;

    impl WindowId {
        /// The window's content area in its own (local) coordinates: its
        /// port's `portRect`. It changes when the window is resized or
        /// zoomed, so read it again then. An empty rectangle once the
        /// window is closed.
        #[inline]
        pub fn port_rect(&self) -> Rect {
            match self.open() {
                // Safety: an open window's record; its port comes first.
                Some(w) => Rect(unsafe { (*(w as sys::GrafPtr)).portRect }),
                None => Rect::new(0, 0, 0, 0),
            }
        }

        /// Move the window so that its content's top left corner is at
        /// (`h`, `v`) on the screen (`MoveWindow`), its size unchanged.
        #[inline]
        pub fn move_to(&self, h: i16, v: i16) {
            let Some(w) = self.open() else { return };
            unsafe { sys::MoveWindow(w, h, v, 0) }
        }
    }

    impl WindowHandle {
        /// The window's content area in its own (local) coordinates (see
        /// [`WindowId::port_rect`]).
        #[inline]
        pub fn port_rect(&self) -> Rect {
            self.id().port_rect()
        }

        /// Move the window on the screen (see [`WindowId::move_to`]).
        #[inline]
        pub fn move_to(&self, h: i16, v: i16) {
            self.id().move_to(h, v)
        }
    }
}

// ============================================================================
// The grow box alone (at the end, for the same reason).
// ============================================================================

mod grow_box_impls {
    use super::*;

    impl WindowId {
        /// Draw the window's grow box without the lines that
        /// [`draw_grow_icon`](Self::draw_grow_icon) draws for scroll bars
        /// along the right and bottom edges: for a window that has none, or
        /// only one. The current port and its clipping are kept.
        #[inline]
        pub fn draw_grow_box(&self) {
            let Some(w) = self.open() else { return };
            let content = self.port_rect();
            let corner = Rect::new(content.bottom() - 15, content.right() - 15, content.bottom(), content.right());
            // Safety: an open window; the region is this function's own.
            unsafe {
                let mut port: sys::GrafPtr = core::ptr::null_mut();
                sys::GetPort(&mut port);
                sys::SetPort(w as _);
                let clip = crate::mem::program_alloc(core::ptr::null_mut(), || sys::NewRgn());
                if !clip.is_null() {
                    sys::GetClip(clip);
                    sys::ClipRect(corner.as_ptr() as *mut _);
                    sys::DrawGrowIcon(w);
                    sys::SetClip(clip);
                    sys::DisposeRgn(clip);
                }
                sys::SetPort(port);
            }
        }
    }

    impl WindowHandle {
        /// Draw the window's grow box without the lines for scroll bars (see
        /// [`WindowId::draw_grow_box`]).
        #[inline]
        pub fn draw_grow_box(&self) {
            self.id().draw_grow_box()
        }
    }
}

// Palettes (added at the end)
pub mod floating;

// ============================================================================
// Where the zoom box takes a window (at the end, for the same reason).
// ============================================================================

mod zoomed_impls {
    use super::*;

    impl WindowId {
        /// Sets where a click in the zoom box takes the window: the place of
        /// its content on the screen. Without this it is the whole screen,
        /// also where the program has tools of its own. Does nothing and
        /// gives `false` for a window without a zoom box.
        pub fn set_zoomed_bounds(&self, bounds: &Rect) -> bool {
            let Some(window) = self.open() else { return false };
            // Safety: an open window's record. With a zoom box its data is a
            // `WStateData`, two rectangles of which the second is this one
            // and is the program's to set; the size is checked.
            unsafe {
                let peek = window as sys::WindowPeek;
                let data = (*peek).dataHandle as *mut *mut sys::Rect;
                if (*peek).spareFlag == 0 || data.is_null() || (*data).is_null() || sys::GetHandleSize(data as _) < 16 {
                    return false;
                }
                (*data).add(1).write(*bounds.as_ptr());
            }
            true
        }
    }
}
