//! Standalone Toolbox initialization functions.
//!
//! These functions provide imperative initialization of the Mac OS Toolbox
//! managers without requiring the [`MacApp`](mac_toolbox_app::MacApp) typestate.
//! Function names match the original C Toolbox API.
//!
//! # Initialization Order
//!
//! The Toolbox managers must be initialized in a specific order:
//! 1. [`init_graf`] - QuickDraw (always first)
//! 2. [`init_fonts`] - Font Manager
//! 3. [`init_windows`] - Window Manager
//! 4. [`init_menus`] - Menu Manager
//! 5. [`te_init`] - TextEdit
//! 6. [`init_dialogs`] - Dialog Manager
//! 7. [`init_cursor`] - Show the arrow cursor
//!
//! You can use [`init_all`] to initialize all managers at once.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox_core::init::{init_graf, init_fonts, init_windows, init_cursor};
//!
//! // Initialize only what you need
//! init_graf();
//! init_fonts();
//! init_windows();
//! init_cursor();
//!
//! // Or initialize everything
//! // init_all();
//! ```

use crate::quickdraw::{init_graf as qd_init_graf, qd_globals_mut_ptr};
use crate::sys;
use core::ptr;

/// Initialize QuickDraw (InitGraf).
///
/// This must be called first before any other Toolbox manager.
/// It initializes the QuickDraw graphics system using the crate's
/// internal QDGlobals storage.
#[inline]
pub fn init_graf() {
    unsafe { qd_init_graf(qd_globals_mut_ptr()) };
}

/// Initialize the Font Manager (InitFonts).
///
/// Requires [`init_graf`] to have been called first.
#[inline]
pub fn init_fonts() {
    unsafe { sys::InitFonts() };
}

/// Initialize the Window Manager (InitWindows).
///
/// Requires [`init_fonts`] to have been called first.
#[inline]
pub fn init_windows() {
    unsafe { sys::InitWindows() };
}

/// Initialize the Menu Manager (InitMenus).
///
/// Requires [`init_windows`] to have been called first.
#[inline]
pub fn init_menus() {
    unsafe { sys::InitMenus() };
}

/// Initialize TextEdit (TEInit).
///
/// Requires [`init_menus`] to have been called first.
#[inline]
pub fn te_init() {
    unsafe { sys::TEInit() };
}

/// Initialize the Dialog Manager (InitDialogs).
///
/// Requires [`te_init`] to have been called first.
#[inline]
pub fn init_dialogs() {
    unsafe { sys::InitDialogs(ptr::null_mut()) };
}

/// Initialize the cursor to the arrow (InitCursor).
///
/// Call this after all other initialization is complete.
/// This also seeds the random number generator from the system time.
#[inline]
pub fn init_cursor() {
    unsafe {
        // Seed the random number generator from system time
        sys::GetDateTime(crate::quickdraw::qd_rand_seed_ptr(qd_globals_mut_ptr()));
        sys::InitCursor();
    }
}

/// Initialize all Toolbox managers in the correct order.
///
/// This is a convenience function that calls all initialization functions
/// in the proper sequence:
/// 1. InitGraf (QuickDraw)
/// 2. InitFonts
/// 3. InitWindows
/// 4. InitMenus
/// 5. TEInit
/// 6. InitDialogs
/// 7. InitCursor
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_core::init::init_all;
///
/// init_all();
/// // All managers are now initialized
/// ```
pub fn init_all() {
    init_graf();
    init_fonts();
    init_windows();
    init_menus();
    te_init();
    init_dialogs();
    init_cursor();
}
