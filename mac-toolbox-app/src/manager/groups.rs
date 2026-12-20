//! Predefined manager groups for common configurations.
//!
//! This module provides type aliases for common manager combinations,
//! making it easy to initialize a standard set of managers.
//!
//! The types use a cons-list structure: `(Head, Tail)` where each
//! manager is prepended to the rest.

use super::core::{
    CursorManager, DialogManager, FontManager, MenuManager, QuickDraw, TextEdit, WindowManager,
};

/// Minimal managers for simple graphics applications.
///
/// Includes only QuickDraw, Font Manager, and Window Manager.
/// Use this for applications that don't need menus, dialogs, or text editing.
///
/// Structure: `(WindowManager, (FontManager, (QuickDraw, ())))`
///
/// # Example
///
/// ```rust,ignore
/// AppBuilder::new()
///     .minimal()  // QuickDraw + FontManager + WindowManager
///     .run::<MySimpleApp>();
/// ```
pub type MinimalManagers = (WindowManager, (FontManager, (QuickDraw, ())));

/// Standard managers for typical applications.
///
/// Includes all core managers in the correct initialization order:
/// QuickDraw, Font Manager, Window Manager, Menu Manager, TextEdit,
/// Dialog Manager, and Cursor Manager.
///
/// Structure: `(CursorManager, (DialogManager, (TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ())))))))`
///
/// # Example
///
/// ```rust,ignore
/// AppBuilder::new()
///     .standard()  // All standard managers
///     .run::<MyApp>();
/// ```
pub type StandardManagers = (
    CursorManager,
    (
        DialogManager,
        (TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))))),
    ),
);

mac_toolbox_core::__with_net! {
    /// Network-enabled managers for applications that need networking.
    ///
    /// Includes all standard managers plus OpenTransport. Only without std:
    /// a program with the feature `std` uses `std::net`.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// AppBuilder::new()
    ///     .network()  // All standard managers + OpenTransport
    ///     .run::<MyNetworkApp>();
    /// ```
    pub type NetworkManagers = (super::optional::OpenTransport, StandardManagers);
}
