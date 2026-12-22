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
//! - **Lend** (scoped): `lock_high()` / `lock_high_mut()` on [`RawHandle`],
//!   [`Handle<T>`] and `HVec<T>` give a guard ([`Locked`] / [`LockedMut`],
//!   or the vector's own). It stays on the main thread and holds `&mut` of
//!   the handle, and it derefs to a slice that `std::thread::scope` workers
//!   may borrow. A resource's data is lent through a copy of its own
//!   (`Resource::to_handle`).
//! - **Pin** (hand over, `std`): `pin()` consumes the handle and gives a
//!   `Send` `Pinned`, which a long-running worker owns; `unpin()` on the
//!   main thread gives the handle back.
//!
//! Either way the block is moved high (`MoveHHi`) before it is locked: the
//! main thread goes on allocating while the workers hold it. **Lock high,
//! briefly**: a locked block splits the heap's free space, so keep a lend to
//! one job and a pin to the time a worker really holds the data.
//!
//! # Locking
//!
//! A handle's contents are reached through a guard that locks the block
//! and, when dropped, puts back the state it found (`HGetState` and
//! `HSetState`): `lock()` / `lock_mut()` lock the block where it is, for a
//! short access; `lock_high()` / `lock_high_mut()` move it high first, for a
//! long lock or one held while memory is allocated (see [`Locked`]'s
//! module, `handle::lock`, for which to use when). Every one takes the
//! handle by `&mut`, as does every method that changes its state
//! (`make_purgeable`, `set_flags`, `move_high`, `resize`, ...), so nothing
//! can unlock, move or dispose of the block under a guard. `with` (and
//! `RawHandle::with_bytes`) take `&self` and lend the contents to a closure.
//! [`Hrc`] is shared, so its guards count: the first one locks the block and
//! the last one puts its state back, with `RefCell`'s rules for the mutable
//! one.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::handle::Handle;
//!
//! // Allocate a handle
//! let mut h = Handle::new(42u32);
//!
//! // Lock and access the data
//! {
//!     let guard = h.lock();
//!     assert_eq!(*guard, 42);
//! } // its state is put back here
//!
//! // Convenience methods
//! let doubled = h.with(|val| *val * 2);
//! h.with_mut(|val| *val = 100);
//!
//! // A long lock: moved high first (reduces fragmentation)
//! {
//!     let guard = h.lock_high();
//!     // ... allocate, wait for events, use the data ...
//! }
//! ```

mod raw;
mod rc;
mod typed;

pub use self::raw::{AllocStrategy, HandleError, HandleFlags, HandleState, RawHandle};
pub use self::rc::{Hrc, HrcRef, HrcRefMut};
pub use self::typed::Handle;

// Locking (the module docs say when to lock in place and when high), and handing over.
pub mod lock;
#[cfg(feature = "std")]
mod pinned;

pub(crate) use self::lock::{with_slice, Hold};
pub use self::lock::{Locked, LockedMut};
#[cfg(feature = "std")]
pub(crate) use self::pinned::pin_elements;
#[cfg(feature = "std")]
pub use self::pinned::{reclaim_returned, Pinned};

/// The alignment that the start of every Memory Manager block has, so the
/// most a value kept in a handle ([`Handle`], [`Hrc`], `HVec`, `Pinned`) may
/// need: 2 on the 68k (the 64K ROM's Memory Manager aligns blocks to words;
/// every primitive type of the 68k targets needs at most 2), 8 on PowerPC
/// (a `u64`'s alignment; Mac OS 9's Memory Manager was seen giving 16).
/// A type that needs more, such as one with `#[repr(align(16))]`, is
/// refused at compile time ("evaluation of constant value failed"): its
/// values could be misaligned in a block, which Rust does not allow.
pub const BLOCK_ALIGN: usize = if cfg!(target_arch = "m68k") { 2 } else { 8 };

/// `CHECK` fails to compile for a `T` that needs more than [`BLOCK_ALIGN`].
pub(crate) struct FitsBlock<T>(core::marker::PhantomData<T>);

impl<T> FitsBlock<T> {
    pub(crate) const CHECK: () = assert!(
        core::mem::align_of::<T>() <= BLOCK_ALIGN,
        "this type needs more alignment than a Memory Manager block has (handle::BLOCK_ALIGN)"
    );
}

/// `CHECK` fails to compile for a `T` that needs drop, which
/// [`Handle::make_purgeable`] refuses: the Memory Manager purges a block
/// without asking, so the value's destructor would never run and whatever it
/// owns (a `Vec`'s buffer, another handle) would leak.
pub(crate) struct NoDrop<T>(core::marker::PhantomData<T>);

impl<T> NoDrop<T> {
    pub(crate) const CHECK: () = assert!(
        !core::mem::needs_drop::<T>(),
        "a value that needs drop cannot be kept in a purgeable handle: a purge would skip its destructor"
    );
}
