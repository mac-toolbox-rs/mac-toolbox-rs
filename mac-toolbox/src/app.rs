//! Mac application initialization with typestate safety.
//!
//! This module provides the [`MacApp`] type which manages Toolbox initialization
//! with compile-time safety guarantees. The typestate pattern ensures that
//! managers are initialized in the correct order.
//!
//! # Initialization Order
//!
//! The Mac Toolbox requires managers to be initialized in a specific order:
//! 1. InitGraf (QuickDraw) - always first, done in `MacApp::new()`
//! 2. InitFonts (Font Manager)
//! 3. InitWindows (Window Manager)
//! 4. InitMenus (Menu Manager)
//! 5. TEInit (TextEdit)
//! 6. InitDialogs (Dialog Manager)
//! 7. InitCursor
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::app::MacApp;
//!
//! // Full initialization
//! let app = MacApp::new()
//!     .init_fonts()
//!     .init_windows()
//!     .init_menus()
//!     .init_textedit()
//!     .init_dialogs()
//!     .init_cursor();
//!
//! // Or use the convenience method
//! let app = MacApp::new().init_all();
//!
//! // Partial initialization (e.g., for graphics-only app)
//! let app = MacApp::new()
//!     .init_fonts()
//!     .init_windows();  // Stop here - no menus, dialogs, etc.
//! ```

use crate::quickdraw::port::{ColorGraphicsPort, GraphicsPort};
use crate::quickdraw::{init_graf, qd_globals_mut_ptr, qd_rand_seed_ptr, QuickDraw, Rect};
use crate::strings::pstr;
use crate::sys;
use crate::windows::{proc_id, ColorWindow, Window};
use core::marker::PhantomData;

/// Flag to ensure MacApp is only created once.
/// Uses a simple static mut since Classic Mac OS is single-threaded.
static mut MAC_APP_CREATED: bool = false;

// ============================================================================
// State markers - represent what has been initialized
// ============================================================================

/// Only QuickDraw initialized.
pub struct WithQuickDraw;

/// Fonts initialized (implies QuickDraw).
pub struct WithFonts;

/// Windows initialized (implies Fonts).
pub struct WithWindows;

/// Menus initialized (implies Windows).
pub struct WithMenus;

/// TextEdit initialized (implies Menus).
pub struct WithTextEdit;

/// Dialogs initialized (implies TextEdit).
pub struct WithDialogs;

/// Fully initialized including cursor.
pub struct Ready;

/// Marker trait for states where the Window Manager is initialized.
///
/// This trait is implemented for `WithWindows`, `WithMenus`, `WithTextEdit`,
/// `WithDialogs`, and `Ready` - all states after `init_windows()` has been called.
pub trait WindowsInitialized {}

impl WindowsInitialized for WithWindows {}
impl WindowsInitialized for WithMenus {}
impl WindowsInitialized for WithTextEdit {}
impl WindowsInitialized for WithDialogs {}
impl WindowsInitialized for Ready {}

// ============================================================================
// MacApp - the application state machine
// ============================================================================

/// The Mac application manager - ensures proper initialization sequence.
///
/// MacApp manages QuickDraw globals in static storage (required by Classic Mac OS)
/// and uses the typestate pattern to ensure proper initialization order at compile time.
///
/// # Single Instance
///
/// Only one MacApp can exist at a time. Attempting to create a second one will panic.
///
/// # Initialization Order
///
/// The Mac Toolbox requires managers to be initialized in a specific order.
/// MacApp enforces this at compile time - you can only call methods in order:
///
/// ```rust,ignore
/// // Full initialization
/// let app = MacApp::new()      // InitGraf
///     .init_fonts()            // InitFonts
///     .init_windows()          // InitWindows
///     .init_menus()            // InitMenus
///     .init_textedit()         // TEInit
///     .init_dialogs()          // InitDialogs
///     .init_cursor();          // InitCursor -> Ready
///
/// // Partial initialization (e.g., for graphics-only app)
/// let app = MacApp::new()
///     .init_fonts()
///     .init_windows();         // Stop here - no menus, dialogs, etc.
/// ```
pub struct MacApp<State = WithQuickDraw> {
    _state: PhantomData<State>,
}

impl MacApp<WithQuickDraw> {
    /// Create a new MacApp and initialize QuickDraw.
    ///
    /// # Safety
    ///
    /// If MacApp has already been created, the program will exit via ExitToShell.
    /// Only one MacApp instance can exist per program.
    pub fn new() -> Self {
        // Ensure only one MacApp is ever created.
        // Safety: Classic Mac OS is single-threaded, so no synchronization needed.
        unsafe {
            if MAC_APP_CREATED {
                // Double initialization - exit rather than panic
                // to avoid pulling in core::fmt infrastructure
                sys::ExitToShell();
            }
            MAC_APP_CREATED = true;
        }

        // Safety: We've ensured single initialization via the static flag,
        // and QD_GLOBALS is in static storage as required by Classic Mac OS.
        unsafe { init_graf(qd_globals_mut_ptr()) };

        MacApp {
            _state: PhantomData,
        }
    }

    /// Initialize the Font Manager (step 2).
    #[inline]
    pub fn init_fonts(self) -> MacApp<WithFonts> {
        unsafe { sys::InitFonts() };
        MacApp {
            _state: PhantomData,
        }
    }

    /// Initialize all standard Toolbox managers in the correct order.
    ///
    /// This is equivalent to calling each init method in sequence.
    #[inline]
    pub fn init_all(self) -> MacApp<Ready> {
        self.init_fonts()
            .init_windows()
            .init_menus()
            .init_textedit()
            .init_dialogs()
            .init_cursor()
    }
}

impl Default for MacApp<WithQuickDraw> {
    fn default() -> Self {
        Self::new()
    }
}

impl MacApp<WithFonts> {
    /// Initialize the Window Manager (step 3).
    #[inline]
    pub fn init_windows(self) -> MacApp<WithWindows> {
        unsafe { sys::InitWindows() };
        MacApp {
            _state: PhantomData,
        }
    }
}

impl MacApp<WithWindows> {
    /// Initialize the Menu Manager (step 4).
    #[inline]
    pub fn init_menus(self) -> MacApp<WithMenus> {
        unsafe { sys::InitMenus() };
        MacApp {
            _state: PhantomData,
        }
    }
}

impl MacApp<WithMenus> {
    /// Initialize TextEdit (step 5).
    #[inline]
    pub fn init_textedit(self) -> MacApp<WithTextEdit> {
        unsafe { sys::TEInit() };
        MacApp {
            _state: PhantomData,
        }
    }
}

impl MacApp<WithTextEdit> {
    /// Initialize the Dialog Manager (step 6).
    #[inline]
    pub fn init_dialogs(self) -> MacApp<WithDialogs> {
        unsafe { sys::InitDialogs(core::ptr::null_mut()) };
        MacApp {
            _state: PhantomData,
        }
    }
}

impl MacApp<WithDialogs> {
    /// Initialize the cursor (step 7) - returns Ready state.
    ///
    /// This also seeds the random number generator from the current time.
    #[inline]
    pub fn init_cursor(self) -> MacApp<Ready> {
        unsafe { sys::InitCursor() };
        // Seed random number generator from current time
        unsafe { sys::GetDateTime(qd_rand_seed_ptr(qd_globals_mut_ptr())) };
        MacApp {
            _state: PhantomData,
        }
    }
}

impl MacApp<Ready> {
    /// Re-seed the random number generator from current time.
    #[inline]
    pub fn reseed_random(&mut self) {
        // Safety: QD_GLOBALS was initialized in MacApp::new()
        unsafe { sys::GetDateTime(qd_rand_seed_ptr(qd_globals_mut_ptr())) };
    }
}

// ============================================================================
// Window creation methods (available after Window Manager is initialized)
// ============================================================================

impl<State: WindowsInitialized> MacApp<State> {
    /// Create a new window.
    ///
    /// This is a convenience method that creates a standard document window
    /// with reasonable defaults. For more control, use [`Window::new`] directly.
    ///
    /// # Arguments
    /// * `bounds` - The window's content region bounds in global coordinates
    /// * `title` - The window title (Pascal string)
    /// * `go_away` - Whether the window has a close box
    ///
    /// # Panics
    /// Panics if window creation fails.
    #[inline]
    pub fn new_window(&self, bounds: &Rect, title: &pstr, go_away: bool) -> Window {
        Window::new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Try to create a new window.
    ///
    /// This is a convenience method that creates a standard document window
    /// with reasonable defaults. For more control, use [`Window::try_new`] directly.
    ///
    /// # Arguments
    /// * `bounds` - The window's content region bounds in global coordinates
    /// * `title` - The window title (Pascal string)
    /// * `go_away` - Whether the window has a close box
    ///
    /// # Returns
    /// `Some(Window)` on success, `None` if window creation failed.
    #[inline]
    pub fn try_new_window(&self, bounds: &Rect, title: &pstr, go_away: bool) -> Option<Window> {
        Window::try_new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Create a new color window.
    ///
    /// This is a convenience method that creates a color document window
    /// with reasonable defaults. For more control, use [`ColorWindow::new`] directly.
    ///
    /// # Arguments
    /// * `bounds` - The window's content region bounds in global coordinates
    /// * `title` - The window title (Pascal string)
    /// * `go_away` - Whether the window has a close box
    ///
    /// # Panics
    /// Panics if window creation fails.
    ///
    /// # Requirements
    /// Color QuickDraw must be available (check with `SysEnvRec::has_color_qd()`).
    #[inline]
    pub fn new_color_window(&self, bounds: &Rect, title: &pstr, go_away: bool) -> ColorWindow {
        ColorWindow::new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Try to create a new color window.
    ///
    /// This is a convenience method that creates a color document window
    /// with reasonable defaults. For more control, use [`ColorWindow::try_new`] directly.
    ///
    /// # Arguments
    /// * `bounds` - The window's content region bounds in global coordinates
    /// * `title` - The window title (Pascal string)
    /// * `go_away` - Whether the window has a close box
    ///
    /// # Returns
    /// `Some(ColorWindow)` on success, `None` if window creation failed.
    ///
    /// # Requirements
    /// Color QuickDraw must be available (check with `SysEnvRec::has_color_qd()`).
    #[inline]
    pub fn try_new_color_window(
        &self,
        bounds: &Rect,
        title: &pstr,
        go_away: bool,
    ) -> Option<ColorWindow> {
        ColorWindow::try_new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Get the QuickDraw API for accessing globals.
    ///
    /// This returns a [`QuickDraw`] handle that provides access to QuickDraw
    /// globals like screen bounds and standard patterns. This can be called
    /// multiple times without restriction.
    ///
    /// For drawing operations, use [`set_port()`](Self::set_port) or
    /// [`set_color_port()`](Self::set_color_port) which enforce single-port
    /// exclusivity.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut app = MacApp::new().init_all();
    /// let bounds = app.qd().screen_bounds().inset_by(50, 50);
    /// let black = app.qd().black();
    /// ```
    #[inline]
    pub fn qd(&self) -> QuickDraw {
        QuickDraw::new()
    }

    /// Set a B&W window as the current graphics port and return a port for drawing.
    ///
    /// Takes `&mut self` to ensure only one graphics port exists at a time,
    /// matching Classic Mac OS's single "current port" (`thePort`) model.
    ///
    /// For color windows, use [`set_color_port`](Self::set_color_port) instead.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut app = MacApp::new().init_all();
    /// let bounds = app.qd().screen_bounds().inset_by(50, 50);
    /// let window = app.new_window(&bounds, p!("My Window"), true);
    ///
    /// let port = app.set_port(&window);
    /// port.paint_oval(&bounds.to_local());
    /// // port is dropped here, releasing the borrow on app
    /// ```
    #[inline]
    pub fn set_port(&mut self, window: &Window) -> GraphicsPort<'_> {
        window.set_port_internal();
        unsafe { GraphicsPort::new() }
    }

    /// Set a color window as the current graphics port and return a port for drawing.
    ///
    /// Takes `&mut self` to ensure only one graphics port exists at a time,
    /// matching Classic Mac OS's single "current port" (`thePort`) model.
    ///
    /// The returned [`ColorGraphicsPort`] provides both standard QuickDraw methods
    /// and color-specific operations like [`rgb_fore_color`](ColorGraphicsPort::rgb_fore_color).
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut app = MacApp::new().init_all();
    /// let bounds = app.qd().screen_bounds().inset_by(50, 50);
    /// let window = app.new_color_window(&bounds, p!("My Window"), true);
    ///
    /// let port = app.set_color_port(&window);
    /// port.rgb_fore_color(&RGBColor::RED);
    /// port.paint_oval(&bounds.to_local());
    /// // port is dropped here, releasing the borrow on app
    /// ```
    #[inline]
    pub fn set_color_port(&mut self, window: &ColorWindow) -> ColorGraphicsPort<'_> {
        window.set_port_internal();
        unsafe { ColorGraphicsPort::new() }
    }
}
