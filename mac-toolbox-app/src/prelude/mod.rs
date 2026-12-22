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
//! struct MyApp { window: Option<WindowHandle> }
//!
//! impl Application for MyApp {
//!     fn new() -> Self {
//!         // Create struct with initial values (no context access)
//!         MyApp { window: None }
//!     }
//!
//!     fn init(&mut self, ctx: &mut Ctx) {
//!         // Initialize with context access
//!         let bounds = ctx.screen_bounds().inset_by(50, 50);
//!         self.window = ctx.get::<WindowManager>().create(&bounds, p!("My App"), true);
//!     }
//!
//!     fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
//!         match event {
//!             Event::MenuSelect(raw) => { /* handle menu */ }
//!             _ => {}
//!         }
//!         Command::None
//!     }
//! }
//!
//! #[mac_main]
//! fn main() {
//!     AppBuilder::new().standard().run::<MyApp>();
//! }
//! ```
//!
//! # What's Included
//!
//! ## Framework Types
//!
//! - [`AppBuilder`] - Application builder with manager tracking
//! - [`Application`] - Application trait with single update() method
//! - [`AppContext`] - Runtime context for system services
//! - [`Command`] - Return type from event handlers
//! - [`Event`] - Extended event enum with menu selections
//! - [`RawMenuSelection`] - Raw menu selection data
//!
//! ## Manager Types
//!
//! - Core: [`QuickDraw`], [`FontManager`], [`WindowManager`], [`MenuManager`],
//!         [`TextEdit`], [`DialogManager`], [`CursorManager`]
//! - Optional: `OpenTransport` (without std; a std program uses `std::net`)
//! - Groups: [`StandardManagers`], `NetworkManagers` (without std), [`MinimalManagers`]
//!
//! ## Event Types (from core)
//!
//! - [`MouseEvent`], [`KeyEvent`], [`ActivateEvent`]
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
pub use crate::builder::AppBuilder;
pub use crate::context::AppContext;
pub use crate::runtime::{
    Application, Command, Event, FromRawMenuSelection, RawMenuSelection, RawMenuSelectionExt,
};

// Async tasks
#[cfg(feature = "async")]
pub use crate::tasks::{AppHandle, Task};

// Re-export manager types
pub use crate::manager::{
    Contains, CursorManager, DialogManager, FontManager, HasManager, HasSubsystem, Manager,
    ManagerSet, MenuManager, MinimalManagers, QuickDraw, StandardManagers, TextEdit,
    WindowManager,
};

// Re-export subsystem types
pub use crate::context::{Dialogs, Menus, Text, Windows};

// The networking items: only without std (with std a program uses std::net).
mac_toolbox_core::__with_net! {
    pub use crate::manager::{NetworkManagers, OpenTransport};
    pub use crate::context::Network;
}

// Convenient type aliases for common AppContext configurations
/// Standard application context (most common).
///
/// Use this with `Application` trait implementations:
/// ```rust,ignore
/// impl Application for MyApp {
///     fn new() -> Self { ... }
///     fn init(&mut self, ctx: &mut Ctx) { ... }
///     fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command { ... }
/// }
/// ```
pub type Ctx = AppContext<StandardManagers>;

mac_toolbox_core::__with_net! {
    /// Networking application context (without std).
    ///
    /// Use this when your app needs OpenTransport networking:
    /// ```rust,ignore
    /// impl Application<NetworkManagers> for MyApp {
    ///     fn new() -> Self { ... }
    ///     fn init(&mut self, ctx: &mut NetCtx) { ... }
    ///     fn update(&mut self, event: Event, ctx: &mut NetCtx) -> Command { ... }
    /// }
    /// ```
    pub type NetCtx = AppContext<NetworkManagers>;
}

// Re-export event types from core (these are wrapped in our extended Event enum)
pub use mac_toolbox_core::events::{
    ActivateEvent, DefaultBehaviorResult, DiskEvent, HighLevelEvent, KeyEvent, Modifiers,
    MouseEvent, MouseMovedEvent, ResumeEvent, WindowPart,
};
