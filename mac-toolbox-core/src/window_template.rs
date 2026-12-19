//! `WindowTemplate`: windows made from `WIND` resources.
//!
//! The rest of the Window Manager wrappers are in `mac_toolbox_base::windows`.
//! This trait stays here because one of its implementations is for a type of
//! `mac_toolbox_rsrc`, which `mac_toolbox_base` does not depend on. Both are
//! reached as `mac_toolbox_core::windows`.

use crate::sys;
use crate::windows::{OwnedBWWindow, WindowHandle};
use core::ptr;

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
/// let handle = ctx.create_window_from_template(AppWindows::Main).unwrap();
/// ctx.window(handle).show();
/// ```
pub trait WindowTemplate: Sized + Copy {
    /// Returns the WIND resource ID for this window template.
    fn resource_id(self) -> i16;

    /// Creates a new black-and-white window from this template.
    ///
    /// Loads the WIND resource and creates a window with the specified parameters.
    /// Returns `None` if the window could not be created.
    #[inline]
    fn create_bw(self) -> Option<OwnedBWWindow> {
        crate::main_thread::assert_main("windows::WindowTemplate::create_bw");
        if !crate::mem::has_room_for_window_resource(self.resource_id()) {
            return None;
        }
        let ptr = unsafe {
            sys::GetNewWindow(self.resource_id(), ptr::null_mut(), -1i32 as sys::WindowRef)
        };
        if ptr.is_null() {
            None
        } else {
            // SAFETY: a new window, not null, that only the result disposes.
            Some(unsafe { OwnedBWWindow::from_raw(ptr) })
        }
    }

    /// Creates a new color window handle from this template.
    ///
    /// Loads the WIND resource and creates a color window with the specified parameters.
    /// Returns `None` if the window could not be created.
    ///
    /// The window is owned by the Toolbox. Use `EventContext::close_window()` to dispose it.
    #[inline]
    fn create(self) -> Option<WindowHandle> {
        crate::main_thread::assert_main("windows::WindowTemplate::create");
        let ptr = unsafe {
            crate::compat::get_new_cwindow(self.resource_id(), ptr::null_mut(), -1i32 as sys::WindowRef)
        };
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { WindowHandle::new(ptr) })
        }
    }
}

/// A `WIND` resource's ID is a template too, so a window can be made from
/// one resource without an enum of templates:
/// `windows.create_from_template(MAIN_WINDOW)`.
impl WindowTemplate for mac_toolbox_rsrc::id::ResourceId<mac_toolbox_rsrc::id::Window> {
    #[inline]
    fn resource_id(self) -> i16 {
        self.get()
    }
}
