//! Preludes organized by Classic Mac OS Toolbox manager.
//!
//! This module provides convenient re-exports of commonly used types, organized
//! by the Classic Mac OS Toolbox manager they belong to.
//!
//! # Usage
//!
//! Import everything:
//! ```rust,ignore
//! use mac_toolbox_core::prelude::*;
//! ```
//!
//! Import specific managers for more control:
//! ```rust,ignore
//! use mac_toolbox_core::prelude::quickdraw::*;
//! use mac_toolbox_core::prelude::windows::*;
//! ```
//!
//! # Modules
//!
//! Each submodule corresponds to a Classic Mac OS Toolbox manager:
//!
//! - [`quickdraw`] - QuickDraw graphics (Rect, Point, RGBColor, etc.)
//! - [`windows`] - Window Manager (Window, WindowHandle, WindowId)
//! - [`events`] - Event Manager (Event, KeyEvent, find_window, etc.)
//! - [`controls`] - Control Manager (ControlHandle, ControlId, etc.)
//! - [`menus`] - Menu Manager (MenuHandle)
//! - [`textedit`] - TextEdit (TextEditHandle, TextStyle, etc.)
//! - [`sound`] - Sound Manager (sys_beep)
//! - [`strings`] - String types and macros (p!, m!, pstr, mstr)
//! - `net` - Open Transport networking (TcpStream, UdpSocket, DnsResolver); without std only
//!
//! For the application framework (`MacApp`, `Application` trait), see `mac-toolbox-app`.

pub mod controls;
pub mod events;
pub mod menus;
mac_toolbox_base::__with_net! {
    pub mod net;
}
pub mod quickdraw;
pub mod sound;
pub mod strings;
pub mod textedit;
pub mod windows;

pub use controls::*;
pub use events::*;
pub use menus::*;
pub use quickdraw::*;
pub use sound::*;
pub use strings::*;
pub use textedit::*;
pub use windows::*;
// Note: net is NOT re-exported by default to avoid polluting the prelude
// Use `use mac_toolbox_core::prelude::net::*;` for networking types
