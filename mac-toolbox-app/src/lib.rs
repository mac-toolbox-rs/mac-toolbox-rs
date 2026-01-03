//! Application framework for Classic Mac OS (System 7-9).
//!
//! This crate provides a high-level, trait-based framework for building
//! Classic Mac OS applications in Rust. It builds on `mac_toolbox_core`
//! to provide typestate-safe initialization and an event-driven application model.
//!
//! # Features
//!
//! - **Typestate initialization**: The [`MacApp`] type ensures Toolbox managers
//!   are initialized in the correct order at compile time
//! - **Trait-based events**: Implement the [`Application`] trait to handle events
//!   with strongly-typed handlers
//! - **Safe window management**: Create and manage windows with RAII handles
//! - **Menu integration**: Derive `#[menu_bar]` to get type-safe menu selections
//!
//! # Quick Start
//!
//! ```rust,ignore
//! use mac_toolbox_app::prelude::*;
//!
//! struct MyApp {
//!     main_window: Option<WindowHandle>,
//! }
//!
//! impl Application<MyMenu> for MyApp {
//!     fn started(&mut self, ctx: &mut EventContext) {
//!         self.main_window = ctx.create_window(...);
//!     }
//!
//!     fn mouse_down(&mut self, event: MouseEvent, ctx: &mut EventContext) {
//!         // Handle mouse clicks
//!     }
//!
//!     fn menu_command(&mut self, selection: MyMenu, ctx: &mut EventContext) {
//!         match selection {
//!             MyMenu::File(FileMenu::Quit) => ctx.quit(),
//!             _ => {}
//!         }
//!     }
//! }
//!
//! fn main() {
//!     MacApp::new().init_all().run(MyApp { main_window: None });
//! }
//! ```
//!
//! # Crate Organization
//!
//! - [`app`]: Main application types ([`MacApp`], [`Application`], [`EventContext`])
//! - [`events`]: Re-exports event types from `mac_toolbox_core`
//! - [`prelude`]: Convenient re-exports for `use mac_toolbox_app::prelude::*`
//!
//! # Relationship to `mac_toolbox_core`
//!
//! This crate depends on `mac_toolbox_core` and re-exports it for convenience.
//! If you need lower-level access to Toolbox functions, you can use the core
//! crate directly:
//!
//! ```rust,ignore
//! use mac_toolbox_core::init::{init_graf, init_fonts, init_windows};
//! use mac_toolbox_core::events::{EventRecord, wait_next_event};
//!
//! // Manual event loop without the Application trait
//! init_graf();
//! init_fonts();
//! init_windows();
//!
//! let mut event = EventRecord::new();
//! loop {
//!     wait_next_event(0xFFFF, &mut event, 1);
//!     // Handle events manually...
//! }
//! ```

#![no_std]

pub mod app;
pub mod events;
pub mod prelude;

// Re-export core crate for convenience
pub use mac_toolbox_core as core;

// Re-export main types at crate root
pub use app::{
    Application, ControlFlow, EventContext, MacApp, Ready, WindowsInitialized, WithDialogs,
    WithFonts, WithMenus, WithNetwork, WithQuickDraw, WithTextEdit, WithWindows,
};
