//! Optional Toolbox managers.
//!
//! This module provides managers for optional Toolbox subsystems that
//! may not be needed by all applications.

use super::core::{
    CursorManager, DialogManager, FontManager, MenuManager, QuickDraw, TextEdit, WindowManager,
};
use super::traits::Manager;
use core::cell::UnsafeCell;

// ============================================================================
// OpenTransport - Networking (requires CursorManager)
// ============================================================================

/// Framework-managed OpenTransport storage.
///
/// This is stored here so the framework can automatically shut down
/// OpenTransport in the correct order (before `exit_to_shell`).
///
/// Uses `UnsafeCell` to avoid Rust 2024 edition warnings about `static mut`.
/// Safety: Classic Mac OS is single-threaded, so this static is safe.
/// Only the framework should access this - users access networking
/// through [`AppContext`](crate::AppContext) methods.
struct OpenTransportStorage(UnsafeCell<Option<mac_toolbox_core::net::OpenTransport>>);

// Safety: only the main thread touches it. This module is compiled without
// std only (`__with_net!`; a std program uses `std::net`), so the program has
// one thread, and the framework reaches the storage through `AppContext`.
unsafe impl Sync for OpenTransportStorage {}

static OPEN_TRANSPORT: OpenTransportStorage = OpenTransportStorage(UnsafeCell::new(None));

/// OpenTransport networking manager.
///
/// OpenTransport provides TCP, UDP, and DNS networking on Classic Mac OS.
/// It requires all standard managers to be initialized first.
///
/// # Usage
///
/// ```rust,ignore
/// AppBuilder::new()
///     .standard()  // Initializes all standard managers
///     .add_manager::<OpenTransport>()  // Add networking
///     .run::<MyApp>();
/// ```
///
/// # Shutdown
///
/// The framework automatically shuts down OpenTransport before
/// `exit_to_shell()` to prevent crashes.
pub struct OpenTransport;

impl Manager for OpenTransport {
    // Depends on CursorManager and all its dependencies (the full standard chain)
    type Dependencies = (
        CursorManager,
        (
            DialogManager,
            (TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))))),
        ),
    );

    fn init() {
        mac_toolbox_core::main_thread::assert_main("OpenTransport::init");
        match mac_toolbox_core::net::OpenTransport::init() {
            Ok(ot) => {
                // Safety: Single-threaded Mac OS, framework controls lifecycle
                unsafe {
                    *OPEN_TRANSPORT.0.get() = Some(ot);
                }
            }
            Err(_) => {
                // OpenTransport not available - this will cause issues if
                // networking is attempted. The framework could handle this
                // more gracefully in the future.
            }
        }
    }

    /// Shut down OpenTransport.
    ///
    /// This is called automatically by the framework when the event loop exits.
    /// It must be called before `exit_to_shell()` to prevent crashes.
    fn shutdown() {
        mac_toolbox_core::main_thread::assert_main("OpenTransport::shutdown");
        // Safety: Single-threaded Mac OS, framework controls lifecycle
        unsafe {
            if let Some(ot) = (*OPEN_TRANSPORT.0.get()).take() {
                ot.shutdown();
            }
        }
    }
}

impl OpenTransport {

    /// Check if OpenTransport is available.
    #[allow(dead_code)]
    pub(crate) fn is_available() -> bool {
        // Safety: Single-threaded Mac OS
        unsafe { (*OPEN_TRANSPORT.0.get()).is_some() }
    }
}
