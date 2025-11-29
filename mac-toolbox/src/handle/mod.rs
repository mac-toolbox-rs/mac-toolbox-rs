//! Handle-based memory management for Classic Mac OS.
//!
//! This module provides safe Rust wrappers for the Mac OS Memory Manager's
//! relocatable memory blocks (Handles). Handles are pointers to master pointers
//! that point to the actual data. The Memory Manager can move the data to
//! reduce heap fragmentation, updating the master pointer automatically.
//!
//! # Handle vs Pointer
//!
//! Classic Mac OS provides two types of memory:
//!
//! - **Pointers (`NewPtr`)**: Fixed in memory, simpler to use, can cause fragmentation
//! - **Handles (`NewHandle`)**: Relocatable, requires locking before dereferencing,
//!   reduces fragmentation
//!
//! # Types
//!
//! - [`RawHandle`]: Low-level untyped handle wrapper for direct Toolbox interop
//! - [`Handle<T>`]: Type-safe handle for a single value
//! - [`HVec<T>`]: Growable array using handle-based storage
//! - [`hvec!`](crate::hvec): Macro for convenient `HVec` construction
//!
//! # Safety
//!
//! Handles must be locked before their contents can be accessed. The guard types
//! (`HandleRef`, `HVecRef`) lock the handle and unlock it when dropped,
//! similar to mutex guards.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::handle::Handle;
//!
//! // Allocate a handle
//! let h = Handle::new(42u32)?;
//!
//! // Lock and access the data
//! {
//!     let guard = h.lock();
//!     assert_eq!(*guard, 42);
//! } // Automatically unlocked here
//!
//! // Convenience methods
//! let doubled = h.with(|val| *val * 2);
//! h.with_mut(|val| *val = 100);
//!
//! // Move handle high in heap before locking (reduces fragmentation)
//! {
//!     let guard = h.lock_high();
//!     // ... use data ...
//! }
//! ```

mod raw;
mod typed;
mod vec;

pub use self::raw::{AllocStrategy, HandleError, HandleFlags, HandleState, RawHandle};
pub use self::typed::{Handle, HandleRef, HandleRefMut};
pub use self::vec::{HVec, HVecBuilder, HVecIntoIter, HVecIter, HVecIterMut, HVecRef, HVecRefMut};
