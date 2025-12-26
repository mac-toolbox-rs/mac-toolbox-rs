//! Prelude for convenient imports.
//!
//! This module re-exports commonly used types from both the application framework
//! and the core crate, organized for convenient `use mac_toolbox_app::prelude::*`.
//!
//! # Usage
//!
//! ```rust,ignore
//! use mac_toolbox_app::prelude::*;
//!
//! struct MyApp { ... }
//!
//! impl Application<MyMenu> for MyApp {
//!     fn started(&mut self, ctx: &mut EventContext) {
//!         // All common types are available
//!     }
//! }
//! ```
//!
//! # What's Included
//!
//! ## Framework Types
//!
//! - [`MacApp`], [`Application`], [`EventContext`], [`ControlFlow`]
//! - State markers: [`Ready`], [`WithWindows`], etc.
//!
//! ## Event Types
//!
//! - [`Event`], [`MouseEvent`], [`KeyEvent`], [`ActivateEvent`]
//! - [`WindowPart`], [`DefaultBehaviorResult`]
//!
//! ## Core Types (from `mac_toolbox_core::prelude`)
//!
//! - QuickDraw: [`Rect`], [`Point`], [`RGBColor`]
//! - Windows: [`WindowHandle`], [`WindowId`]
//! - Controls: [`ControlHandle`], [`ControlId`]
//! - Menus: [`MenuHandle`], [`MenuBar`]
//! - TextEdit: [`TextEditHandle`]
//! - Strings: [`pstr`], [`mstr`], [`p!`], [`m!`]

// Re-export everything from core prelude
pub use mac_toolbox_core::prelude::*;

// Re-export framework types
pub use crate::app::{
    Application, ControlFlow, EventContext, MacApp, Ready, WindowsInitialized, WithDialogs,
    WithFonts, WithMenus, WithQuickDraw, WithTextEdit, WithWindows,
};

// Re-export event types
pub use crate::events::{
    ActivateEvent, DefaultBehaviorResult, DiskEvent, Event, HighLevelEvent, KeyEvent, Modifiers,
    MouseEvent, MouseMovedEvent, ResumeEvent, WindowPart,
};
