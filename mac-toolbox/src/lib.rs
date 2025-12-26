//! Rust bindings for PowerPC Classic Mac OS (System 7-9)
//!
//! This crate provides safe Rust wrappers for the Mac OS Toolbox APIs.
//!
//! # Memory Management
//!
//! Classic Mac OS uses relocatable memory blocks called "handles" to reduce heap
//! fragmentation. The Memory Manager can move handle data to compact the heap,
//! so handles must be locked before accessing their contents.
//!
//! This crate provides:
//! - [`Handle<T>`]: Safe wrapper for a single value in relocatable memory
//! - [`Hrc<T>`]: Reference-counted handle for shared ownership
//! - [`collections::HVec<T>`]: A growable array using handle-based storage
//! - [`collections::HHashMap<K, V>`]: Hash map using handle-based storage
//! - [`collections::StringHandle`]: MacRoman-encoded string (Pascal format)
//! - [`strings::pstr`]: Pascal string slice type for Toolbox FFI
//! - [`MacAllocator`]: A global allocator using `NewPtr` (requires `alloc` feature)
//!
//! # Pascal Strings
//!
//! ```rust,ignore
//! use mac_toolbox::p;
//! use mac_toolbox::strings::pstr;
//!
//! // Compile-time Pascal string literal
//! const APP_NAME: &pstr = p!("My Mac App");
//!
//! // Pass to Toolbox functions
//! unsafe { SetWTitle(window, APP_NAME.as_ptr()); }
//! ```
//!
//! # Quick Start
//!
//! Use the prelude for convenient imports:
//!
//! ```rust,ignore
//! #![no_std]
//! #![no_main]
//!
//! use mac_toolbox::prelude::*;
//! use mac_toolbox::prelude::app::*;  // App framework is opt-in
//! use mac_toolbox_macros::mac_main;
//!
//! #[mac_main]
//! fn main() {
//!     let app = MacApp::new().init_all();
//!     // ... your app code
//! }
//! ```
//!
//! The prelude is organized by Classic Mac OS Toolbox managers:
//! - `prelude::quickdraw` - QuickDraw graphics (Rect, Point, RGBColor)
//! - `prelude::windows` - Window Manager (Window, WindowHandle)
//! - `prelude::events` - Event Manager (MouseEvent, KeyEvent)
//! - `prelude::controls` - Control Manager (ControlHandle)
//! - `prelude::menus` - Menu Manager (Menu, MenuBar)
//! - `prelude::textedit` - TextEdit (TextEditHandle, TextStyle)
//! - `prelude::sound` - Sound Manager (sys_beep)
//! - `prelude::strings` - String types (p!, m!, pstr, mstr)
//! - `prelude::app` - Application framework (opt-in)
//!
//! # Simple Example
//!
//! ```rust,ignore
//! #![no_std]
//! #![no_main]
//!
//! use mac_toolbox::prelude::sound::*;
//! use mac_toolbox::os::delay;
//! use mac_toolbox_macros::mac_main;
//!
//! #[mac_main]
//! fn main() {
//!     sys_beep(30);
//!     delay(60);
//! }
//! ```
//!
//! # Using Handles
//!
//! ```rust,ignore
//! use mac_toolbox::handle::Handle;
//! use mac_toolbox::collections::HVec;
//!
//! // Single value in relocatable memory
//! let h = Handle::new(42u32);
//! {
//!     let guard = h.lock();  // immutable access
//!     assert_eq!(*guard, 42);
//! }
//! h.with_mut(|val| *val = 100);  // mutable access
//!
//! // Growable array in relocatable memory
//! let mut hv = HVec::new();
//! hv.push(1);
//! hv.push(2);
//! {
//!     let guard = hv.lock();
//!     for val in guard.iter() {
//!         // ...
//!     }
//! }
//! ```

#![no_std]

pub extern crate mac_toolbox_sys;

// Re-export raw FFI bindings for advanced users
pub use mac_toolbox_sys as sys;

// Error types
pub mod error;

// Allocator module (requires "alloc" feature)
#[cfg(feature = "alloc")]
pub mod alloc;

// Handle-based memory management (core types)
pub mod handle;

// Handle-based collections
pub mod collections;

// MacRoman encoding support (behind utf8 feature)
#[cfg(feature = "utf8")]
pub mod encoding;

// String types (Pascal and MacRoman)
pub mod strings;
pub use strings::{mstr, pstr, Pstr15, Pstr255, Pstr27, Pstr31, Pstr32, Pstr63};

// Re-export macros for string literals
/// Creates a Pascal string literal at compile time.
/// See [`mac_toolbox_macros::p!`] for details.
pub use mac_toolbox_macros::p;

/// Creates a MacRoman string literal at compile time.
/// See [`mac_toolbox_macros::m!`] for details.
pub use mac_toolbox_macros::m;

// Sound toolbox functions
pub mod sound;

// OSUtils toolbox functions
pub mod os;

// Process management functions
pub mod processes;

// MacMemory memory management
pub mod mem;

// QuickDraw graphics
pub mod quickdraw;

// Window Manager
pub mod windows;

// Application initialization with typestate safety
pub mod app;
pub use app::{
    Application, ControlFlow, EventContext, MacApp, Ready, WindowsInitialized, WithDialogs,
    WithFonts, WithMenus, WithQuickDraw, WithTextEdit, WithWindows,
};
pub use quickdraw::QuickDraw;

// Event Manager
pub mod events;

// Font Manager (placeholder)
pub mod fonts;

// Menu Manager
pub mod menus;

// Control Manager
pub mod controls;
pub use controls::{ControlHandle, ControlHit, ControlId};

// TextEdit
pub mod textedit;
pub use textedit::{FaceStyle, StyleMode, TextEditHandle, TextEditId, TextStyle};

// Dialog Manager (placeholder)
pub mod dialogs;

// Prelude for common imports
pub mod prelude;

// Panic alert support (requires panic_alert feature)
#[cfg(feature = "panic_alert")]
pub mod panic;
