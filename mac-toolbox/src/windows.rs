//! Window Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for the Window Manager API.
//!
//! # Window Types
//!
//! There are two pairs of window types, distinguished by ownership:
//!
//! ## Owned Windows (auto-dispose on drop)
//! - [`Window`]: Owned color window (Color QuickDraw, the default for Mac OS 8/9)
//! - [`BWWindow`]: Owned black-and-white window (legacy)
//!
//! ## Borrowed Window References (do NOT dispose)
//! - [`WindowRef`]: Non-owning reference from events like `Update` or `find_window`
//! - [`BWWindowRef`]: Non-owning black-and-white window reference (legacy)
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::{MacApp, p};
//! use mac_toolbox::quickdraw::Rect;
//!
//! let mut app = MacApp::new().init_all();
//! let bounds = app.qd().screen_bounds().inset_by(50, 50);
//!
//! // Create an owned window - automatically disposed when dropped
//! let window = app.new_window(&bounds, p!("My Window"), true);
//!
//! // In event handling, you get WindowRef (borrowed, not owned)
//! app.run_with(1, |event, ctx| {
//!     if let Event::Update(window_ref) = event {
//!         // window_ref is a WindowRef - do NOT dispose it
//!         window_ref.begin_update();
//!         // ... draw ...
//!         window_ref.end_update();
//!     }
//!     ControlFlow::Continue
//! });
//! // `window` is automatically disposed here when it goes out of scope
//! ```

use crate::quickdraw::Rect;
use crate::strings::pstr;
use crate::sys;
use core::ptr;

// ============================================================================
// AsWindow trait - unified interface for window types
// ============================================================================

/// Trait for types that can provide a (color) window reference.
///
/// This trait is implemented by both owned windows ([`Window`])
/// and borrowed references ([`WindowRef`]), allowing APIs
/// to accept any window type uniformly.
///
/// # Example
///
/// ```rust,ignore
/// fn draw_to_window(window: impl AsWindow, ctx: &mut EventContext) {
///     let port = ctx.set_port(window);
///     port.frame_rect(&bounds);
/// }
///
/// // Works with both owned and borrowed windows
/// draw_to_window(&my_owned_window, ctx);
/// draw_to_window(window_ref_from_event, ctx);
/// ```
pub trait AsWindow {
    /// Get the underlying window reference.
    fn as_window(&self) -> WindowRef;

    /// Get the raw system window pointer.
    fn as_ptr(&self) -> sys::WindowRef;
}

/// Trait for types that can provide a black-and-white window reference (legacy).
pub trait AsBWWindow {
    /// Get the underlying black-and-white window reference.
    fn as_bw_window(&self) -> BWWindowRef;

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BWWindowRef(sys::WindowRef);

impl BWWindowRef {
    /// Create a BWWindowRef from a raw pointer.
    #[inline]
    pub fn from_ptr(ptr: sys::WindowRef) -> Self {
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
    pub(crate) fn set_port_internal(&self) {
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
        unsafe { sys::TrackBox(self.0, start.to_sys(), part_code) != 0 }
    }
}

impl AsBWWindow for BWWindowRef {
    #[inline]
    fn as_bw_window(&self) -> BWWindowRef {
        *self
    }

    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

impl AsBWWindow for &BWWindowRef {
    #[inline]
    fn as_bw_window(&self) -> BWWindowRef {
        **self
    }

    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

// ============================================================================
// BWWindow - Owning black-and-white window handle (legacy)
// ============================================================================

/// An owned black-and-white window that is automatically disposed when dropped (legacy).
///
/// For most Mac OS 8/9 applications, use [`Window`] instead, which
/// creates a color window supporting Color QuickDraw.
pub struct BWWindow(sys::WindowRef);

impl BWWindow {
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
            Some(BWWindow(window_ref))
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

    /// Set the window's title.
    #[inline]
    pub fn set_title(&self, title: &pstr) {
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

impl Drop for BWWindow {
    fn drop(&mut self) {
        unsafe { sys::DisposeWindow(self.0) }
    }
}

impl core::fmt::Debug for BWWindow {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("BWWindow").field(&self.0).finish()
    }
}

impl AsBWWindow for BWWindow {
    #[inline]
    fn as_bw_window(&self) -> BWWindowRef {
        self.as_ref()
    }

    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

impl AsBWWindow for &BWWindow {
    #[inline]
    fn as_bw_window(&self) -> BWWindowRef {
        (*self).as_ref()
    }

    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

// ============================================================================
// WindowRef - Non-owning window reference (Color QuickDraw)
// ============================================================================

/// A non-owning reference to a window.
///
/// This type is returned from events like [`Event::Update`](crate::events::Event::Update)
/// and [`find_window`](crate::events::find_window). It provides all window operations
/// but does NOT dispose the window when dropped.
///
/// Use this when you receive a window reference from the system and need to
/// interact with it without taking ownership.
///
/// # Example
///
/// ```rust,ignore
/// match event {
///     Event::Update(window) => {
///         // `window` is a WindowRef - operations work, but no auto-dispose
///         window.begin_update();
///         let port = ctx.set_port(&window);
///         port.erase_rect(&content);
///         window.end_update();
///     }
///     _ => {}
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowRef(sys::WindowRef);

impl WindowRef {
    /// Create a WindowRef from a raw pointer.
    ///
    /// This is used internally when parsing events.
    #[inline]
    pub fn from_ptr(ptr: sys::WindowRef) -> Self {
        WindowRef(ptr)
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
    pub(crate) fn set_port_internal(&self) {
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
        unsafe { sys::TrackBox(self.0, start.to_sys(), part_code) != 0 }
    }
}

impl AsWindow for WindowRef {
    #[inline]
    fn as_window(&self) -> WindowRef {
        *self
    }

    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

impl AsWindow for &WindowRef {
    #[inline]
    fn as_window(&self) -> WindowRef {
        **self
    }

    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

// ============================================================================
// Window - Owning window handle (Color QuickDraw)
// ============================================================================

/// An owned window that is automatically disposed when dropped.
///
/// This type is returned when you create a new window with
/// [`MacApp::new_window`](crate::app::MacApp::new_window).
/// When this value goes out of scope, the window is automatically disposed.
///
/// To prevent auto-disposal (e.g., if you want to manage the window's lifetime manually),
/// use [`into_ref`](Self::into_ref) to convert to a non-owning [`WindowRef`].
///
/// # Example
///
/// ```rust,ignore
/// let mut app = MacApp::new().init_all();
/// let bounds = app.qd().screen_bounds().inset_by(50, 50);
///
/// {
///     let window = app.new_window(&bounds, p!("My Window"), true);
///     // ... use window ...
/// } // window is automatically disposed here
/// ```
pub struct Window(sys::WindowRef);

impl Window {
    /// Create a new window.
    ///
    /// # Panics
    /// Panics if window creation fails.
    pub fn new(bounds: &Rect, title: &pstr, visible: bool, proc_id: i16, go_away: bool) -> Self {
        Self::try_new(bounds, title, visible, proc_id, go_away)
            .expect("Failed to create window")
    }

    /// Try to create a new window.
    ///
    /// Returns `None` if window creation failed.
    pub fn try_new(
        bounds: &Rect,
        title: &pstr,
        visible: bool,
        proc_id: i16,
        go_away: bool,
    ) -> Option<Self> {
        let window_ref = unsafe {
            sys::NewCWindow(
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
            Some(Window(window_ref))
        }
    }

    /// Get a non-owning reference to this window.
    ///
    /// The returned [`WindowRef`] can be used for all window operations.
    #[inline]
    pub fn as_ref(&self) -> WindowRef {
        WindowRef(self.0)
    }

    /// Convert this owned window into a non-owning reference.
    ///
    /// **Warning**: After calling this, the window will NOT be automatically disposed.
    /// You must manually dispose it or it will leak.
    #[inline]
    pub fn into_ref(self) -> WindowRef {
        let ptr = self.0;
        core::mem::forget(self);
        WindowRef(ptr)
    }

    /// Get the raw WindowRef pointer.
    #[inline]
    pub fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }

    // Delegate all operations to the inner WindowRef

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

    /// Set the window's title.
    #[inline]
    pub fn set_title(&self, title: &pstr) {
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

impl Drop for Window {
    fn drop(&mut self) {
        unsafe { sys::DisposeWindow(self.0) }
    }
}

impl core::fmt::Debug for Window {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Window").field(&self.0).finish()
    }
}

impl AsWindow for Window {
    #[inline]
    fn as_window(&self) -> WindowRef {
        self.as_ref()
    }

    #[inline]
    fn as_ptr(&self) -> sys::WindowRef {
        self.0
    }
}

impl AsWindow for &Window {
    #[inline]
    fn as_window(&self) -> WindowRef {
        (*self).as_ref()
    }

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
/// [`init_graf`](crate::quickdraw::init_graf).
#[inline]
pub fn init_windows() {
    unsafe { sys::InitWindows() }
}

/// Get the frontmost window.
///
/// Returns `None` if there are no windows.
#[inline]
pub fn front_window() -> Option<WindowRef> {
    let ptr = unsafe { sys::FrontWindow() };
    if ptr.is_null() {
        None
    } else {
        Some(WindowRef(ptr))
    }
}

// ============================================================================
// WindowTemplate trait
// ============================================================================

/// Trait for typed window template enums.
///
/// Implement this trait on an enum to get type-safe access to WIND resources.
/// The `#[window_rsrc]` proc macro generates this implementation automatically.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_rsrc::*;
///
/// #[window_rsrc(base_id = 128)]
/// enum AppWindows {
///     #[wind(bounds = [50, 50, 300, 400], title = "Main Window")]
///     Main,
///     #[wind(bounds = [100, 100, 250, 350], title = "Settings", proc = NoGrowDoc)]
///     Settings,
/// }
///
/// // Usage with EventContext:
/// let window = ctx.new_window_from_template(AppWindows::Main);
/// window.show();
/// ```
pub trait WindowTemplate: Sized + Copy {
    /// Returns the WIND resource ID for this window template.
    fn resource_id(self) -> i16;

    /// Creates a new black-and-white window from this template.
    ///
    /// Loads the WIND resource and creates a window with the specified parameters.
    /// Returns `None` if the window could not be created.
    #[inline]
    fn create_bw(self) -> Option<BWWindow> {
        let ptr = unsafe {
            sys::GetNewWindow(self.resource_id(), ptr::null_mut(), -1i32 as sys::WindowRef)
        };
        if ptr.is_null() {
            None
        } else {
            Some(BWWindow(ptr))
        }
    }

    /// Creates a new color window from this template.
    ///
    /// Loads the WIND resource and creates a color window with the specified parameters.
    /// Returns `None` if the window could not be created.
    #[inline]
    fn create(self) -> Option<Window> {
        let ptr = unsafe {
            sys::GetNewCWindow(self.resource_id(), ptr::null_mut(), -1i32 as sys::WindowRef)
        };
        if ptr.is_null() {
            None
        } else {
            Some(Window(ptr))
        }
    }
}
