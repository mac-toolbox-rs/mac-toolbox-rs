//! Windows subsystem - window and control creation.
//!
//! Access via `ctx.get::<WindowManager>()`.

use crate::manager::{AppContextBase, HasSubsystem, WindowManager};
use mac_toolbox_core::controls::{proc_id as control_proc_id, ControlHandle, ControlHit, ControlId};
use mac_toolbox_core::quickdraw::port::{BWGraphicsPen, GraphicsPen};
use mac_toolbox_core::quickdraw::{Point, Rect};
use mac_toolbox_core::strings::{pstr, EMPTY};
use mac_toolbox_core::sys;
use mac_toolbox_core::windows::{proc_id, BWWindow, Window, WindowHandle, WindowTemplate};

/// Windows subsystem for window and control management.
///
/// Access via `ctx.get::<WindowManager>()`.
///
/// # Example
///
/// ```rust,ignore
/// // Create a window
/// let handle = ctx.get::<WindowManager>().create(&bounds, p!("My Window"), true);
///
/// // Set the graphics port for drawing
/// let port = ctx.get::<WindowManager>().set_port(&window);
/// port.draw_string(p!("Hello!"));
/// ```
pub struct Windows<'a> {
    _ctx: &'a mut AppContextBase,
}

impl<'a> Windows<'a> {
    pub(crate) fn new(ctx: &'a mut AppContextBase) -> Self {
        Self { _ctx: ctx }
    }

    // ========================================================================
    // Window Operations
    // ========================================================================

    /// Create a new window.
    ///
    /// The window is owned by the Toolbox. Use [`close`](Self::close)
    /// to dispose it explicitly, or it will be cleaned up when the application exits.
    #[inline]
    pub fn create(&self, bounds: &Rect, title: &pstr, go_away: bool) -> Option<WindowHandle> {
        let ptr = unsafe {
            mac_toolbox_core::compat::new_cwindow(
                core::ptr::null_mut(),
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

    /// Create a new window from a typed window template.
    #[inline]
    pub fn create_from_template<T: WindowTemplate>(&self, template: T) -> Option<WindowHandle> {
        let ptr = unsafe {
            mac_toolbox_core::compat::get_new_cwindow(
                template.resource_id(),
                core::ptr::null_mut(),
                -1i32 as sys::WindowRef,
            )
        };
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { WindowHandle::new(ptr) })
        }
    }

    /// Close a window, consuming the handle.
    #[inline]
    pub fn close(&mut self, handle: WindowHandle) {
        mac_toolbox_core::mem::__before_dispose();
        unsafe { sys::DisposeWindow(handle.as_ptr()) }
    }

    /// Find which window part contains a point.
    #[inline]
    pub fn find(&self, point: Point) -> mac_toolbox_core::events::WindowPart {
        mac_toolbox_core::events::find_window(point)
    }

    // ========================================================================
    // Graphics Port
    // ========================================================================

    /// Set a window as the current graphics port and return a port for drawing.
    ///
    /// The returned `GraphicsPen` holds a borrow of the context, ensuring
    /// the port remains valid while drawing.
    #[inline]
    pub fn set_port(&mut self, window: &impl Window) -> GraphicsPen<'_> {
        unsafe { sys::SetPort(window.as_ptr()) };
        unsafe { GraphicsPen::new() }
    }

    /// Set a black-and-white window as the current graphics port (legacy).
    #[inline]
    pub fn set_bw_port(&mut self, window: impl BWWindow) -> BWGraphicsPen<'_> {
        window.as_ref().set_port_internal();
        unsafe { BWGraphicsPen::new() }
    }

    // ========================================================================
    // Control Creation
    // ========================================================================

    /// Create a new control in a window.
    #[inline]
    pub fn create_control(
        &self,
        window: &impl Window,
        bounds: &Rect,
        title: &pstr,
        visible: bool,
        value: i16,
        min: i16,
        max: i16,
        proc_id: i16,
    ) -> Option<ControlHandle> {
        if !mac_toolbox_core::mem::has_room_for_control(proc_id, title.len()) {
            return None;
        }
        let handle = unsafe {
            sys::NewControl(
                window.as_ptr(),
                &bounds.0,
                title.as_ptr(),
                if visible { 1 } else { 0 },
                value,
                min,
                max,
                proc_id,
                0,
            )
        };
        if handle.is_null() {
            None
        } else {
            // Safety: a control the Toolbox just made, owned by nothing else.
            Some(unsafe { ControlHandle::new(handle) })
        }
    }

    /// Create a push button control.
    #[inline]
    pub fn create_button(
        &self,
        window: &impl Window,
        bounds: &Rect,
        title: &pstr,
    ) -> Option<ControlHandle> {
        self.create_control(
            window,
            bounds,
            title,
            true,
            0,
            0,
            1,
            control_proc_id::PUSH_BUTTON,
        )
    }

    /// Create a checkbox control.
    #[inline]
    pub fn create_checkbox(
        &self,
        window: &impl Window,
        bounds: &Rect,
        title: &pstr,
        checked: bool,
    ) -> Option<ControlHandle> {
        self.create_control(
            window,
            bounds,
            title,
            true,
            if checked { 1 } else { 0 },
            0,
            1,
            control_proc_id::CHECK_BOX,
        )
    }

    /// Create a radio button control.
    #[inline]
    pub fn create_radio_button(
        &self,
        window: &impl Window,
        bounds: &Rect,
        title: &pstr,
        selected: bool,
    ) -> Option<ControlHandle> {
        self.create_control(
            window,
            bounds,
            title,
            true,
            if selected { 1 } else { 0 },
            0,
            1,
            control_proc_id::RADIO_BUTTON,
        )
    }

    /// Create a scroll bar control.
    #[inline]
    pub fn create_scroll_bar(
        &self,
        window: &impl Window,
        bounds: &Rect,
        value: i16,
        min: i16,
        max: i16,
    ) -> Option<ControlHandle> {
        self.create_control(window, bounds, EMPTY, true, value, min, max, control_proc_id::SCROLL_BAR)
    }

    /// Find which control (if any) contains a point.
    #[inline]
    pub fn find_control(&self, window: &impl Window, point: Point) -> Option<ControlHit> {
        let mut control: sys::ControlHandle = core::ptr::null_mut();
        let part = unsafe { sys::FindControl(point.to_sys(), window.as_ptr(), &mut control) };
        if part == 0 || control.is_null() {
            None
        } else {
            Some(ControlHit {
                // Safety: `FindControl` names a control of the window.
                control: unsafe { ControlId::from_raw(control) },
                part,
            })
        }
    }

    /// Draw all controls in a window.
    #[inline]
    pub fn draw_controls(&self, window: &impl Window) {
        unsafe { sys::DrawControls(window.as_ptr()) }
    }

    /// Dispose a control explicitly.
    #[inline]
    pub fn dispose_control(&mut self, handle: ControlHandle) {
        // Its window's close disposed of it already: nothing to do.
        if !handle.is_live() {
            return;
        }
        mac_toolbox_core::mem::__before_dispose();
        unsafe { sys::DisposeControl(handle.as_raw()) }
    }

    /// Create a control from a CNTL resource.
    ///
    /// This is needed for controls that require resource-based creation,
    /// such as popup menus (proc_id 1008).
    #[inline]
    pub fn create_control_from_resource(
        &self,
        resource_id: mac_toolbox_rsrc::id::ResourceId<mac_toolbox_rsrc::id::Control>,
        window: &impl Window,
    ) -> Option<ControlHandle> {
        if !mac_toolbox_core::mem::has_room_for_control_resource(resource_id.get()) {
            return None;
        }
        let handle = unsafe { sys::GetNewControl(resource_id.get(), window.as_ptr()) };
        if handle.is_null() {
            None
        } else {
            // Safety: a control the Toolbox just made, owned by nothing else.
            Some(unsafe { ControlHandle::new(handle) })
        }
    }
}

impl HasSubsystem for WindowManager {
    type Subsystem<'a> = Windows<'a>;

    fn subsystem(ctx: &mut AppContextBase) -> Windows<'_> {
        Windows::new(ctx)
    }
}
