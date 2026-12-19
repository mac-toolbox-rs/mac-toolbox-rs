//! Wakers. A waker of this crate points at a *slot*, a static, never-freed
//! record with a "ready" flag. Waking sets the flag and `PENDING` (plain
//! stores, so it is safe from any thread), and from another thread also
//! marks the main thread awake. Clone and drop do nothing, so wakers never
//! allocate and are `Send + Sync` as `Waker` requires.
//!
//! Slots come 32 to a chunk: one static chunk (enough for the executor
//! without an allocator), and with `alloc` more chunks, allocated on the
//! main thread and never freed. A task takes a slot for its life and gives
//! it back when it ends; a waker kept past that wakes whatever task has the
//! slot next, which only costs that task a spurious poll (the `Future`
//! contract allows it). So a waker never points at freed memory.

use core::ptr::null;
use core::task::{RawWaker, RawWakerVTable, Waker};

use crate::platform::{self, Flag, MainCell};

pub(crate) struct Slot {
    pub(crate) ready: Flag,
    /// main: the free list.
    next_free: core::cell::Cell<*const Slot>,
}

// SAFETY: `ready` is a flag for any thread; `next_free` is touched only on
// the main thread, inside `FREE.with` (it is a link of the free list).
unsafe impl Sync for Slot {}

impl Slot {
    const fn new() -> Self {
        Slot { ready: Flag::new(), next_free: core::cell::Cell::new(null()) }
    }

    pub(crate) fn waker(&'static self) -> Waker {
        // SAFETY: the data is a `&'static Slot`; the vtable's functions only
        // set its flag and `PENDING` (any thread), and clone returns the same
        // vtable: the RawWaker contract holds.
        unsafe { Waker::from_raw(RawWaker::new(self as *const Slot as *const (), &VTABLE)) }
    }
}

const CHUNK: usize = 32;

static STATIC_CHUNK: [Slot; CHUNK] = [const { Slot::new() }; CHUNK];

struct Free {
    head: *const Slot,
    started: bool,
    /// Slots in use (statistics).
    used: u32,
}

static FREE: MainCell<Free> = MainCell::new(Free { head: null(), started: false, used: 0 });

static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake, drop);

unsafe fn clone(data: *const ()) -> RawWaker {
    RawWaker::new(data, &VTABLE)
}

unsafe fn wake(data: *const ()) {
    // SAFETY: (vtable) `data` is a `&'static Slot` (see `Slot::waker`).
    let slot = unsafe { &*(data as *const Slot) };
    slot.ready.set();
    platform::pending().set();
    if !platform::is_main() {
        platform::wake_main();
    }
}

unsafe fn drop(_: *const ()) {}

fn push_chunk(f: &mut Free, chunk: &'static [Slot]) {
    for s in chunk.iter().rev() {
        s.next_free.set(f.head);
        f.head = s;
    }
}

/// A free slot, its flag cleared; `None` when every slot is taken (32
/// without `alloc`).
pub(crate) fn take() -> Option<&'static Slot> {
    let got = FREE.with(|f| {
        if !f.started {
            f.started = true;
            push_chunk(f, &STATIC_CHUNK);
        }
        #[cfg(feature = "alloc")]
        if f.head.is_null() {
            let chunk: &'static [Slot] =
                alloc::boxed::Box::leak(alloc::boxed::Box::new([const { Slot::new() }; CHUNK]));
            push_chunk(f, chunk);
        }
        if f.head.is_null() {
            return None;
        }
        // SAFETY: the free list holds `'static` slots.
        let s: &'static Slot = unsafe { &*f.head };
        f.head = s.next_free.get();
        f.used += 1;
        Some(s)
    });
    if let Some(s) = got {
        s.ready.clear();
    }
    got
}

/// Gives a slot back.
pub(crate) fn give(slot: &'static Slot) {
    FREE.with(|f| {
        slot.next_free.set(f.head);
        f.head = slot;
        f.used -= 1;
    });
}

/// Slots in use.
pub(crate) fn used() -> u32 {
    FREE.with(|f| f.used)
}

/// Whether `w` is one of ours (a future polled by another executor would
/// not be woken through `PENDING`).
#[allow(dead_code)]
pub(crate) fn is_ours(w: &Waker) -> bool {
    core::ptr::eq(w.vtable(), &VTABLE)
}
