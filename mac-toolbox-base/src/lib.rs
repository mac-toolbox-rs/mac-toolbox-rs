//! The Toolbox base layer: safe wrappers for classic Mac OS that need nothing
//! but `core` and the raw bindings in `mac-toolbox-sys`.
//!
//! This crate holds the parts of mac-toolbox-rs that the standard library port
//! builds on: windows, QuickDraw, events, files, Pascal and MacRoman strings
//! (with the Mac OS Roman table), the handle-based collections, Open Transport
//! and MacTCP networking, and the small Toolbox services those need (start-up
//! and exit, low-level OS utilities, memory).
//!
//! It has no procedural-macro dependency, no panic handler and no global
//! allocator, so it can be built as a dependency of `std` (feature
//! `rustc-dep-of-std`). Programs normally use it through `mac_toolbox_core`,
//! which re-exports every module here under the same path
//! (`mac_toolbox_core::windows::Window` is `mac_toolbox_base::windows::Window`)
//! and adds the rest: menus, dialogs, controls, TextEdit, resources, sound,
//! the `p!` and `m!` literals and the prelude.
//!
//! # Features
//!
//! - `utf8`: MacRoman <-> UTF-8 conversion (the `encoding` module, `Display`
//!   and `chars()` on the string types).
//! - `alloc`: reserved, and does nothing yet, as in `mac_toolbox_core`. Nothing
//!   here uses the `alloc` crate: the collections are built on Memory Manager
//!   handles. (Linking `alloc` would make every program supply a global
//!   allocator.)

#![no_std]
// `main_thread::MainThreadOnly`: neither `Send` nor `Sync`, said in so many words.
#![feature(negative_impls)]
// With std: the weak fallback of `main_thread::threads_running` (the C
// library's count of threads, when it has one).
#![cfg_attr(all(feature = "std", not(target_os = "aux")), feature(linkage))]
// With std: the modal dialogs' filter while threads run (`main_thread`).
#![cfg_attr(all(feature = "std", not(target_os = "aux")), feature(abi_pascal))]

// With the feature `std` the program also uses Rust's standard library (see
// `console` and `processes::exit_to_shell`).
#[cfg(feature = "std")]
extern crate std;

pub extern crate mac_toolbox_sys;

// Raw FFI bindings, as `crate::sys` (and `mac_toolbox_base::sys`).
pub use mac_toolbox_sys as sys;

// Error types
pub mod error;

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

// OSUtils toolbox functions
pub mod os;

// Process management functions
pub mod compat;
pub mod processes;

// MacMemory memory management
pub mod mem;

// Volumes
pub mod files;

// QuickDraw graphics
pub mod quickdraw;

// Window Manager
pub mod windows;

// Standalone Toolbox initialization
pub mod init;

// Which thread may call the Toolbox, and how other threads reach it
pub mod main_thread;

pub use quickdraw::QuickDraw;

// Event Manager
pub mod events;

// Open Transport and MacTCP networking
pub mod net;

// Where `println!` goes (std only)
#[cfg(all(feature = "std", not(target_os = "aux")))]
pub mod console;

// The panic hook of a program that uses std: the panic alert, when the
// program has its resources (mac-toolbox-core's feature `panic_alert`)
#[cfg(feature = "std")]
pub mod panic_alert;
