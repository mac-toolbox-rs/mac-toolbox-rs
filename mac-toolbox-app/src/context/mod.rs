//! Application context and manager-gated subsystem APIs.
//!
//! This module provides the [`AppContext`] type and subsystem APIs that
//! are accessible via `ctx.get::<Manager>()`.
//!
//! # Subsystem Pattern
//!
//! Each manager that provides APIs implements [`HasSubsystem`], defining
//! a subsystem type that bundles related functionality:
//!
//! - [`Windows`] - Window and control creation (requires [`WindowManager`])
//! - [`Menus`] - Menu bar setup (requires [`MenuManager`])
//! - [`Dialogs`] - Modal dialogs and alerts (requires [`DialogManager`])
//! - [`Text`] - TextEdit field creation (requires [`TextEdit`])
//! - `Network` - TCP, UDP, DNS networking (requires `OpenTransport`; without std only:
//!   a program with the feature `std` uses `std::net`)
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox_app::prelude::*;
//!
//! fn update(&mut self, event: Event, ctx: &mut AppContext) -> Command {
//!     // Create a window via the Windows subsystem
//!     let handle = ctx.get::<WindowManager>().create(&bounds, p!("Title"), true);
//!
//!     // Set up menus via the Menus subsystem
//!     ctx.get::<MenuManager>().setup::<MenuSelection>();
//!
//!     // Show a dialog via the Dialogs subsystem
//!     ctx.get::<DialogManager>().modal::<AboutDialog>();
//!
//!     Command::None
//! }
//! ```
//!
//! [`HasSubsystem`]: crate::manager::HasSubsystem
//! [`WindowManager`]: crate::manager::WindowManager
//! [`MenuManager`]: crate::manager::MenuManager
//! [`DialogManager`]: crate::manager::DialogManager
//! [`TextEdit`]: crate::manager::TextEdit

mod core;
mod dialogs;
mod menus;
mac_toolbox_core::__with_net! {
    mod network;
}
mod text;
mod windows;

// Re-export AppContext from manager module (it's defined there for trait coherence)
pub use crate::manager::{AppContext, AppContextBase};

// Re-export subsystem types
pub use dialogs::Dialogs;
pub use menus::Menus;
mac_toolbox_core::__with_net! {
    pub use network::Network;
}
pub use text::Text;
pub use windows::Windows;

// The core module provides impl blocks on AppContext for manager-independent methods
