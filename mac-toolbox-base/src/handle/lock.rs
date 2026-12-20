//! Locking a handle's contents: [`Locked`] and [`LockedMut`].
//!
//! (Until 2026-12-19 this was `handle::lend`, and these guards `Lent` and
//! `LentMut`; the older `lock` API, whose guards called `HUnlock` whatever
//! the state was before, is gone.)
//!
//! `lock()` and `lock_mut()` (on [`RawHandle`], [`Handle`]; the collections
//! have their own guards, which work the same way) lock the block and give a
//! guard that dereferences to its contents, a `T` or a slice. The guard puts
//! the handle's state back as it found it (`HGetState` before, `HSetState`
//! after), so a block that was already locked stays locked, and a purgeable
//! one becomes purgeable again.
//!
//! **Why nothing can pull the block away meanwhile.** Every `lock` takes the
//! handle by `&mut` (the guard keeps that borrow), so while a guard lives no
//! other method of that handle can be called: not a second `lock_mut`,
//! `resize`, `push`, `make_purgeable`, `set_flags`, `move_high`, nor its
//! drop, which disposes of it. A locked block is neither moved nor purged by
//! the Memory Manager, whatever else the main thread allocates or compacts.
//! The closures of `with` and `with_bytes` take `&self`: they nest (each puts
//! back the state it found, innermost first), and nothing they can reach
//! changes the handle. A resource's own handle is not locked this way (the
//! Resource Manager owns it, and `Resource` is `Copy`, so nothing could hold
//! such a borrow): its `with_data` lends the bytes to a closure, and
//! `Resource::to_handle` (mac-toolbox-core) makes a copy of the program's
//! own.
//!
//! **Forgetting a guard** (`mem::forget`) is safe but leaves the block
//! locked (and unpurgeable) for the rest of the handle's life: the state is
//! put back only by the guard's drop.
//!
//! # `lock` or `lock_high`?
//!
//! As `HLock` and `HLockHi`:
//!
//! - **`lock`, `lock_mut`** (and the `try_` forms) lock the block where it
//!   is. For a short access that allocates nothing while the guard lives:
//!   reading or filling a block, a Toolbox call that takes its address.
//! - **`lock_high`, `lock_high_mut`** (and `try_lock_high`,
//!   `try_lock_high_mut`) first move a block that lives in the application
//!   heap to its top (`MoveHHi`, which the 64K ROM lacks: there the block is
//!   locked where it is), then lock it. For a lock that lives long: one held
//!   while memory is allocated, across the event loop, or while the contents
//!   are lent to scoped threads.
//!
//! Apple's guidance is the reason for the split. A locked block in the middle
//! of the application heap is a wall that the heap cannot compact across,
//! and the nonrelocatable blocks allocated beside it meanwhile (std's `Vec`,
//! `Box` and `String` are `NewPtr` blocks there) keep the heap split after it
//! is unlocked: so a lock that lasts while memory is allocated should be high.
//! But moving costs a copy of the block, and compaction slides unlocked
//! blocks back down, so a `lock_high` after every allocation would copy the
//! block every time: a short lock stays where it is. `MoveHHi` is skipped for
//! a block that is already locked, and a block in temporary memory or the
//! system heap is locked where it is.
//!
//! **For threads (feature `std`).** The guard itself stays on the main
//! thread (neither `Send` nor `Sync`), but what it dereferences to is an
//! ordinary `&[T]` or `&mut [T]`, which `std::thread::scope` threads may
//! borrow under std's usual rules: `&[T]` when `T: Sync`, `&mut [T]` (or its
//! `chunks_mut`) when `T: Send`. The borrow checker then makes every such
//! thread end before the guard is dropped and the block unlocked. The main
//! thread allocates while the workers run (it waits in the C library, and the
//! window may be redrawn), so lend with `lock_high`:
//!
//! ```rust,ignore
//! let mut buffer = RawHandle::try_new_large(256 * 1024)?;
//! let mut lent = buffer.lock_high_mut();         // moved high and locked here
//! std::thread::scope(|s| {
//!     for chunk in lent.chunks_mut(64 * 1024) {
//!         s.spawn(move || chunk.fill(0x55));    // a worker borrows a quarter
//!     }
//! });                                            // every worker has ended
//! drop(lent);                                    // its state is put back here
//! ```
//!
//! For a block that a thread keeps while the event loop goes on, hand it
//! over with `pin` instead (feature `std`, `Pinned`).

use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};
use core::ptr::NonNull;

use mac_toolbox_sys as sys;

use super::raw::{HandleError, RawHandle};
use super::typed::Handle;

/// A handle's contents, locked for reading: dereferences to `T` (or `[T]`).
/// Made by `lock()` and `lock_high()`; see the [module](self). The handle's
/// state is put back when the guard is dropped.
///
/// Neither `Send` nor `Sync`: the guard stays on the main thread. What it
/// dereferences to may be borrowed by `std::thread::scope` threads as std's
/// rules allow (`&T` is `Send` when `T: Sync`).
pub struct Locked<'a, T: ?Sized> {
    _hold: Hold,
    data: NonNull<T>,
    _borrow: PhantomData<&'a T>,
}

/// A handle's contents, locked for reading and writing: dereferences to `T`
/// (or `[T]`) mutably. Made by `lock_mut()` and `lock_high_mut()`; see the
/// [module](self).
///
/// Neither `Send` nor `Sync`; `&mut T` (a slice's `chunks_mut`, say) may go
/// to `std::thread::scope` threads when `T: Send`.
pub struct LockedMut<'a, T: ?Sized> {
    _hold: Hold,
    data: NonNull<T>,
    _borrow: PhantomData<&'a mut T>,
}

/// The lock a guard holds: the handle and its state before (nothing for
/// contents of no bytes, which need no lock). Dropping it puts the state
/// back. The collections' guards hold one too; one that resizes its block
/// drops it first (the state is put back), then takes a new one.
pub(crate) struct Hold {
    handle: sys::Handle,
    state: i8,
}

impl Hold {
    /// No lock.
    pub(crate) const NONE: Hold = Hold { handle: core::ptr::null_mut(), state: 0 };

    /// Locks `h`, moving it high first when `high` and it is unlocked and in
    /// the application heap, and gives the lock and the block's start.
    ///
    /// # Safety
    ///
    /// `h` is a valid handle whose block is not purged, and the caller keeps
    /// it from being disposed of, resized or unlocked by anything else while
    /// the lock lives (it holds the owner's `&mut`, or the lock lives inside
    /// a call that holds `&self` and gives out no other way to change it).
    #[inline]
    pub(crate) unsafe fn take(h: sys::Handle, high: bool) -> (Hold, *mut u8) {
        let state = crate::compat::h_get_state(h);
        // `MoveHHi` of a locked block does nothing (memLockedErr).
        if high && state as u8 & 0x80 == 0 && sys::HandleZone(h) == sys::ApplicationZone() {
            crate::compat::move_hhi(h);
        }
        sys::HLock(h);
        (Hold { handle: h, state }, *h as *mut u8)
    }
}

impl Drop for Hold {
    #[inline]
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // Safety: the handle is still valid (its owner's borrow kept it
            // from being disposed of), and this puts back the state it had.
            unsafe { crate::compat::h_set_state(self.handle, self.state) }
        }
    }
}

/// Locks `h` and gives guards' parts for `len` elements of `T` from the
/// block's start; a slice of no bytes needs no lock (and the pointer is
/// dangling, as an empty slice's may be).
///
/// # Safety
///
/// As [`Hold::take`], and the block holds at least `len` initialized
/// elements of `T`.
#[inline]
unsafe fn hold_slice<T>(h: sys::Handle, len: usize, high: bool) -> (Hold, NonNull<[T]>) {
    if len == 0 || core::mem::size_of::<T>() == 0 {
        let dangling = NonNull::<T>::dangling().as_ptr();
        return (Hold::NONE, NonNull::new_unchecked(core::ptr::slice_from_raw_parts_mut(dangling, len)));
    }
    let (hold, start) = Hold::take(h, high);
    (hold, NonNull::new_unchecked(core::ptr::slice_from_raw_parts_mut(start as *mut T, len)))
}

/// Calls `f` with `len` elements of `T` at the start of `h`'s block, locked
/// where it is for the call (its state is put back after, also if `f`
/// unwinds): the `with` of the handles and the collections, which take
/// `&self`. Calls nest, each putting back the state it found.
///
/// # Safety
///
/// As [`hold_slice`]; nothing that `f` can reach changes the handle (every
/// method that does takes `&mut self`).
#[inline]
pub(crate) unsafe fn with_slice<T, R>(h: sys::Handle, len: usize, f: impl FnOnce(&[T]) -> R) -> R {
    let (_hold, data) = hold_slice::<T>(h, len, false);
    f(data.as_ref())
}

impl<'a, T: ?Sized> Locked<'a, T> {
    /// The address of the contents (for a check that the block stayed put).
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self.data.as_ptr()
    }
}

impl<'a, T> Locked<'a, [T]> {
    /// The contents, as a slice that std's scoped threads may borrow.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        self
    }
}

impl<'a, T: ?Sized> LockedMut<'a, T> {
    /// The address of the contents (for a check that the block stayed put).
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self.data.as_ptr()
    }

    /// The address of the contents, for writing.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut T {
        self.data.as_ptr()
    }
}

impl<'a, T> LockedMut<'a, [T]> {
    /// The contents, as a slice that std's scoped threads may borrow.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        self
    }

    /// The contents, as a mutable slice (whose `chunks_mut` std's scoped
    /// threads may take, one each).
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self
    }
}

impl<T: ?Sized> Deref for Locked<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        // Safety: the block is locked and initialized for the guard's life,
        // and the guard's borrow of the handle allows only reads.
        unsafe { self.data.as_ref() }
    }
}

impl<T: ?Sized> Deref for LockedMut<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        // Safety: as for `Locked`; `&self` gives shared access only.
        unsafe { self.data.as_ref() }
    }
}

impl<T: ?Sized> DerefMut for LockedMut<'_, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        // Safety: the guard holds the handle's unique borrow, so this is the
        // only access, and `&mut self` makes it exclusive for its lifetime.
        unsafe { self.data.as_mut() }
    }
}

// The guards hold the main thread's lock: they stay there (their raw
// pointers already make them neither `Send` nor `Sync`; said again here so
// that no later field changes it).
impl<T: ?Sized> !Send for Locked<'_, T> {}
impl<T: ?Sized> !Sync for Locked<'_, T> {}
impl<T: ?Sized> !Send for LockedMut<'_, T> {}
impl<T: ?Sized> !Sync for LockedMut<'_, T> {}

impl RawHandle {
    /// Locks the bytes where they are, for reading (see the
    /// [module](self)): for a short access that allocates nothing while the
    /// guard lives. The handle's state is put back when the guard is
    /// dropped. A purged handle gives `HandleError::NilHandle`.
    #[inline]
    pub fn try_lock(&mut self) -> Result<Locked<'_, [u8]>, HandleError> {
        let (hold, data) = self.hold_bytes(false)?;
        Ok(Locked { _hold: hold, data, _borrow: PhantomData })
    }

    /// [`try_lock`](Self::try_lock); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lock(&mut self) -> Locked<'_, [u8]> {
        self.try_lock().expect("RawHandle::lock: the handle is purged")
    }

    /// Locks the bytes where they are, for reading and writing (see
    /// [`try_lock`](Self::try_lock)).
    #[inline]
    pub fn try_lock_mut(&mut self) -> Result<LockedMut<'_, [u8]>, HandleError> {
        let (hold, data) = self.hold_bytes(false)?;
        Ok(LockedMut { _hold: hold, data, _borrow: PhantomData })
    }

    /// [`try_lock_mut`](Self::try_lock_mut); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lock_mut(&mut self) -> LockedMut<'_, [u8]> {
        self.try_lock_mut().expect("RawHandle::lock_mut: the handle is purged")
    }

    /// Moves the block high (when it is in the application heap and
    /// unlocked), then locks it for reading (see the [module](self)): for a
    /// long lock, one held while memory is allocated, or one lent to scoped
    /// threads. A purged handle gives `HandleError::NilHandle`.
    #[inline]
    pub fn try_lock_high(&mut self) -> Result<Locked<'_, [u8]>, HandleError> {
        let (hold, data) = self.hold_bytes(true)?;
        Ok(Locked { _hold: hold, data, _borrow: PhantomData })
    }

    /// [`try_lock_high`](Self::try_lock_high); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lock_high(&mut self) -> Locked<'_, [u8]> {
        self.try_lock_high().expect("RawHandle::lock_high: the handle is purged")
    }

    /// [`try_lock_high`](Self::try_lock_high), for reading and writing.
    #[inline]
    pub fn try_lock_high_mut(&mut self) -> Result<LockedMut<'_, [u8]>, HandleError> {
        let (hold, data) = self.hold_bytes(true)?;
        Ok(LockedMut { _hold: hold, data, _borrow: PhantomData })
    }

    /// [`try_lock_high_mut`](Self::try_lock_high_mut); panics if the handle
    /// is purged.
    #[track_caller]
    #[inline]
    pub fn lock_high_mut(&mut self) -> LockedMut<'_, [u8]> {
        self.try_lock_high_mut().expect("RawHandle::lock_high_mut: the handle is purged")
    }

    #[inline]
    fn hold_bytes(&mut self, high: bool) -> Result<(Hold, NonNull<[u8]>), HandleError> {
        let size = self.size();
        if self.is_purged() {
            return Err(HandleError::NilHandle);
        }
        // Safety: the handle is ours and loaded, and `&mut self` (kept by the
        // guard) keeps every other use of it away while the lock lives.
        Ok(unsafe { hold_slice::<u8>(self.as_raw(), size, high) })
    }
}

impl<T> Handle<T> {
    /// Locks the value where it is, for reading (see the [module](self)):
    /// for a short access that allocates nothing while the guard lives. The
    /// handle's state is put back when the guard is dropped. A purged handle
    /// gives `HandleError::NilHandle`.
    #[inline]
    pub fn try_lock(&mut self) -> Result<Locked<'_, T>, HandleError> {
        let (hold, data) = self.hold_value(false)?;
        Ok(Locked { _hold: hold, data, _borrow: PhantomData })
    }

    /// [`try_lock`](Self::try_lock); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lock(&mut self) -> Locked<'_, T> {
        self.try_lock().expect("Handle::lock: the handle is purged")
    }

    /// Locks the value where it is, for reading and writing (see
    /// [`try_lock`](Self::try_lock)).
    #[inline]
    pub fn try_lock_mut(&mut self) -> Result<LockedMut<'_, T>, HandleError> {
        let (hold, data) = self.hold_value(false)?;
        Ok(LockedMut { _hold: hold, data, _borrow: PhantomData })
    }

    /// [`try_lock_mut`](Self::try_lock_mut); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lock_mut(&mut self) -> LockedMut<'_, T> {
        self.try_lock_mut().expect("Handle::lock_mut: the handle is purged")
    }

    /// Moves the block high (when it is in the application heap and
    /// unlocked), then locks the value for reading (see the
    /// [module](self)): for a long lock, or one held while memory is
    /// allocated. A purged handle gives `HandleError::NilHandle`.
    #[inline]
    pub fn try_lock_high(&mut self) -> Result<Locked<'_, T>, HandleError> {
        let (hold, data) = self.hold_value(true)?;
        Ok(Locked { _hold: hold, data, _borrow: PhantomData })
    }

    /// [`try_lock_high`](Self::try_lock_high); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lock_high(&mut self) -> Locked<'_, T> {
        self.try_lock_high().expect("Handle::lock_high: the handle is purged")
    }

    /// [`try_lock_high`](Self::try_lock_high), for reading and writing.
    #[inline]
    pub fn try_lock_high_mut(&mut self) -> Result<LockedMut<'_, T>, HandleError> {
        let (hold, data) = self.hold_value(true)?;
        Ok(LockedMut { _hold: hold, data, _borrow: PhantomData })
    }

    /// [`try_lock_high_mut`](Self::try_lock_high_mut); panics if the handle
    /// is purged.
    #[track_caller]
    #[inline]
    pub fn lock_high_mut(&mut self) -> LockedMut<'_, T> {
        self.try_lock_high_mut().expect("Handle::lock_high_mut: the handle is purged")
    }

    #[inline]
    fn hold_value(&mut self, high: bool) -> Result<(Hold, NonNull<T>), HandleError> {
        if core::mem::size_of::<T>() == 0 {
            return Ok((Hold::NONE, NonNull::dangling()));
        }
        if self.is_purged() {
            return Err(HandleError::NilHandle);
        }
        // Safety: a `Handle<T>` holds an initialized `T` while it is not
        // purged, and `&mut self` keeps every other use away meanwhile.
        let (hold, start) = unsafe { Hold::take(self.as_raw().as_raw(), high) };
        Ok((hold, unsafe { NonNull::new_unchecked(start as *mut T) }))
    }
}
