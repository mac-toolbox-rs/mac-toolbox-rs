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

// With std (feature `std`) a manager may be started from two places: the
// console window that `println!` opens (`crate::console`) and the program's
// own start-up. Each `init_*` then runs its call the first time only, so the
// order is kept and nothing is started twice. Without std each call is made
// every time, as before.
const GRAF: u8 = 1;
const FONTS: u8 = 2;
const WINDOWS: u8 = 4;
const MENUS: u8 = 8;
const TE: u8 = 16;
const DIALOGS: u8 = 32;

#[cfg(feature = "std")]
static STARTED: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);

/// True when the manager `bit` is to be started now.
#[cfg(feature = "std")]
#[inline]
fn once(bit: u8) -> bool {
    use core::sync::atomic::Ordering::Relaxed;
    STARTED.fetch_or(bit, Relaxed) & bit == 0
}

#[cfg(not(feature = "std"))]
#[inline(always)]
fn once(_bit: u8) -> bool {
    true
}

/// Tells whether QuickDraw has been started through this module (always
/// false without the feature `std`, which does not keep track).
#[cfg(feature = "std")]
pub fn quickdraw_started() -> bool {
    STARTED.load(core::sync::atomic::Ordering::Relaxed) & GRAF != 0
}

/// Initialize QuickDraw (InitGraf).
///
/// This must be called first before any other Toolbox manager.
/// It initializes the QuickDraw graphics system using the crate's
/// internal QDGlobals storage.
///
/// With std (feature `std`) the first call also does what `#[mac_main]` does
/// for a program without std, so that an ordinary `fn main` needs nothing
/// more: on A/UX it enters the Macintosh environment
/// ([`crate::processes::enter`]), and it sets the framework's panic hook if
/// that is not set yet (on A/UX; elsewhere it is set before `main`; see
/// [`crate::panic_alert`]).
#[inline]
pub fn init_graf() {
    crate::main_thread::assert_main("init::init_graf");
    init_graf_any_thread()
}

/// [`init_graf`] without the main-thread check, for the console, which the C
/// library's proxy threads (Thread Manager threads of the main task, which
/// may call the Toolbox) call.
#[inline]
pub(crate) fn init_graf_any_thread() {
    if once(GRAF) {
        #[cfg(all(feature = "std", target_os = "aux"))]
        crate::processes::enter();
        #[cfg(feature = "std")]
        crate::panic_alert::install_once();
        unsafe { qd_init_graf(qd_globals_mut_ptr()) };
    }
}

/// Initialize the Font Manager (InitFonts).
///
/// Requires [`init_graf`] to have been called first.
#[inline]
pub fn init_fonts() {
    crate::main_thread::assert_main("init::init_fonts");
    init_fonts_any_thread()
}

#[inline]
pub(crate) fn init_fonts_any_thread() {
    if once(FONTS) {
        unsafe { sys::InitFonts() };
    }
}

/// Initialize the Window Manager (InitWindows).
///
/// Requires [`init_fonts`] to have been called first.
#[inline]
pub fn init_windows() {
    crate::main_thread::assert_main("init::init_windows");
    init_windows_any_thread()
}

#[inline]
pub(crate) fn init_windows_any_thread() {
    if once(WINDOWS) {
        unsafe { sys::InitWindows() };
    }
}

/// Starts the Window Manager with `start` if it is not started; what that
/// says, or `false`. For `windows::floating::init`.
#[inline]
pub(crate) fn init_windows_with(start: impl FnOnce() -> bool) -> bool {
    once(WINDOWS) && start()
}

/// Initialize the Menu Manager (InitMenus).
///
/// Requires [`init_windows`] to have been called first.
#[inline]
pub fn init_menus() {
    crate::main_thread::assert_main("init::init_menus");
    if once(MENUS) {
        unsafe { sys::InitMenus() };
    }
}

/// Initialize TextEdit (TEInit).
///
/// Requires [`init_menus`] to have been called first.
#[inline]
pub fn te_init() {
    crate::main_thread::assert_main("init::te_init");
    if once(TE) {
        unsafe { sys::TEInit() };
    }
}

/// Initialize the Dialog Manager (InitDialogs).
///
/// Requires [`te_init`] to have been called first.
#[inline]
pub fn init_dialogs() {
    crate::main_thread::assert_main("init::init_dialogs");
    if once(DIALOGS) {
        unsafe { sys::InitDialogs(None) };
    }
}

/// Initialize the cursor to the arrow (InitCursor).
///
/// Call this after all other initialization is complete.
/// This also seeds the random number generator from the system time.
#[inline]
pub fn init_cursor() {
    crate::main_thread::assert_main("init::init_cursor");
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
    crate::main_thread::assert_main("init::init_all");
    init_graf();
    init_fonts();
    init_windows();
    init_menus();
    te_init();
    init_dialogs();
    init_cursor();
}
