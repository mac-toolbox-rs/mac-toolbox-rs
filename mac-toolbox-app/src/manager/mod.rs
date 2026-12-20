//! Zero-cost manager system for Classic Mac OS Toolbox initialization.
//!
//! This module provides a type-level system for ensuring Toolbox managers
//! are initialized in the correct order at compile time.
//!
//! # Overview
//!
//! The Mac Toolbox requires managers to be initialized in a specific order:
//!
//! 1. QuickDraw (InitGraf)
//! 2. Font Manager (InitFonts)
//! 3. Window Manager (InitWindows)
//! 4. Menu Manager (InitMenus)
//! 5. TextEdit (TEInit)
//! 6. Dialog Manager (InitDialogs)
//! 7. Cursor Manager (InitCursor)
//!
//! The manager system encodes these dependencies at the type level, so
//! the compiler prevents incorrect initialization order.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox_app::{AppBuilder, Application};
//! use mac_toolbox_app::manager::{QuickDraw, FontManager, WindowManager};
//!
//! // Build with specific managers
//! AppBuilder::new()
//!     .add_manager::<QuickDraw>()
//!     .add_manager::<FontManager>()
//!     .add_manager::<WindowManager>()
//!     .run::<MyApp>();
//!
//! // Or use convenience methods
//! AppBuilder::new()
//!     .standard()  // All standard managers
//!     .run::<MyApp>();
//! ```

mod core;
mod groups;
// Open Transport: only without std (with std a program uses std::net)
mac_toolbox_core::__with_net! {
    mod optional;
}
mod set;
mod traits;

// Re-export core managers
pub use self::core::{
    CursorManager, DialogManager, FontManager, MenuManager, QuickDraw, TextEdit, WindowManager,
};

// Re-export optional managers (without std)
mac_toolbox_core::__with_net! {
    pub use self::optional::OpenTransport;
}

// Re-export manager groups
pub use self::groups::{MinimalManagers, StandardManagers};
mac_toolbox_core::__with_net! {
    pub use self::groups::NetworkManagers;
}

// Re-export traits and context types
pub use self::traits::{AppContext, AppContextBase, Contains, HasManager, HasSubsystem, Manager, ManagerSet};

