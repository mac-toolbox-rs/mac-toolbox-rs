//! Core AppContext methods available regardless of installed managers.

use crate::manager::{AppContext, AppContextBase, ManagerSet};
use core::marker::PhantomData;
use mac_toolbox_core::quickdraw::{Point, QuickDraw, Rect};
use mac_toolbox_core::sys;
use mac_toolbox_core::windows::WindowId;

impl AppContextBase {
    /// Create a new AppContextBase.
    pub(crate) fn new(network_available: bool) -> Self {
        Self {
            in_background: false,
            screen_bounds: QuickDraw::new().screen_bounds(),
            _network_available: network_available,
            _main_only: mac_toolbox_core::main_thread::MainThreadOnly,
            #[cfg(feature = "async")]
            posts: None,
        }
    }
}

impl<M: ManagerSet> AppContext<M> {
    /// Create a new AppContext with the given base.
    pub(crate) fn new(base: AppContextBase) -> Self {
        Self {
            base,
            _managers: PhantomData,
        }
    }

    /// Create a new AppContext from network availability flag.
    pub(crate) fn from_network_available(network_available: bool) -> Self {
        Self::new(AppContextBase::new(network_available))
    }


    // ========================================================================
    // Application State
    // ========================================================================

    /// Returns `true` if the application is in the background.
    #[inline]
    pub fn in_background(&self) -> bool {
        self.base.in_background
    }

    /// Get the frontmost window, if any.
    pub fn front_window(&self) -> Option<WindowId> {
        mac_toolbox_core::windows::front_window()
    }

    // ========================================================================
    // Screen and Drawing
    // ========================================================================

    /// Get the screen bounds.
    #[inline]
    pub fn screen_bounds(&self) -> Rect {
        self.base.screen_bounds
    }

    /// Get a reasonable drag bounds rectangle.
    ///
    /// Returns screen bounds inset to leave room for the menu bar.
    pub fn drag_bounds(&self) -> Rect {
        Rect::new(
            20, // Leave room for menu bar
            4,
            self.base.screen_bounds.bottom() - 4,
            self.base.screen_bounds.right() - 4,
        )
    }

    /// Get the QuickDraw API.
    #[inline]
    pub fn qd(&self) -> QuickDraw {
        QuickDraw::new()
    }

    // ========================================================================
    // Timing
    // ========================================================================

    /// Get the caret blink time in ticks.
    #[inline]
    pub fn caret_time(&self) -> u32 {
        mac_toolbox_core::events::get_caret_time()
    }

    /// Get the double-click threshold in ticks.
    #[inline]
    pub fn double_click_time(&self) -> u32 {
        mac_toolbox_core::events::get_double_click_time()
    }

    mac_toolbox_core::__std_replaces! { "with the feature `std` measure time with std::time::Instant (monotonic, any thread); an event's when() and double_click_time() are ticks and compare with each other";
    /// Get the current tick count. For programs without std: with the
    /// feature `std` it is not public, and a program measures time with
    /// `std::time::Instant` (an event's `when()` and `double_click_time()`
    /// stay: they are ticks and compare with each other).
    #[inline]
    pub fn tick_count(&self) -> u32 {
        unsafe { sys::TickCount() }
    }
    }

    // ========================================================================
    // Mouse State
    // ========================================================================

    /// Check if the mouse button is currently pressed.
    #[inline]
    pub fn button(&self) -> bool {
        mac_toolbox_core::events::button()
    }

    /// Check if the mouse button is still down.
    #[inline]
    pub fn still_down(&self) -> bool {
        mac_toolbox_core::events::still_down()
    }

    /// Get the current mouse position.
    #[inline]
    pub fn mouse_position(&self) -> Point {
        mac_toolbox_core::events::get_mouse()
    }
}
