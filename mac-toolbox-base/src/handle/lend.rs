//! Lending a handle's contents for a while: [`Lent`] and [`LentMut`].
//!
//! `lend()` and `lend_mut()` (on [`RawHandle`], [`Handle`] and `HVec`) lock
//! the block and give a guard that
//! dereferences to its contents, a `T` or a slice. The guard puts the
//! handle's state back as it found it (`HGetState` before, `HSetState`
//! after), so a block that was already locked stays locked, and a
//! purgeable one becomes purgeable again.
//!
//! **For threads (feature `std`).** The guard itself stays on the main
//! thread (neither `Send` nor `Sync`), but what it dereferences to is an
//! ordinary `&[T]` or `&mut [T]`, which `std::thread::scope` threads may
//! borrow under std's usual rules: `&[T]` when `T: Sync`, `&mut [T]` (or its
//! `chunks_mut`) when `T: Send`. The borrow checker then makes every such
//! thread end before the guard is dropped and the block unlocked:
//!
//! ```rust,ignore
//! let mut buffer = RawHandle::try_new_large(256 * 1024)?;
//! let mut lent = buffer.lend_mut();              // locked (and moved high) here
//! std::thread::scope(|s| {
//!     for chunk in lent.chunks_mut(64 * 1024) {
//!         s.spawn(move || chunk.fill(0x55));    // a worker borrows a quarter
//!     }
//! });                                            // every worker has ended
//! drop(lent);                                    // unlocked here
//! ```
//!
//! **Why nothing can pull the block away meanwhile.** Every `lend` takes the
//! handle by `&mut` (the guard keeps that borrow), so while a guard lives no
//! other method of that handle can be called: not `resize`, `push`,
//! `unlock`, `make_purgeable`, `set_flags`, the older `lock` guards (whose
//! drop calls `HUnlock` whatever the state was before), nor its drop, which
//! disposes of it. A locked block is neither moved nor purged by the Memory
//! Manager, whatever else the main thread allocates or compacts. A
//! resource's own handle is not lent (the Resource Manager owns it, and
//! `Resource` is `Copy`, so nothing could hold such a borrow): lend or pin
//! the copy that `Resource::to_handle` (mac-toolbox-core) makes.
//!
//! **Forgetting a guard** (`mem::forget`) is safe but leaves the block
//! locked (and unpurgeable, and high) for the rest of the handle's life: the
//! state is put back only by the guard's drop.
//!
//! **Lock high, briefly.** A locked block in the middle of the application
//! heap is a wall that the heap cannot compact across, and the
//! nonrelocatable blocks allocated beside it meanwhile (std's `Vec`, `Box`
//! and `String` are `NewPtr` blocks there) keep the heap split after it is
//! unlocked. So `lend` and `lend_mut` first move a block that lives in the
//! application heap to its top (`MoveHHi`), as `HLockHi` does: that costs at
//! most one copy of the block, and nothing when it is already there or
//! already locked. A block in temporary memory or the system heap is locked
//! where it is. Keep the guard no longer than the work needs; for a block
//! that a thread keeps while the event loop goes on, hand it over with
//! `pin` instead (feature `std`, [`super::Pinned`]).

use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};
use core::ptr::NonNull;

use mac_toolbox_sys as sys;

use super::raw::{HandleError, RawHandle};
use super::typed::Handle;

/// A handle's contents, locked and lent for reading: dereferences to `T`
/// (or `[T]`). Made by `lend()`; see the [module](self). The handle's state
/// is put back when the guard is dropped.
///
/// Neither `Send` nor `Sync`: the guard stays on the main thread. What it
/// dereferences to may be borrowed by `std::thread::scope` threads as std's
/// rules allow (`&T` is `Send` when `T: Sync`).
pub struct Lent<'a, T: ?Sized> {
    _lock: Lock,
    data: NonNull<T>,
    _borrow: PhantomData<&'a T>,
}

/// A handle's contents, locked and lent for reading and writing:
/// dereferences to `T` (or `[T]`) mutably. Made by `lend_mut()`; see the
/// [module](self).
///
/// Neither `Send` nor `Sync`; `&mut T` (a slice's `chunks_mut`, say) may go
/// to `std::thread::scope` threads when `T: Send`.
pub struct LentMut<'a, T: ?Sized> {
    _lock: Lock,
    data: NonNull<T>,
    _borrow: PhantomData<&'a mut T>,
}

/// The lock a guard holds: the handle and its state before (nothing for
/// contents of no bytes, which need no lock).
struct Lock {
    handle: sys::Handle,
    state: i8,
}

impl Lock {
    const NONE: Lock = Lock { handle: core::ptr::null_mut(), state: 0 };

    /// Locks `h` (moving it high first when it is in the application heap)
    /// and gives the lock and the block's address.
    ///
    /// # Safety
    ///
    /// `h` is a valid handle whose block is not purged, and the caller keeps
    /// it from being disposed of, resized or unlocked by anything else while
    /// the lock lives.
    #[inline]
    unsafe fn lock_high(h: sys::Handle, no_purge: bool) -> (Lock, *mut u8) {
        let state = crate::compat::h_get_state(h);
        if no_purge {
            sys::HNoPurge(h);
        }
        // `MoveHHi` of a locked block does nothing (memLockedErr).
        if state as u8 & 0x80 == 0 && sys::HandleZone(h) == sys::ApplicationZone() {
            crate::compat::move_hhi(h);
        }
        sys::HLock(h);
        (Lock { handle: h, state }, *h as *mut u8)
    }
}

impl Drop for Lock {
    #[inline]
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // Safety: the handle is still valid (the guard's borrow kept it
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
/// As [`Lock::lock_high`], and the block holds at least `len` initialized
/// elements of `T`.
#[inline]
unsafe fn lock_slice<T>(h: sys::Handle, len: usize, no_purge: bool) -> (Lock, NonNull<[T]>) {
    if len == 0 || core::mem::size_of::<T>() == 0 {
        let dangling = NonNull::<T>::dangling().as_ptr();
        return (Lock::NONE, NonNull::new_unchecked(core::ptr::slice_from_raw_parts_mut(dangling, len)));
    }
    let (lock, start) = Lock::lock_high(h, no_purge);
    (lock, NonNull::new_unchecked(core::ptr::slice_from_raw_parts_mut(start as *mut T, len)))
}

impl<'a, T: ?Sized> Lent<'a, T> {
    /// The address of the contents (for a check that the block stayed put).
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self.data.as_ptr()
    }
}

impl<'a, T> Lent<'a, [T]> {
    /// The contents, as a slice that std's scoped threads may borrow.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        self
    }
}

impl<'a, T: ?Sized> LentMut<'a, T> {
    /// The address of the contents (for a check that the block stayed put).
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self.data.as_ptr()
    }
}

impl<'a, T> LentMut<'a, [T]> {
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

impl<T: ?Sized> Deref for Lent<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        // Safety: the block is locked and initialized for the guard's life,
        // and the guard's shared borrow of the handle allows only reads.
        unsafe { self.data.as_ref() }
    }
}

impl<T: ?Sized> Deref for LentMut<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        // Safety: as for `Lent`; `&self` gives shared access only.
        unsafe { self.data.as_ref() }
    }
}

impl<T: ?Sized> DerefMut for LentMut<'_, T> {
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
impl<T: ?Sized> !Send for Lent<'_, T> {}
impl<T: ?Sized> !Sync for Lent<'_, T> {}
impl<T: ?Sized> !Send for LentMut<'_, T> {}
impl<T: ?Sized> !Sync for LentMut<'_, T> {}

impl RawHandle {
    /// Lends the handle's bytes for reading (see the [module](self)): the
    /// block is moved high if it is in the application heap, locked, and put
    /// back in its state when the guard is dropped. A purged handle gives
    /// `HandleError::NilHandle`.
    #[inline]
    pub fn try_lend(&mut self) -> Result<Lent<'_, [u8]>, HandleError> {
        let (lock, data) = self.lock_for_lending()?;
        Ok(Lent { _lock: lock, data, _borrow: PhantomData })
    }

    /// [`try_lend`](Self::try_lend); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lend(&mut self) -> Lent<'_, [u8]> {
        self.try_lend().expect("RawHandle::lend: the handle is purged")
    }

    /// Lends the handle's bytes for reading and writing (see
    /// [`try_lend`](Self::try_lend)).
    #[inline]
    pub fn try_lend_mut(&mut self) -> Result<LentMut<'_, [u8]>, HandleError> {
        let (lock, data) = self.lock_for_lending()?;
        Ok(LentMut { _lock: lock, data, _borrow: PhantomData })
    }

    /// [`try_lend_mut`](Self::try_lend_mut); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lend_mut(&mut self) -> LentMut<'_, [u8]> {
        self.try_lend_mut().expect("RawHandle::lend_mut: the handle is purged")
    }

    #[inline]
    fn lock_for_lending(&mut self) -> Result<(Lock, NonNull<[u8]>), HandleError> {
        let size = self.size();
        if self.is_purged() {
            return Err(HandleError::NilHandle);
        }
        // Safety: the handle is ours and loaded, and `&mut self` (kept by the
        // guard) keeps every other use of it away while the lock lives.
        Ok(unsafe { lock_slice::<u8>(self.as_raw(), size, false) })
    }
}

impl<T> Handle<T> {
    /// Lends the value for reading (see the [module](self)): the block is
    /// moved high if it is in the application heap, locked, and put back in
    /// its state when the guard is dropped. A purged handle gives
    /// `HandleError::NilHandle`.
    #[inline]
    pub fn try_lend(&mut self) -> Result<Lent<'_, T>, HandleError> {
        let (lock, data) = self.lock_for_lending()?;
        Ok(Lent { _lock: lock, data, _borrow: PhantomData })
    }

    /// [`try_lend`](Self::try_lend); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lend(&mut self) -> Lent<'_, T> {
        self.try_lend().expect("Handle::lend: the handle is purged")
    }

    /// Lends the value for reading and writing (see
    /// [`try_lend`](Self::try_lend)).
    #[inline]
    pub fn try_lend_mut(&mut self) -> Result<LentMut<'_, T>, HandleError> {
        let (lock, data) = self.lock_for_lending()?;
        Ok(LentMut { _lock: lock, data, _borrow: PhantomData })
    }

    /// [`try_lend_mut`](Self::try_lend_mut); panics if the handle is purged.
    #[track_caller]
    #[inline]
    pub fn lend_mut(&mut self) -> LentMut<'_, T> {
        self.try_lend_mut().expect("Handle::lend_mut: the handle is purged")
    }

    #[inline]
    fn lock_for_lending(&mut self) -> Result<(Lock, NonNull<T>), HandleError> {
        if core::mem::size_of::<T>() == 0 {
            return Ok((Lock::NONE, NonNull::dangling()));
        }
        if self.is_purged() {
            return Err(HandleError::NilHandle);
        }
        // Safety: a `Handle<T>` holds an initialized `T` while it is not
        // purged, and `&mut self` keeps every other use away meanwhile.
        let (lock, start) = unsafe { Lock::lock_high(self.as_raw().as_raw(), false) };
        Ok((lock, unsafe { NonNull::new_unchecked(start as *mut T) }))
    }
}

/// For `HVec` (in `collections`): the guard over its `len` elements.
///
/// # Safety
///
/// As [`lock_slice`]: `h` is the vector's loaded handle, with `len`
/// initialized elements, and the vector is borrowed for `'a`.
#[inline]
pub(crate) unsafe fn lend_elements<'a, T>(h: sys::Handle, len: usize) -> Lent<'a, [T]> {
    let (lock, data) = lock_slice::<T>(h, len, false);
    Lent { _lock: lock, data, _borrow: PhantomData }
}

/// For `HVec`: the mutable guard over its `len` elements.
///
/// # Safety
///
/// As [`lend_elements`], with the vector borrowed mutably for `'a`.
#[inline]
pub(crate) unsafe fn lend_elements_mut<'a, T>(h: sys::Handle, len: usize) -> LentMut<'a, [T]> {
    let (lock, data) = lock_slice::<T>(h, len, false);
    LentMut { _lock: lock, data, _borrow: PhantomData }
}
