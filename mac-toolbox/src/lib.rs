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
//! - [`collections::HString`]: MacRoman-encoded string with Pascal string support
//! - [`MacAllocator`]: A global allocator using `NewPtr` (requires `alloc` feature)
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

// MacRoman encoding support
pub mod encoding;

// Sound toolbox functions
pub mod sound;

// OSUtils toolbox functions
pub mod os;

// Process management functions
pub mod processes;

// MacMemory memory management
pub mod mem;
