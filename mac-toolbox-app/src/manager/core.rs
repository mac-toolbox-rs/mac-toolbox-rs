//! Core Toolbox managers.
//!
//! This module provides zero-cost manager types for the standard Classic Mac OS
//! Toolbox subsystems.

use super::traits::Manager;
#[cfg(not(feature = "std"))]
use mac_toolbox_core::quickdraw::init_graf;
use mac_toolbox_core::quickdraw::{qd_globals_mut_ptr, qd_rand_seed_ptr};
use mac_toolbox_core::sys;

// ============================================================================
// QuickDraw - Graphics subsystem (no dependencies)
// ============================================================================

/// QuickDraw graphics subsystem manager.
///
/// QuickDraw is the foundation of all Mac graphics. It must be initialized
/// first before any other Toolbox managers.
///
/// This manager has no dependencies.
pub struct QuickDraw;

impl Manager for QuickDraw {
    type Dependencies = ();

    fn init() {
        mac_toolbox_core::main_thread::assert_main("QuickDraw::init");
        // Safety: We've ensured single initialization via AppBuilder,
        // and qd_globals_mut_ptr() returns a pointer to static storage.
        #[cfg(not(feature = "std"))]
        unsafe { init_graf(qd_globals_mut_ptr()) };
        // With std the console window may have started it already.
        #[cfg(feature = "std")]
        mac_toolbox_core::init::init_graf();
    }
}

// ============================================================================
// FontManager - Font handling (requires QuickDraw)
// ============================================================================

/// Font Manager for text rendering.
///
/// The Font Manager handles font loading, caching, and text measurement.
/// It requires QuickDraw to be initialized first.
pub struct FontManager;

impl Manager for FontManager {
    type Dependencies = (QuickDraw, ());

    fn init() {
        mac_toolbox_core::main_thread::assert_main("FontManager::init");
        #[cfg(not(feature = "std"))]
        unsafe { sys::InitFonts() };
        // With std the console window may have started it already.
        #[cfg(feature = "std")]
        mac_toolbox_core::init::init_fonts();
    }
}

// ============================================================================
// WindowManager - Window handling (requires FontManager)
// ============================================================================

/// Window Manager for window creation and handling.
///
/// The Window Manager provides window creation, movement, resizing,
/// and event handling. It requires the Font Manager to be initialized.
pub struct WindowManager;

impl Manager for WindowManager {
    type Dependencies = (FontManager, (QuickDraw, ()));

    fn init() {
        mac_toolbox_core::main_thread::assert_main("WindowManager::init");
        #[cfg(not(feature = "std"))]
        unsafe { sys::InitWindows() };
        // With std the console window may have started it already.
        #[cfg(feature = "std")]
        mac_toolbox_core::init::init_windows();
    }
}

// ============================================================================
// MenuManager - Menu bar and menus (requires WindowManager)
// ============================================================================

/// Menu Manager for menu bar and popup menus.
///
/// The Menu Manager handles menu bar creation, menu items, and
/// menu selection tracking. It requires the Window Manager.
pub struct MenuManager;

impl Manager for MenuManager {
    type Dependencies = (WindowManager, (FontManager, (QuickDraw, ())));

    fn init() {
        mac_toolbox_core::main_thread::assert_main("MenuManager::init");
        #[cfg(not(feature = "std"))]
        unsafe { sys::InitMenus() };
        // With std the console window may have started it already.
        #[cfg(feature = "std")]
        mac_toolbox_core::init::init_menus();
    }
}

// ============================================================================
// TextEdit - Text editing (requires MenuManager)
// ============================================================================

/// TextEdit Manager for text editing fields.
///
/// TextEdit provides basic text editing functionality including
/// selection, cursor blinking, and clipboard operations.
pub struct TextEdit;

impl Manager for TextEdit {
    type Dependencies = (MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))));

    fn init() {
        mac_toolbox_core::main_thread::assert_main("TextEdit::init");
        #[cfg(not(feature = "std"))]
        unsafe { sys::TEInit() };
        // With std the console window may have started it already.
        #[cfg(feature = "std")]
        mac_toolbox_core::init::te_init();
    }
}

// ============================================================================
// DialogManager - Dialogs and alerts (requires TextEdit)
// ============================================================================

/// Dialog Manager for modal and modeless dialogs.
///
/// The Dialog Manager handles dialog creation, item handling,
/// and alert display.
pub struct DialogManager;

impl Manager for DialogManager {
    type Dependencies = (TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ())))));

    fn init() {
        mac_toolbox_core::main_thread::assert_main("DialogManager::init");
        #[cfg(not(feature = "std"))]
        unsafe { sys::InitDialogs(None) };
        // With std the console window may have started it already.
        #[cfg(feature = "std")]
        mac_toolbox_core::init::init_dialogs();
    }
}

// ============================================================================
// CursorManager - Cursor handling (requires DialogManager)
// ============================================================================

/// Cursor Manager for cursor display and tracking.
///
/// The Cursor Manager initializes the arrow cursor and seeds
/// the random number generator from the current time.
pub struct CursorManager;

impl Manager for CursorManager {
    type Dependencies = (
        DialogManager,
        (TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))))),
    );

    fn init() {
        mac_toolbox_core::main_thread::assert_main("CursorManager::init");
        unsafe { sys::InitCursor() };
        // Seed random number generator from current time
        unsafe { sys::GetDateTime(qd_rand_seed_ptr(qd_globals_mut_ptr())) };
    }
}
