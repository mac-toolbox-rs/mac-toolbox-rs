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
//! - [`Hrc<T>`]: Reference-counted handle for shared ownership
//!
//! For collection types (`HVec`, `HHashMap`, `HString`), see [`crate::collections`].
//!
//! # Pool memory, handles and threads
//!
//! With the feature `std`, `Vec`, `Box` and `String` are pool memory (the C
//! library's `malloc`): fixed blocks that any thread may use. Handles are the
//! Memory Manager's relocatable blocks and belong to the main thread (none of
//! these types is `Send`). Threads reach a handle's bytes in two ways:
//!
//! - **Lend** (scoped): `lend()` / `lend_mut()` on [`RawHandle`],
//!   [`Handle<T>`] and `HVec<T>` give a
//!   [`Lent`] / [`LentMut`] guard. It stays on the main thread and holds
//!   `&mut` of the handle, and it derefs to a slice that
//!   `std::thread::scope` workers may borrow. A resource's data is lent
//!   through a copy of its own (`Resource::to_handle`).
//! - **Pin** (hand over, `std`): `pin()` consumes the handle and gives a
//!   `Send` `Pinned`, which a long-running worker owns; `unpin()` on the
//!   main thread gives the handle back.
//!
//! Either way the block is moved high (`MoveHHi`) before it is locked.
//! **Lock high, briefly**: a locked block splits the heap's free space, so
//! keep a lend to one job and a pin to the time a worker really holds the
//! data.
//!
//! # Safety
//!
//! Handles must be locked before their contents can be accessed. The guard types
//! (`HandleRef`) lock the handle and unlock it when dropped, similar to mutex guards.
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
mod rc;
mod typed;

pub use self::raw::{AllocStrategy, HandleError, HandleFlags, HandleState, RawHandle};
pub use self::rc::{Hrc, HrcRef};
pub use self::typed::{Handle, HandleRef, HandleRefMut};

// Lending and handing over (at the end: an item added before the others
// would change how the compiler numbers what comes after it, and with it the
// symbols of programs without std).
mod lend;
#[cfg(feature = "std")]
mod pinned;

pub(crate) use self::lend::{lend_elements, lend_elements_mut};
pub use self::lend::{Lent, LentMut};
#[cfg(feature = "std")]
pub(crate) use self::pinned::pin_elements;
#[cfg(feature = "std")]
pub use self::pinned::{reclaim_returned, Pinned};
