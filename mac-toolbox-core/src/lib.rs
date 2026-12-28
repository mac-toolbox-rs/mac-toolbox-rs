//! Core Rust bindings for PowerPC Classic Mac OS (System 7-9)
//!
//! This crate provides memory-safe, imperative Rust wrappers for the Mac OS
//! Toolbox APIs. For a higher-level application framework with typestate
//! initialization and the `Application` trait, see `mac-toolbox-app`.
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
//! - [`alloc::MacAllocator`]: the Memory Manager as an allocator: of one
//!   collection (`Vec::new_in`), and without std a global allocator
//!
//! # Initialization
//!
//! Use the [`init`] module for standalone Toolbox initialization:
//!
//! ```rust,ignore
//! use mac_toolbox_core::init::{init_graf, init_fonts, init_windows, init_cursor};
//!
//! // Initialize managers in order
//! init_graf();
//! init_fonts();
//! init_windows();
//! init_cursor();
//!
//! // Or use init_all() for convenience
//! // init::init_all();
//! ```
//!
//! # Pascal Strings
//!
//! ```rust,ignore
//! use mac_toolbox_core::p;
//! use mac_toolbox_core::strings::pstr;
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
//! use mac_toolbox_core::prelude::*;
//! use mac_toolbox_core::init;
//! use mac_toolbox_macros::mac_main;
//!
//! #[mac_main]
//! fn main() {
//!     init::init_all();
//!     // ... your app code
//! }
//! ```
//!
//! The prelude is organized by Classic Mac OS Toolbox managers:
//! - `prelude::quickdraw` - QuickDraw graphics (Rect, Point, RGBColor)
//! - `prelude::windows` - Window Manager (Window, WindowHandle)
//! - `prelude::events` - Event Manager (Event, KeyEvent, find_window)
//! - `prelude::controls` - Control Manager (ControlHandle)
//! - `prelude::menus` - Menu Manager (Menu, MenuBar)
//! - `prelude::textedit` - TextEdit (TextEditHandle, TextStyle)
//! - `prelude::sound` - Sound Manager (sys_beep)
//! - `prelude::strings` - String types (p!, m!, pstr, mstr)
//!
//! # Simple Example
//!
//! ```rust,ignore
//! #![no_std]
//! #![no_main]
//!
//! use mac_toolbox_core::prelude::sound::*;
//! use mac_toolbox_core::os::delay;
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
//! use mac_toolbox_core::handle::Handle;
//! use mac_toolbox_core::collections::HVec;
//!
//! // Single value in relocatable memory
//! let mut h = Handle::new(42u32);
//! {
//!     let guard = h.lock();  // locked where it is; its state put back after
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
// A function the Toolbox calls back (a control action procedure) uses the
// Pascal convention.
#![feature(abi_pascal)]
#![cfg_attr(target_arch = "m68k", feature(asm_experimental_arch))]

// With the feature `std` the program uses Rust's standard library as well.
#[cfg(feature = "std")]
extern crate std;

pub extern crate mac_toolbox_sys;

// Re-export raw FFI bindings for advanced users
pub use mac_toolbox_sys as sys;

// The Toolbox base layer: windows, QuickDraw, events, files, strings,
// collections and networking live in `mac-toolbox-base` (which the standard
// library port can depend on) and are re-exported here under their old paths.
pub use mac_toolbox_base::{
    collections, compat, error, events, files, handle, init, main_thread, mem, memplan, os,
    processes, quickdraw, strings,
};

// Open Transport and MacTCP: only without std (with std a program uses
// std::net). `__with_net!` follows mac-toolbox-base's feature, so a `std`
// turned on there by another crate of the build hides it here too.
mac_toolbox_base::__with_net! {
    pub use mac_toolbox_base::net;
}
#[doc(hidden)]
pub use mac_toolbox_base::__with_net;
// The other macros that follow mac-toolbox-base's feature `std` (see there).
#[doc(hidden)]
pub use mac_toolbox_base::{__std_replaces, __with_std, __without_std};

// MacRoman encoding support (behind utf8 feature)
#[cfg(feature = "utf8")]
pub use mac_toolbox_base::encoding;

// Where `println!` goes in a program that uses std
#[cfg(all(feature = "std", not(target_os = "aux")))]
pub use mac_toolbox_base::console;
pub use mac_toolbox_base::mac_memory;

// `hvec!`, exported at the base crate's root
pub use mac_toolbox_base::hvec;

// The Memory Manager as a Rust allocator (the type only: a program gets a
// global allocator with `#[mac_main(with_alloc)]`)
pub mod alloc;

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

// Resources by type, ID or name
pub mod resources;

// Window Manager: the base layer's wrappers plus `WindowTemplate`, which is
// implemented for a `mac_toolbox_rsrc` type and so cannot live in the base.
pub mod windows {
    pub use crate::window_template::WindowTemplate;
    pub use mac_toolbox_base::windows::*;
}
mod window_template;

pub use quickdraw::QuickDraw;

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

/// Called by `#[mac_main]`'s entry point before the program's `main`: on
/// 68k sets the stack's size (`stack`: `#[mac_main(stack = BYTES)]`, 0 for
/// [`mem::default_stack_size`]; see [`mem::set_stack_size`]), then with
/// the feature `panic_alert` sets aside the memory the panic alert needs
/// ([`panic::reserve_memory`]); then, on 68k, the memory reserve that the
/// Toolbox gets when the heap is full (`mem::reserve_intact`; nothing with
/// std, on A/UX or on PowerPC).
#[doc(hidden)]
#[inline(always)]
pub fn __at_start(stack: usize) {
    mac_toolbox_base::mem::__start_stack(stack);
    #[cfg(feature = "panic_alert")]
    panic::reserve_memory();
    mac_toolbox_base::mem::__install_reserve();
}

// The serial ports (mac-toolbox-base's)
pub use mac_toolbox_base::serial;

// The clipboard (added at the end)
pub mod scrap;

// The Notification Manager (mac-toolbox-base's)
pub use mac_toolbox_base::notification;

// Pages of HTML (mac-toolbox-base's)
pub use mac_toolbox_base::html;

// Scripts, input and the screen (mac-toolbox-base's)
pub use mac_toolbox_base::{input, screen, script};

// The Finder's requests, and terminals for UNIX programs
pub use mac_toolbox_base::apple_events;
#[cfg(all(feature = "std", target_arch = "powerpc"))]
pub use mac_toolbox_base::unix;

// Controls drawn by the Appearance Manager (at the end: see the note on panic
// locations).
pub mod theme;
