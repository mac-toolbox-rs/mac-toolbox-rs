//! Preludes organized by Classic Mac OS Toolbox manager.
//!
//! This module provides convenient re-exports of commonly used types, organized
//! by the Classic Mac OS Toolbox manager they belong to.
//!
//! # Usage
//!
//! Import everything (recommended for most apps):
//! ```rust,ignore
//! use mac_toolbox::prelude::*;
//! use mac_toolbox::prelude::app::*;  // App framework is opt-in
//! ```
//!
//! Import specific managers for more control:
//! ```rust,ignore
//! use mac_toolbox::prelude::quickdraw::*;
//! use mac_toolbox::prelude::windows::*;
//! ```
//!
//! # Modules
//!
//! Each submodule corresponds to a Classic Mac OS Toolbox manager:
//!
//! - [`quickdraw`] - QuickDraw graphics (Rect, Point, RGBColor, etc.)
//! - [`windows`] - Window Manager (Window, WindowHandle, WindowId)
//! - [`events`] - Event Manager (MouseEvent, KeyEvent, etc.)
//! - [`controls`] - Control Manager (ControlHandle, ControlId, etc.)
//! - [`menus`] - Menu Manager (MenuHandle)
//! - [`textedit`] - TextEdit (TextEditHandle, TextStyle, etc.)
//! - [`sound`] - Sound Manager (sys_beep)
//! - [`strings`] - String types and macros (p!, m!, pstr, mstr)
//! - [`app`] - Application framework (opt-in, not included in `*`)

pub mod app;
pub mod controls;
pub mod events;
pub mod menus;
pub mod quickdraw;
pub mod sound;
pub mod strings;
pub mod textedit;
pub mod windows;

// Default prelude includes all managers except app framework.
// The app framework is opt-in: `use mac_toolbox::prelude::app::*;`
pub use controls::*;
pub use events::*;
pub use menus::*;
pub use quickdraw::*;
pub use sound::*;
pub use strings::*;
pub use textedit::*;
pub use windows::*;
