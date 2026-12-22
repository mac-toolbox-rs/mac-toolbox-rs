//! Application framework for Classic Mac OS (System 7-9).
//!
//! This crate provides a high-level, trait-based framework for building
//! Classic Mac OS applications in Rust. It builds on `mac_toolbox_core`
//! to provide compile-time safe initialization and an event-driven application model.
//!
//! # Quick Start
//!
//! ```rust,ignore
//! use mac_toolbox_app::prelude::*;
//! use mac_toolbox_macros::mac_main;
//!
//! struct MyApp {
//!     window: Option<WindowHandle>,
//! }
//!
//! impl Application for MyApp {
//!     fn new(ctx: &AppContext) -> Self {
//!         let bounds = ctx.screen_bounds().inset_by(50, 50);
//!         let window = ctx.create_window(&bounds, p!("My App"), true);
//!         if let Some(ref w) = window {
//!             w.show();
//!         }
//!         MyApp { window }
//!     }
//!
//!     fn update(&mut self, event: Event, ctx: &mut AppContext) -> Command {
//!         match event {
//!             Event::MenuSelect(raw) => {
//!                 if let Some(sel) = raw.as_menu::<MenuSelection>() {
//!                     match sel {
//!                         MenuSelection::File(FileMenu::Quit) => return Command::Quit,
//!                         _ => {}
//!                     }
//!                 }
//!                 Command::None
//!             }
//!             _ => Command::None,
//!         }
//!     }
//! }
//!
//! #[mac_main]
//! fn main() {
//!     AppBuilder::new()
//!         .standard()
//!         .run::<MyApp>();
//! }
//! ```
//!
//! That is a program without std (`#![no_std]`, `#![no_main]`). With the
//! feature `std` the same program has an ordinary `fn main` and no
//! attribute; the framework installs the panic alert's hook and runs the
//! `at_exit` hooks by itself (`examples/std_demo.rs`).
//!
//! # Manager System
//!
//! The manager system provides zero-cost compile-time verification that
//! Toolbox managers are initialized in the correct order:
//!
//! - [`manager::QuickDraw`] - Graphics subsystem (no dependencies)
//! - [`manager::FontManager`] - Font handling (requires QuickDraw)
//! - [`manager::WindowManager`] - Window handling (requires FontManager)
//! - [`manager::MenuManager`] - Menu bar and menus (requires WindowManager)
//! - [`manager::TextEdit`] - Text editing (requires MenuManager)
//! - [`manager::DialogManager`] - Dialogs and alerts (requires TextEdit)
//! - [`manager::CursorManager`] - Cursor handling (requires DialogManager)
//! - `manager::OpenTransport` - Networking (requires CursorManager; without std only)
//!
//! # Convenience Methods
//!
//! Use convenience methods to initialize common manager combinations:
//!
//! ```rust,ignore
//! // All standard managers
//! AppBuilder::new().standard().run::<MyApp>();
//!
//! // Standard + networking (without std; see "Networking" below)
//! AppBuilder::new().network().run::<MyApp>();
//!
//! // Minimal (QuickDraw + FontManager + WindowManager), for an
//! // `impl Application<MinimalManagers> for MyApp`
//! AppBuilder::new().minimal().run::<MyApp>();
//! ```
//!
//! # Networking
//!
//! With the feature `std` a program's networking is `std::net`, which works
//! from any thread (a worker reports to the window through a
//! `std::sync::mpsc` channel that `Application::idle` empties). The
//! framework's own networking, Open Transport and MacTCP, is then not there:
//! no `OpenTransport` manager, no `NetworkManagers`, no `.network()`, no
//! `Network` subsystem, and nothing of it is started, closed or linked.
//! Without std those are the program's networking (main thread only;
//! `mac_toolbox_core::net`).
//!
//! # Async tasks and the thread pool
//!
//! With the feature `async` the event loop is an executor: `ctx.spawn` starts
//! a task, which waits for timers, files, the network or (with `std`) a
//! closure on the thread pool without holding the window, and changes the
//! application through an `AppHandle`. See the module `tasks`.
//!
//! # Crate Organization
//!
//! - [`manager`]: Zero-cost manager types for Toolbox subsystems
//! - [`builder`]: Application builder with compile-time manager tracking
//! - [`runtime`]: Application trait, events, and commands
//! - [`context`]: Manager-gated application context
//! - [`events`]: Re-exports event types from `mac_toolbox_core`
//! - [`prelude`]: Convenient re-exports

#![no_std]
#[cfg(feature = "std")]
extern crate std;
#[cfg(feature = "async")]
extern crate alloc;

// API modules
pub mod builder;
pub mod context;
pub mod manager;
pub mod runtime;
#[cfg(feature = "async")]
pub mod tasks;

// Utility modules
pub mod events;
pub mod prelude;

// Re-export core crate for convenience
pub use mac_toolbox_core as core;

// Re-export API at crate root
pub use builder::AppBuilder;
/// async/await over the Mac's own asynchronous calls, and the thread pool
/// (`mac-toolbox-async`; feature `async`).
#[cfg(feature = "async")]
pub use mac_toolbox_async as aio;
#[cfg(feature = "async")]
pub use tasks::{AppHandle, Task};
pub use context::{AppContext, Dialogs, Menus, Text, Windows};
pub use manager::{
    CursorManager, DialogManager, FontManager, HasSubsystem, MenuManager, QuickDraw,
    StandardManagers, TextEdit, WindowManager,
};
// The networking items: only without std (with std a program uses std::net).
mac_toolbox_core::__with_net! {
    pub use context::Network;
    pub use manager::{NetworkManagers, OpenTransport};
}
pub use runtime::{
    Application, Command, Event, FromRawMenuSelection, RawMenuSelection, RawMenuSelectionExt,
};
