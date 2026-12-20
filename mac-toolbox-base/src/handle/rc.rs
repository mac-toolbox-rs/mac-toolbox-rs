//! Reference-counted handle.
//!
//! `Hrc<T>` provides shared ownership of a value stored in a relocatable handle,
//! similar to `Rc<T>` but using Mac OS Memory Manager handles.

use core::cell::Cell;
use core::marker::PhantomData;
use core::mem;
use core::ops::{Deref, DerefMut};
use core::ptr;

use super::raw::{HandleError, RawHandle};
use mac_toolbox_sys as sys;

/// Internal structure stored in the handle.
///
/// The reference count and value are stored together in a single handle,
/// allowing multiple `Hrc` instances to share ownership by copying just
/// the raw handle pointer. The guards' count and the state the block had
/// before the first guard are kept there too.
#[repr(C)]
struct HrcInner<T> {
    /// Reference count.
    count: Cell<usize>,
    /// Live guards: 0 none, `n > 0` that many `HrcRef`, -1 one `HrcRefMut`.
    guards: Cell<isize>,
    /// The handle's state before the first guard locked it (`HGetState`).
    state: Cell<i8>,
    /// The actual value.
    value: T,
}

/// A reference-counted handle.
///
/// `Hrc<T>` provides shared ownership of a value stored in a relocatable
/// handle, like `Rc<T>`, with the borrowing rules of a `RefCell<T>`.
///
/// # Implementation
///
/// The reference count and value are stored together in a single handle.
/// Multiple `Hrc` instances share ownership by copying the raw handle pointer.
/// When cloned, the reference count is incremented. When dropped, the count
/// is decremented, and the handle is disposed when the count reaches zero.
///
/// # Locking
///
/// All clones share the block, so its guards are counted: the first guard
/// (of any clone) locks the block, after `HGetState`; the last one to be
/// dropped puts that state back (`HSetState`). As with `RefCell`, any number
/// of [`HrcRef`] (from [`lock`](Self::lock)) or one [`HrcRefMut`] (from
/// [`lock_mut`](Self::lock_mut)) may be alive at once: the `try_` forms give
/// `None` otherwise, and the plain forms panic. `lock_high` and
/// `lock_high_mut` move the block high first when they are the first guard
/// (for a long lock, or one held while memory is allocated).
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::handle::Hrc;
///
/// let rc = Hrc::new(42);
/// let rc2 = rc.clone();
///
/// // Access the value
/// assert_eq!(*rc.lock(), 42);
/// assert_eq!(rc.strong_count(), 2);
///
/// // Mutable access, RefCell's way
/// *rc.lock_mut() = 100;
/// assert_eq!(*rc2.lock(), 100);
/// {
///     let reading = rc.lock();
///     assert!(rc2.try_lock_mut().is_none()); // a reader is alive
/// }
/// ```
pub struct Hrc<T> {
    /// The raw handle storing `HrcInner<T>`.
    ///
    /// This is stored as a raw `sys::Handle` rather than `RawHandle` because
    /// `RawHandle` owns and disposes the handle on drop, but we need multiple
    /// `Hrc` instances to share the same handle. The handle is only disposed
    /// when the reference count reaches zero.
    handle: sys::Handle,
    /// Owns a `T`, and is invariant in it: `lock_mut(&self)` writes a `T`
    /// through a shared reference (as `RefCell`), so a covariant `Hrc` would
    /// let `&Hrc<&'static str>` store a shorter-lived `&str`.
    _marker: PhantomData<Cell<T>>,
}

impl<T> Hrc<T> {
    /// Create a new reference-counted handle containing the given value.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new`](Self::try_new) for a fallible version.
    pub fn new(value: T) -> Self {
        Self::try_new(value).expect("Hrc::new: allocation failed")
    }

    /// Try to create a new reference-counted handle containing the given value.
    ///
    /// Returns `Err` if memory allocation fails.
    pub fn try_new(value: T) -> Result<Self, HandleError> {
        let () = super::FitsBlock::<HrcInner<T>>::CHECK;
        let size = mem::size_of::<HrcInner<T>>();

        // Use RawHandle for allocation (proper error handling)
        let raw = RawHandle::try_new(size)?;

        // Nothing between reading the master pointer and the write can move
        // the block (only a Memory Manager call does): no lock is needed.
        unsafe {
            ptr::write(
                raw.master_ptr() as *mut HrcInner<T>,
                HrcInner {
                    count: Cell::new(1),
                    guards: Cell::new(0),
                    state: Cell::new(0),
                    value,
                },
            );
        }

        // Extract the raw handle - this prevents RawHandle from disposing it
        let handle = raw.into_raw();

        Ok(Hrc {
            handle,
            _marker: PhantomData,
        })
    }

    /// The inner data's address now. Valid only until the next call that can
    /// move memory, unless a guard is alive (the block is locked then).
    #[inline]
    fn inner(&self) -> *mut HrcInner<T> {
        unsafe { *self.handle as *mut HrcInner<T> }
    }

    /// Takes a guard's share of the lock: shared (`exclusive` false) or the
    /// only one, by `RefCell`'s rules; `None` when they refuse it. The first
    /// guard saves the state and locks the block (moving it high first when
    /// `high`). Gives the value's address, fixed while the guard lives.
    #[inline]
    fn acquire(&self, high: bool, exclusive: bool) -> Option<*mut T> {
        unsafe {
            let inner = self.inner();
            let guards = (*inner).guards.get();
            if (exclusive && guards != 0) || guards < 0 || guards == isize::MAX {
                return None;
            }
            let inner = if guards == 0 {
                let state = crate::compat::h_get_state(self.handle);
                // `MoveHHi` of a locked block does nothing (memLockedErr).
                if high && state as u8 & 0x80 == 0 && sys::HandleZone(self.handle) == sys::ApplicationZone() {
                    crate::compat::move_hhi(self.handle);
                }
                sys::HLock(self.handle);
                let inner = self.inner();
                (*inner).state.set(state);
                inner
            } else {
                inner
            };
            (*inner).guards.set(if exclusive { -1 } else { guards + 1 });
            Some(ptr::addr_of_mut!((*inner).value))
        }
    }

    /// Gives back a guard's share; the last one puts the state back.
    #[inline]
    fn release(&self) {
        unsafe {
            // Locked while any guard lives: the address is fixed.
            let inner = self.inner();
            let guards = (*inner).guards.get();
            let left = if guards < 0 { 0 } else { guards - 1 };
            (*inner).guards.set(left);
            if left == 0 {
                crate::compat::h_set_state(self.handle, (*inner).state.get());
            }
        }
    }

    /// Dispose the underlying handle.
    ///
    /// # Safety
    /// Must only be called when the reference count is zero and the value
    /// has already been dropped.
    #[inline]
    unsafe fn dispose_handle(&self) {
        // Reconstruct a RawHandle and let it drop to dispose properly
        if let Some(raw) = RawHandle::from_raw(self.handle) {
            drop(raw);
        }
    }

    /// Locks the block where it is (the first guard does) and gives a guard
    /// to read the value, or `None` while an [`HrcRefMut`] of any clone is
    /// alive.
    #[inline]
    pub fn try_lock(&self) -> Option<HrcRef<'_, T>> {
        Some(HrcRef { rc: self, ptr: self.acquire(false, false)? })
    }

    /// [`try_lock`](Self::try_lock); panics while the value is locked
    /// mutably (as `RefCell::borrow`).
    #[track_caller]
    #[inline]
    pub fn lock(&self) -> HrcRef<'_, T> {
        self.try_lock().expect("Hrc::lock: already locked mutably")
    }

    /// Locks the block where it is (the first guard does) and gives a guard
    /// to read and change the value, or `None` while any other guard of any
    /// clone is alive.
    #[inline]
    pub fn try_lock_mut(&self) -> Option<HrcRefMut<'_, T>> {
        Some(HrcRefMut { rc: self, ptr: self.acquire(false, true)? })
    }

    /// [`try_lock_mut`](Self::try_lock_mut); panics while another guard is
    /// alive (as `RefCell::borrow_mut`).
    #[track_caller]
    #[inline]
    pub fn lock_mut(&self) -> HrcRefMut<'_, T> {
        self.try_lock_mut().expect("Hrc::lock_mut: already locked")
    }

    /// [`try_lock`](Self::try_lock), moving the block high first when this
    /// is the first guard: for a long lock, or one held while memory is
    /// allocated.
    #[inline]
    pub fn try_lock_high(&self) -> Option<HrcRef<'_, T>> {
        Some(HrcRef { rc: self, ptr: self.acquire(true, false)? })
    }

    /// [`try_lock_high`](Self::try_lock_high); panics as [`lock`](Self::lock).
    #[track_caller]
    #[inline]
    pub fn lock_high(&self) -> HrcRef<'_, T> {
        self.try_lock_high().expect("Hrc::lock_high: already locked mutably")
    }

    /// [`try_lock_mut`](Self::try_lock_mut), moving the block high first.
    #[inline]
    pub fn try_lock_high_mut(&self) -> Option<HrcRefMut<'_, T>> {
        Some(HrcRefMut { rc: self, ptr: self.acquire(true, true)? })
    }

    /// [`try_lock_high_mut`](Self::try_lock_high_mut); panics as
    /// [`lock_mut`](Self::lock_mut).
    #[track_caller]
    #[inline]
    pub fn lock_high_mut(&self) -> HrcRefMut<'_, T> {
        self.try_lock_high_mut().expect("Hrc::lock_high_mut: already locked")
    }

    /// Apply a function to the value while locked; panics as
    /// [`lock`](Self::lock).
    #[track_caller]
    #[inline]
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&T) -> R,
    {
        let guard = self.lock();
        f(&*guard)
    }

    /// Apply a function to the value while locked mutably; panics as
    /// [`lock_mut`](Self::lock_mut).
    #[track_caller]
    #[inline]
    pub fn with_mut<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&mut T) -> R,
    {
        let mut guard = self.lock_mut();
        f(&mut *guard)
    }

    /// Get the current strong reference count.
    #[inline]
    pub fn strong_count(&self) -> usize {
        // A read through the master pointer: nothing moves the block meanwhile.
        unsafe { (*self.inner()).count.get() }
    }

    /// Try to unwrap the value if this is the only reference.
    ///
    /// Returns `Ok(value)` if the reference count is 1, otherwise returns
    /// `Err(self)` so you can continue using the `Hrc`.
    pub fn try_unwrap(self) -> Result<T, Self> {
        let inner = self.inner();
        let count = unsafe { (*inner).count.get() };

        if count == 1 {
            // We're the only reference (and own it: no guard borrows it), so
            // take the value; nothing moves the block before the read.
            let value = unsafe { ptr::read(ptr::addr_of!((*inner).value)) };

            // Dispose the handle
            unsafe {
                self.dispose_handle();
            }

            // Prevent our Drop from running
            mem::forget(self);

            Ok(value)
        } else {
            Err(self)
        }
    }

    /// Move the handle high in the heap without locking. While a guard is
    /// alive the block is locked, and this does nothing (`MoveHHi` of a
    /// locked block is refused), so it takes `&self`, as the clones share it.
    #[inline]
    pub fn move_high(&self) {
        unsafe {
            crate::compat::move_hhi(self.handle);
        }
    }
}

impl<T> Clone for Hrc<T> {
    /// Clone the `Hrc`, incrementing the reference count.
    fn clone(&self) -> Self {
        // Through the master pointer: nothing moves the block meanwhile.
        unsafe {
            let inner = self.inner();
            let count = (*inner).count.get();
            // As `Rc`: clones forgotten (`mem::forget`) could wrap the count
            // and dispose of the block under the live ones.
            // The count is left as it was: a panic here is sound.
            if count == usize::MAX {
                panic!("Hrc::clone: reference count overflow");
            }
            (*inner).count.set(count + 1);
        }

        Hrc {
            handle: self.handle,
            _marker: PhantomData,
        }
    }
}

impl<T> Drop for Hrc<T> {
    fn drop(&mut self) {
        let inner = self.inner();
        let count = unsafe { (*inner).count.get() };

        if count == 1 {
            // Last reference - drop the value (with the block locked: its
            // drop may allocate) and dispose the handle
            unsafe {
                sys::HLock(self.handle);
                ptr::drop_in_place(ptr::addr_of_mut!((*self.inner()).value));
                self.dispose_handle();
            }
        } else {
            // Decrement the count
            unsafe {
                (*inner).count.set(count - 1);
            }
        }
    }
}

// Not Send and not Sync: the Memory Manager is the main thread's
// (see crate::main_thread).
impl<T> !Send for Hrc<T> {}

// Note: Hrc is NOT Sync because the reference count uses Cell (not atomic)
// and the Memory Manager is not thread-safe anyway.

// ============================================================================
// HrcRef and HrcRefMut - locked access
// ============================================================================

/// A guard to read an [`Hrc`]'s value (see its locking rules). When the last
/// guard is dropped, the handle's state is put back.
pub struct HrcRef<'a, T> {
    rc: &'a Hrc<T>,
    ptr: *const T,
}

impl<T> Deref for HrcRef<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        // Safety: the block is locked while a guard lives, and no `HrcRefMut`
        // is alive beside this guard.
        unsafe { &*self.ptr }
    }
}

impl<T> Drop for HrcRef<'_, T> {
    #[inline]
    fn drop(&mut self) {
        self.rc.release();
    }
}

/// A guard to read and change an [`Hrc`]'s value: the only guard of the
/// block while it lives (see the locking rules).
pub struct HrcRefMut<'a, T> {
    rc: &'a Hrc<T>,
    ptr: *mut T,
}

impl<T> Deref for HrcRefMut<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        // Safety: the block is locked, and this is its only guard.
        unsafe { &*self.ptr }
    }
}

impl<T> DerefMut for HrcRefMut<'_, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        // Safety: as `deref`, and `&mut self` makes this access exclusive.
        unsafe { &mut *self.ptr }
    }
}

impl<T> Drop for HrcRefMut<'_, T> {
    #[inline]
    fn drop(&mut self) {
        self.rc.release();
    }
}
