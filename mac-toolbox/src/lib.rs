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
//! # Example
//!
//! ```rust,ignore
//! #![no_std]
//! #![no_main]
//!
//! use mac_toolbox::sound::sys_beep;
//! use mac_toolbox::os_utils::delay;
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

// Pascal string type
pub mod strings;
pub use strings::{pstr, Pstr15, Pstr255, Pstr27, Pstr31, Pstr32, Pstr63};

// Re-export the p! macro for creating Pascal string literals
pub use mac_toolbox_macros::p;

// Re-export the p_rsrc! macro for creating resource-loaded Pascal strings
pub use mac_toolbox_macros::p_rsrc;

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

// TextEdit (placeholder)
pub mod textedit;

// Dialog Manager (placeholder)
pub mod dialogs;

// Panic alert support (requires panic_alert feature)
#[cfg(feature = "panic_alert")]
pub mod panic;
