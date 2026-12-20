//! Handing a handle's block to another thread: [`Pinned`] (feature `std`).
//!
//! `pin()` (on [`RawHandle`], [`Handle`] and `HVec`) runs on the main thread
//! and consumes the handle: it makes the block unpurgeable, moves it to the
//! top of the application heap (when it is there) and locks it. What comes
//! out, a `Pinned<[u8]>`, `Pinned<T>` or `Pinned<[T]>`, owns the block and
//! **is `Send`** (and `Sync` when `T` is): it dereferences to the contents,
//! whose length is fixed, and has no Memory Manager operation at all, so a
//! worker can keep it as long as it likes, even past the event loop's next
//! turns, while the main thread allocates and compacts around it. `unpin()`,
//! on the main thread, gives the handle back as it was (its lock and purge
//! state and its size).
//!
//! **Dropping one anywhere is safe.** Dropped on the main thread, a `Pinned`
//! disposes of its handle at once. Dropped on another thread (also while a
//! worker unwinds from a panic, with `panic=unwind`), it drops its contents
//! there (they are `Send`) and puts the handle on a list of returned
//! handles, which the main thread empties at its next wait: each of the
//! framework's event calls (`wait_next_event`, `get_next_event`,
//! `yield_to_threads`, the app's and the gui's loops) and
//! `console::mark_seen`, which a loop of the program's own calls too;
//! [`reclaim_returned`] does it directly; and the program's exit on the
//! main thread (the exit hooks' runner). The modal dialogs' filter calls
//! `mark_seen` too, but it is installed only when the C library counts
//! running threads (`main_thread::threads_running()` is `Some`); otherwise
//! what workers drop during a modal dialog or alert waits until the dialog
//! is dismissed (with the cooperative threads of the toolchain tested, the
//! workers do not run during one at all). Returning a handle calls no Toolbox
//! function and allocates nothing: the list's links are written into the
//! returned block itself (which is at least 8 bytes long: `pin` makes it so),
//! and the list is one atomic pointer.
//!
//! **At exit**, a block still held by a worker (or leaked) is not disposed of
//! by the program: the application heap goes with the program, and System 7's
//! Process Manager releases a program's temporary memory when it quits (the
//! framework takes temporary memory only where Gestalt says the system tracks
//! it; see [`RawHandle::try_new_large`]). `panic=abort` ends the program
//! through `abort` the same way. Likewise `mem::forget` of a `Pinned` leaks
//! its block, locked, until the program ends (safe, as for a `Box`).
//!
//! **Lend or pin?** Lend (`lock_high`, [`super::Locked`]) for work that ends before the
//! main thread goes on (a parallel pass in `std::thread::scope`): it needs
//! nothing back. Pin for a worker that keeps the block while the window
//! stays live: the result comes back over a channel, the `Pinned` with it.

use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};
use core::ptr::NonNull;
use core::sync::atomic::{AtomicPtr, Ordering};

use mac_toolbox_sys as sys;

use super::raw::{HandleError, RawHandle};
use super::typed::Handle;

/// A handle's block, locked high and handed over: it is `Send` (see the
/// [module](self)). Made by `pin()`; dereferences to `T`, or to `[T]` for a
/// `Pinned<[T]>`, whose length is fixed; `unpin()` (main thread only) gives
/// the handle back. Dropped on any thread it gives its block back to the main
/// thread, which disposes of it.
///
/// `T: Send` because the contents are moved to other threads and may be
/// dropped there; `'static` because a `Pinned` is meant to outlive any scope
/// (moved into `std::thread::spawn`). No `Copy` or plain-data bound is
/// needed: the contents are reached only through `&`/`&mut` and dropped like
/// a `Box<T>`'s.
pub struct Pinned<T: ?Sized + Send + 'static> {
    /// The handle, consumed by `pin` (its master pointer stays put while the
    /// block is locked).
    handle: NonNull<*mut u8>,
    /// The contents: at the start of the block, or dangling when the
    /// contents have no bytes.
    data: NonNull<T>,
    /// The handle's state and size before `pin`, which `unpin` puts back.
    state: i8,
    size: usize,
    /// Owns a `T` (for the drop check and the auto traits, which the two
    /// impls below set).
    _owns: PhantomData<T>,
}

// Safety (thread): a `Pinned` owns its block exclusively (`pin` consumed the
// only handle to it) and the block can neither move nor be purged while it is
// locked and unpurgeable, which it is until `unpin` or the main thread's
// disposal. No method calls the Toolbox except `unpin`, which checks that it
// runs on the main thread, and the drop off the main thread calls none (it
// queues the handle, see `give_back`). So moving one to another thread is
// moving a `Box<T>`: sound when `T: Send`.
unsafe impl<T: ?Sized + Send + 'static> Send for Pinned<T> {}
// Safety: `&Pinned<T>` gives only `&T` (no interior mutability of its own),
// so sharing it is sharing `&T`: sound when `T: Sync`.
unsafe impl<T: ?Sized + Send + Sync + 'static> Sync for Pinned<T> {}

impl<T: ?Sized + Send + 'static> Deref for Pinned<T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        // Safety: the block is locked, unpurgeable and owned by `self`; its
        // contents are initialized (`pin` took them from an initialized
        // handle or zeroed them); `&self` allows only reads.
        unsafe { self.data.as_ref() }
    }
}

impl<T: ?Sized + Send + 'static> DerefMut for Pinned<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        // Safety: as `deref`; `&mut self` is the only access to the block.
        unsafe { self.data.as_mut() }
    }
}

impl<T: ?Sized + Send + 'static> Pinned<T> {
    /// The address of the contents, which stays the same until `unpin`.
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self.data.as_ptr()
    }

    /// Takes the handle back on the main thread: its state and size as they
    /// were before `pin`. Panics on another thread (where `self` is then
    /// dropped, which is safe: see `give_back`).
    #[track_caller]
    #[inline]
    fn take_back(self, what: &'static str) -> RawHandle {
        crate::main_thread::assert_main(what);
        let this = core::mem::ManuallyDrop::new(self);
        let h = this.handle.as_ptr() as sys::Handle;
        // Safety: on the main thread; the handle is valid and ours. Unlocked
        // and made purgeable again only as it was before `pin`; the size
        // shrinks back if `pin` grew it (shrinking never fails).
        unsafe {
            crate::compat::h_set_state(h, this.state);
            if sys::GetHandleSize(h).max(0) as usize != this.size {
                sys::SetHandleSize(h, this.size as sys::Size);
            }
            RawHandle::from_raw(h).expect("a pinned handle is never null")
        }
    }
}

impl<T: ?Sized + Send + 'static> Drop for Pinned<T> {
    fn drop(&mut self) {
        /// Gives the block back even if the contents' drop panics.
        struct GiveBack(NonNull<*mut u8>);
        impl Drop for GiveBack {
            #[inline]
            fn drop(&mut self) {
                give_back(self.0)
            }
        }
        let _give_back = GiveBack(self.handle);
        // Safety: the contents are initialized and owned by `self`, and are
        // dropped once, here, on the thread that drops the `Pinned` (allowed:
        // `T: Send`). Nothing reads them afterwards: `give_back` reuses the
        // block's first bytes as a list link, after this.
        unsafe { core::ptr::drop_in_place(self.data.as_ptr()) }
    }
}

impl<T: Send + 'static> Pinned<T> {
    /// The value's handle back, as it was before `pin` (main thread only;
    /// panics on another).
    #[track_caller]
    #[inline]
    pub fn unpin(self) -> Handle<T> {
        let raw = self.take_back("handle::Pinned::unpin");
        // Safety: the block holds the initialized `T` that `Handle::pin` took.
        unsafe { Handle::from_raw(raw) }
    }
}

impl<T: Send + 'static> Pinned<[T]> {
    /// The vector back (main thread only; panics on another): its elements,
    /// and its handle as it was before `pin` (state and capacity).
    #[track_caller]
    #[inline]
    pub fn unpin(self) -> crate::collections::HVec<T> {
        let len = self.len();
        let raw = self.take_back("handle::Pinned::unpin");
        // Safety: the block holds `len` initialized elements of `T` (from
        // `HVec::pin`, or `RawHandle::pin`'s bytes when `T` is `u8`).
        unsafe { crate::collections::HVec::__from_raw_len(raw, len) }
    }
}

impl Pinned<[u8]> {
    /// The bytes' handle back as a [`RawHandle`] (main thread only; panics
    /// on another), its size and state as before `pin`.
    #[track_caller]
    #[inline]
    pub fn unpin_raw(self) -> RawHandle {
        self.take_back("handle::Pinned::unpin_raw")
    }

    /// A pinned buffer of `len` zero bytes, for a large work buffer: from
    /// temporary memory where the system has it (outside the application's
    /// partition), otherwise from the application heap; see
    /// [`RawHandle::try_new_large`]. Main thread only.
    #[inline]
    pub fn try_new_buffer(len: usize) -> Result<Pinned<[u8]>, HandleError> {
        RawHandle::try_new_large(len)?.try_pin().map_err(|(_, e)| e)
    }
}

/// Fewest bytes a pinned block has: room for the link of the returned list.
const LINK: usize = core::mem::size_of::<Link>();

/// What a returned block holds at its start, written there after its
/// contents were dropped.
#[repr(C)]
struct Link {
    next: *mut u8,
    handle: sys::Handle,
}

/// The returned blocks: each block's start holds a `Link` to the next. Pushed
/// on any thread, emptied by the main thread only, all at once (a swap), so
/// there is no ABA problem. On 68k (a single-threaded target to LLVM: std's
/// threads there are the Thread Manager's cooperative threads, never
/// interrupted inside this code) the atomics are plain loads and stores.
static RETURNED: AtomicPtr<u8> = AtomicPtr::new(core::ptr::null_mut());

/// The end of a `Pinned`: its block back to the main thread.
fn give_back(handle: NonNull<*mut u8>) {
    let h = handle.as_ptr() as sys::Handle;
    if crate::main_thread::is_current() {
        // Safety: the main thread; the handle is ours and valid.
        unsafe { sys::DisposeHandle(h) };
        return;
    }
    // Another thread: no Toolbox call, no allocation. The block is locked, so
    // its master pointer stays put and may be read here; its contents were
    // dropped, so its first bytes are free for the link (`pin` made it at
    // least `LINK` bytes long).
    // Safety: reading the master pointer of a locked handle we own; writing
    // our own block, which nothing else reaches.
    let block = unsafe { *handle.as_ptr() };
    let mut head = RETURNED.load(Ordering::Relaxed);
    loop {
        unsafe { core::ptr::write_unaligned(block as *mut Link, Link { next: head, handle: h }) };
        match RETURNED.compare_exchange_weak(head, block, Ordering::Release, Ordering::Relaxed) {
            Ok(_) => return,
            Err(now) => head = now,
        }
    }
}

/// Disposes of the handles that other threads gave back (dropped `Pinned`
/// values); gives how many. The framework calls it at each of its waits (see
/// the [module](self)), so a program needs it only for a wait of its own
/// that calls none of them. Does nothing off the main thread.
#[inline]
pub fn reclaim_returned() -> usize {
    if RETURNED.load(Ordering::Relaxed).is_null() || !crate::main_thread::is_current() {
        return 0;
    }
    reclaim_all()
}

#[inline(never)]
fn reclaim_all() -> usize {
    let mut block = RETURNED.swap(core::ptr::null_mut(), Ordering::Acquire);
    let mut n = 0;
    while !block.is_null() {
        // Safety: each block on the list was written with a `Link` by
        // `give_back` before it was published (Release/Acquire), and is owned
        // by the list now; the next link is read before the block is freed.
        unsafe {
            let link = core::ptr::read_unaligned(block as *const Link);
            sys::DisposeHandle(link.handle);
            block = link.next;
        }
        n += 1;
    }
    n
}

/// `pin` for every kind: makes the handle unpurgeable, at least `LINK`
/// bytes long, high (when in the application heap) and locked, and gives
/// its state and size before, and the block's start. Gives the handle back
/// with the error if it is purged or cannot be made long enough.
#[track_caller]
#[inline]
fn pin_block(raw: RawHandle) -> Result<(NonNull<*mut u8>, i8, usize, *mut u8), (RawHandle, HandleError)> {
    crate::main_thread::assert_main("handle::pin");
    if raw.is_purged() {
        return Err((raw, HandleError::NilHandle));
    }
    // Safety: the main thread; `raw` is a valid, loaded handle that we own.
    unsafe {
        let h = raw.as_raw();
        let state = crate::compat::h_get_state(h);
        let size = sys::GetHandleSize(h).max(0) as usize;
        if size < LINK {
            sys::SetHandleSize(h, LINK as sys::Size);
            if sys::MemError() != 0 {
                return Err((raw, HandleError::OutOfMemory));
            }
        }
        sys::HNoPurge(h);
        if state as u8 & 0x80 == 0 && sys::HandleZone(h) == sys::ApplicationZone() {
            crate::compat::move_hhi(h);
        }
        sys::HLock(h);
        // The exit hooks' runner reclaims what came back before the program
        // ends (A/UX has no other thread: nothing comes back there).
        #[cfg(not(target_os = "aux"))]
        crate::processes::keep_exit_destructor();
        let start = *h as *mut u8;
        Ok((NonNull::new_unchecked(raw.into_raw() as *mut *mut u8), state, size, start))
    }
}

impl RawHandle {
    /// Hands the bytes over (see the [module](self)): consumes the handle,
    /// makes it unpurgeable, moves it high when it is in the application heap
    /// and locks it. Main thread only. On failure (a purged handle, or one of
    /// under 8 bytes that cannot grow) the handle comes back with the error.
    #[track_caller]
    #[inline]
    pub fn try_pin(self) -> Result<Pinned<[u8]>, (RawHandle, HandleError)> {
        let (handle, state, size, start) = pin_block(self)?;
        let data = slice_at::<u8>(start, size);
        Ok(Pinned { handle, data, state, size, _owns: PhantomData })
    }

    /// [`try_pin`](Self::try_pin); panics on failure.
    #[track_caller]
    #[inline]
    pub fn pin(self) -> Pinned<[u8]> {
        match self.try_pin() {
            Ok(p) => p,
            Err((_, e)) => panic!("RawHandle::pin: {e}"),
        }
    }
}

impl<T: Send + 'static> Handle<T> {
    /// Hands the value over (see the [module](self)). Main thread only. On
    /// failure (a purged handle, or one of under 8 bytes that cannot grow)
    /// the handle comes back with the error.
    #[track_caller]
    #[inline]
    pub fn try_pin(self) -> Result<Pinned<T>, (Handle<T>, HandleError)> {
        let raw = self.into_raw();
        match pin_block(raw) {
            Ok((handle, state, size, start)) => {
                let data = if core::mem::size_of::<T>() == 0 {
                    NonNull::dangling()
                } else {
                    // Safety: a locked block's start is not null.
                    unsafe { NonNull::new_unchecked(start as *mut T) }
                };
                Ok(Pinned { handle, data, state, size, _owns: PhantomData })
            }
            // Safety: the handle that `into_raw` gave, still holding its `T`.
            Err((raw, e)) => Err((unsafe { Handle::from_raw(raw) }, e)),
        }
    }

    /// [`try_pin`](Self::try_pin); panics on failure.
    #[track_caller]
    #[inline]
    pub fn pin(self) -> Pinned<T> {
        match self.try_pin() {
            Ok(p) => p,
            Err((_, e)) => panic!("Handle::pin: {e}"),
        }
    }
}

/// For `HVec::try_pin` (in `collections`): pins `raw`, which holds `len`
/// elements, as a `Pinned<[T]>`.
///
/// # Safety
///
/// `raw` holds `len` initialized elements of `T` from its start.
#[track_caller]
#[inline]
pub(crate) unsafe fn pin_elements<T: Send + 'static>(
    raw: RawHandle,
    len: usize,
) -> Result<Pinned<[T]>, (RawHandle, HandleError)> {
    let (handle, state, size, start) = pin_block(raw)?;
    let data = slice_at::<T>(start, len);
    Ok(Pinned { handle, data, state, size, _owns: PhantomData })
}

/// `len` elements at `start` (dangling when they have no bytes).
#[inline]
fn slice_at<T>(start: *mut u8, len: usize) -> NonNull<[T]> {
    let start = if len == 0 || core::mem::size_of::<T>() == 0 {
        NonNull::<T>::dangling().as_ptr()
    } else {
        start as *mut T
    };
    // Safety: not null (a locked block's start, or dangling).
    unsafe { NonNull::new_unchecked(core::ptr::slice_from_raw_parts_mut(start, len)) }
}
