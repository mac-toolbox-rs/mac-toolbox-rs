//! Wakers. A waker of this crate points at a *slot*, a static, never-freed
//! record with a "ready" flag. Waking sets the flag and `PENDING` (plain
//! stores, so it is safe from any thread), and from another thread also
//! marks the main thread awake. Clone and drop do nothing, so wakers never
//! allocate and are `Send + Sync` as `Waker` requires.
//!
//! On the main thread a wake also puts the slot on the *ready list* (a list
//! linked through the slots themselves, so it needs no allocation), which
//! the executor of `spawn_local` takes its work from: a pass costs what was
//! woken, not how many tasks there are. A wake from another thread only sets
//! the flag and marks the list stale ([`take_foreign`]); the executor then
//! looks at every task's flag once.
//!
//! Slots come 32 to a chunk: one static chunk (enough for the executor
//! without an allocator), and with `alloc` more chunks, allocated on the
//! main thread and never freed. A task takes a slot for its life and gives
//! it back when it ends; a waker kept past that wakes whatever task has the
//! slot next, which only costs that task a spurious poll (the `Future`
//! contract allows it). So a waker never points at freed memory.

use core::cell::Cell;
use core::ptr::null;
use core::task::{RawWaker, RawWakerVTable, Waker};

use crate::platform::{self, Flag, MainCell};

pub(crate) struct Slot {
    pub(crate) ready: Flag,
    /// main: the free list.
    next_free: Cell<*const Slot>,
    /// main: the slot's number (its place in the executor's table).
    id: Cell<u16>,
    /// main: on the ready list (or in a pass's batch taken from it).
    queued: Cell<bool>,
    /// main: the ready list.
    next_ready: Cell<*const Slot>,
}

// SAFETY: `ready` is a flag for any thread; the `Cell`s are touched only on
// the main thread, inside `FREE.with` or `READY.with` or by the executor on
// the main thread (a wake from another thread touches only `ready`).
unsafe impl Sync for Slot {}

impl Slot {
    const fn new() -> Self {
        Slot {
            ready: Flag::new(),
            next_free: Cell::new(null()),
            id: Cell::new(0),
            queued: Cell::new(false),
            next_ready: Cell::new(null()),
        }
    }

    pub(crate) fn waker(&'static self) -> Waker {
        // SAFETY: the data is a `&'static Slot`; the vtable's functions only
        // set its flag and `PENDING` (any thread), and on the main thread put
        // it on the ready list; clone returns the same vtable: the RawWaker
        // contract holds.
        unsafe { Waker::from_raw(RawWaker::new(self as *const Slot as *const (), &VTABLE)) }
    }

    /// The slot's number, for the executor's table. Main thread.
    #[allow(dead_code)]
    pub(crate) fn id(&self) -> usize {
        self.id.get() as usize
    }
}

const CHUNK: usize = 32;

static STATIC_CHUNK: [Slot; CHUNK] = [const { Slot::new() }; CHUNK];

struct Free {
    head: *const Slot,
    started: bool,
    /// Slots in use (statistics).
    used: u32,
    /// Slots made (the next slot's number).
    made: u32,
}

static FREE: MainCell<Free> = MainCell::new(Free { head: null(), started: false, used: 0, made: 0 });

static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake, drop);

unsafe fn clone(data: *const ()) -> RawWaker {
    RawWaker::new(data, &VTABLE)
}

unsafe fn wake(data: *const ()) {
    // SAFETY: (vtable) `data` is a `&'static Slot` (see `Slot::waker`).
    let slot: &'static Slot = unsafe { &*(data as *const Slot) };
    wake_slot(slot);
}

unsafe fn drop(_: *const ()) {}

/// What a wake does: the flag, `PENDING`, and on the main thread the ready
/// list (elsewhere a mark that the list is stale, and the main thread's
/// wake-up).
pub(crate) fn wake_slot(slot: &'static Slot) {
    slot.ready.set();
    platform::pending().set();
    if platform::is_main() {
        #[cfg(feature = "alloc")]
        enqueue(slot);
    } else {
        FOREIGN.set();
        platform::wake_main();
    }
}

fn push_chunk(f: &mut Free, chunk: &'static [Slot]) {
    for s in chunk.iter() {
        s.id.set(f.made as u16);
        f.made += 1;
    }
    for s in chunk.iter().rev() {
        s.next_free.set(f.head);
        f.head = s;
    }
}

/// A free slot, its flag cleared; `None` when every slot is taken (32
/// without `alloc`; with it, 65536).
pub(crate) fn take() -> Option<&'static Slot> {
    let got = FREE.with(|f| {
        if !f.started {
            f.started = true;
            push_chunk(f, &STATIC_CHUNK);
        }
        #[cfg(feature = "alloc")]
        if f.head.is_null() && f.made as usize + CHUNK <= u16::MAX as usize + 1 {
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

/// Slots made (the executor's table needs this many places at most).
#[allow(dead_code)]
pub(crate) fn made() -> usize {
    FREE.with(|f| f.made as usize)
}

/// Whether `w` is one of ours (a future polled by another executor would
/// not be woken through `PENDING`).
#[allow(dead_code)]
pub(crate) fn is_ours(w: &Waker) -> bool {
    core::ptr::eq(w.vtable(), &VTABLE)
}

// ---------------------------------------------------------------------------
// The ready list (main thread)
// ---------------------------------------------------------------------------

/// A wake came from another thread since the executor last looked: the
/// ready list may lack slots whose flag is set.
static FOREIGN: Flag = Flag::new();

/// A list of slots linked through `next_ready`, first in, first out.
#[derive(Clone, Copy)]
pub(crate) struct Batch {
    head: *const Slot,
    tail: *const Slot,
}

#[cfg_attr(not(feature = "alloc"), allow(dead_code))]
impl Batch {
    pub(crate) const fn new() -> Self {
        Batch { head: null(), tail: null() }
    }

    /// `s` followed by `rest`.
    pub(crate) fn with_front(s: &'static Slot, rest: Batch) -> Batch {
        s.next_ready.set(rest.head);
        Batch { head: s, tail: if rest.tail.is_null() { s } else { rest.tail } }
    }

    fn push(&mut self, s: &'static Slot) {
        s.next_ready.set(null());
        if self.tail.is_null() {
            self.head = s;
        } else {
            // SAFETY: the list holds `'static` slots.
            unsafe { (*self.tail).next_ready.set(s) };
        }
        self.tail = s;
    }

    /// The first slot, taken off the list (still marked queued: the caller
    /// unmarks it when it handles it).
    pub(crate) fn pop(&mut self) -> Option<&'static Slot> {
        if self.head.is_null() {
            return None;
        }
        // SAFETY: the list holds `'static` slots.
        let s: &'static Slot = unsafe { &*self.head };
        self.head = s.next_ready.get();
        if self.head.is_null() {
            self.tail = null();
        }
        Some(s)
    }

    fn is_empty(&self) -> bool {
        self.head.is_null()
    }
}

static READY: MainCell<Batch> = MainCell::new(Batch::new());

/// Puts a woken slot on the ready list (once). Main thread.
#[allow(dead_code)]
fn enqueue(s: &'static Slot) {
    if s.queued.replace(true) {
        return;
    }
    READY.with(|r| r.push(s));
}

/// Takes the whole ready list (a pass's batch); the slots stay marked
/// queued until handled ([`unqueue`]).
#[allow(dead_code)]
pub(crate) fn take_ready() -> Batch {
    READY.with(|r| core::mem::replace(r, Batch::new()))
}

/// Puts what is left of a batch back at the front of the ready list (a
/// pass that stopped at its time budget).
#[allow(dead_code)]
pub(crate) fn put_back(mut b: Batch) {
    if b.is_empty() {
        return;
    }
    READY.with(|r| {
        if !r.is_empty() {
            // SAFETY: `b.tail` is a live `'static` slot of a non-empty batch.
            unsafe { (*b.tail).next_ready.set(r.head) };
            b.tail = r.tail;
        }
        *r = b;
    });
}

/// A slot of a batch is being handled: a wake from now on puts it on the
/// ready list again.
#[allow(dead_code)]
pub(crate) fn unqueue(s: &'static Slot) {
    s.queued.set(false);
}

/// Puts a slot whose flag is set on the ready list (a task that could not be
/// polled now, or a slot found by [`take_foreign`]'s scan).
#[allow(dead_code)]
pub(crate) fn requeue(s: &'static Slot) {
    s.ready.set();
    platform::pending().set();
    enqueue(s);
}

/// Something is on the ready list.
#[allow(dead_code)]
pub(crate) fn any_ready() -> bool {
    READY.with(|r| !r.is_empty())
}

/// True (once) when a wake came from another thread since the last call:
/// the executor then looks at every task's flag.
#[allow(dead_code)]
pub(crate) fn take_foreign() -> bool {
    FOREIGN.take()
}
