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
#[cfg(feature = "alloc")]
use core::sync::atomic::{AtomicPtr, Ordering::{Acquire, Release}};
use core::task::{RawWaker, RawWakerVTable, Waker};

use crate::platform::{self, Flag, MainCell};

pub(crate) struct Slot {
    pub(crate) ready: Flag,
    /// main: the free list (while free); a group's list of woken children
    /// (a group's slot, see [`Group`](crate::group)).
    next_free: Cell<*const Slot>,
    /// main: the slot's number (its place in the executor's table).
    id: Cell<u16>,
    /// main: on the ready list (or in a pass's batch taken from it), or on
    /// its group's list.
    queued: Cell<bool>,
    /// main: the ready list, or a group's list.
    next_ready: Cell<*const Slot>,
    /// Any thread (read): a child's group slot; a group's slot: the slot of
    /// the waker that last polled the group (null: none of ours). Null for
    /// a task's slot.
    #[cfg(feature = "alloc")]
    parent: AtomicPtr<Slot>,
    /// A group's slot: a child was woken from another thread (its children's
    /// flags are to be looked at).
    #[cfg(feature = "alloc")]
    foreign: Flag,
    /// main: a child's place in its group (groups have at most 65535).
    #[cfg(feature = "alloc")]
    tag: Cell<u16>,
    /// main: a child on its group's list of woken children (kept apart from
    /// `queued`/`next_ready`: a slot given back may still be on the ready
    /// list from a stale wake when it is taken again as a child).
    #[cfg(feature = "alloc")]
    listed: Cell<bool>,
    /// main: that list.
    #[cfg(feature = "alloc")]
    next_kid: Cell<*const Slot>,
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
            #[cfg(feature = "alloc")]
            parent: AtomicPtr::new(core::ptr::null_mut()),
            #[cfg(feature = "alloc")]
            foreign: Flag::new(),
            #[cfg(feature = "alloc")]
            tag: Cell::new(0),
            #[cfg(feature = "alloc")]
            listed: Cell::new(false),
            #[cfg(feature = "alloc")]
            next_kid: Cell::new(null()),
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
    #[allow(unused_mut)]
    let mut slot = slot;
    // A child of a group (`join_all`, `select_all`): marked woken on its
    // group's list, then the group's poller is woken (itself a task, or a
    // child of an outer group). Bounded, in case of a cycle a bug made.
    #[cfg(feature = "alloc")]
    for _ in 0..64 {
        let g = slot.parent.load(Acquire);
        if g.is_null() {
            break;
        }
        // SAFETY: slots are `'static` and never freed: any pointer stored in
        // `parent` stays valid.
        let g: &'static Slot = unsafe { &*g };
        slot.ready.set();
        if platform::is_main() {
            if !slot.listed.replace(true) {
                // At the end (the group's `next_kid` is its list's tail):
                // children are polled in the order they were woken.
                slot.next_kid.set(null());
                let tail = g.next_kid.get();
                if g.next_free.get().is_null() || tail.is_null() {
                    g.next_free.set(slot);
                } else {
                    // SAFETY: slots are `'static`.
                    unsafe { (*tail).next_kid.set(slot) };
                }
                g.next_kid.set(slot);
            }
        } else {
            g.foreign.set();
        }
        let p = g.parent.load(Acquire);
        if p.is_null() {
            // Not polled through one of our wakers yet: the first poll
            // looks at every child.
            platform::pending().set();
            if !platform::is_main() {
                platform::wake_main();
            }
            return;
        }
        // SAFETY: as above.
        slot = unsafe { &*p };
    }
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

// ---------------------------------------------------------------------------
// Groups (`join_all`, `select_all`): a waker per child
// ---------------------------------------------------------------------------

/// The slot behind one of our wakers.
#[cfg(feature = "alloc")]
pub(crate) fn slot_of(w: &Waker) -> Option<&'static Slot> {
    if is_ours(w) {
        // SAFETY: our wakers' data is a `&'static Slot` (see `Slot::waker`).
        Some(unsafe { &*(w.data() as *const Slot) })
    } else {
        None
    }
}

#[cfg(feature = "alloc")]
impl Slot {
    /// Makes this (taken) slot a group's: no poller yet, no woken children.
    pub(crate) fn make_group(&'static self) {
        self.parent.store(core::ptr::null_mut(), Release);
        self.next_free.set(null());
        self.next_kid.set(null());
        self.foreign.clear();
    }

    /// Makes this (taken) slot child `tag` of `group`.
    pub(crate) fn make_child(&'static self, group: &'static Slot, tag: u16) {
        self.tag.set(tag);
        self.listed.set(false);
        self.parent.store(group as *const Slot as *mut Slot, Release);
    }

    pub(crate) fn tag(&self) -> usize {
        self.tag.get() as usize
    }

    /// A group's slot: who polls it now (`None`: a waker not ours).
    pub(crate) fn set_poller(&'static self, poller: Option<&'static Slot>) {
        let p = poller.map_or(core::ptr::null_mut(), |s| s as *const Slot as *mut Slot);
        self.parent.store(p, Release);
    }

    /// A group's slot: takes its list of woken children (in wake order).
    pub(crate) fn take_children(&'static self) -> Kids {
        self.next_kid.set(null());
        Kids(self.next_free.replace(null()))
    }

    /// A group's slot: whether a child was woken from another thread since
    /// the last call.
    pub(crate) fn take_foreign(&self) -> bool {
        self.foreign.take()
    }

    /// A slot given back: no group.
    fn ungroup(&self) {
        self.parent.store(core::ptr::null_mut(), Release);
        self.listed.set(false);
    }
}

/// A group's list of woken children, taken ([`Slot::take_children`]).
#[cfg(feature = "alloc")]
pub(crate) struct Kids(*const Slot);

#[cfg(feature = "alloc")]
impl Kids {
    /// The next child, off the list (a wake from now on lists it again).
    pub(crate) fn pop(&mut self) -> Option<&'static Slot> {
        if self.0.is_null() {
            return None;
        }
        // SAFETY: the list holds `'static` slots.
        let s: &'static Slot = unsafe { &*self.0 };
        self.0 = s.next_kid.get();
        s.listed.set(false);
        Some(s)
    }
}

/// Takes a group's slot and `n` children's, all or none (`None` also when
/// memory is short: the group then polls every child with its own waker).
#[cfg(feature = "alloc")]
pub(crate) fn take_group(n: usize) -> Option<(&'static Slot, alloc::vec::Vec<&'static Slot>)> {
    let mut kids = alloc::vec::Vec::new();
    if kids.try_reserve_exact(n).is_err() {
        return None;
    }
    let g = take()?;
    g.make_group();
    for i in 0..n {
        match take() {
            Some(s) => {
                s.make_child(g, i as u16);
                kids.push(s);
            }
            None => {
                for s in kids {
                    give(s);
                }
                give(g);
                return None;
            }
        }
    }
    Some((g, kids))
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
/// without `alloc`; with it, 65536), or a new chunk could not be allocated.
pub(crate) fn take() -> Option<&'static Slot> {
    let got = FREE.with(|f| {
        if !f.started {
            f.started = true;
            push_chunk(f, &STATIC_CHUNK);
        }
        #[cfg(feature = "alloc")]
        if f.head.is_null() && f.made as usize + CHUNK <= u16::MAX as usize + 1 {
            if let Some(chunk) = new_chunk() {
                push_chunk(f, chunk);
            }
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

/// A new chunk of slots, never freed (see the module's note); `None` when
/// memory is short (no abort: `try_spawn_local` and `join_all` fall back).
#[cfg(feature = "alloc")]
fn new_chunk() -> Option<&'static [Slot]> {
    let layout = core::alloc::Layout::new::<[Slot; CHUNK]>();
    // SAFETY: a layout of non-zero size; the memory is written whole before
    // it is used, and never freed, so `'static` holds.
    unsafe {
        let p = alloc::alloc::alloc(layout) as *mut [Slot; CHUNK];
        if p.is_null() {
            return None;
        }
        p.write([const { Slot::new() }; CHUNK]);
        Some(&*p)
    }
}

/// Gives a slot back.
pub(crate) fn give(slot: &'static Slot) {
    #[cfg(feature = "alloc")]
    slot.ungroup();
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

/// The batch of the passes under way: what the ready list held when the
/// outermost pass began, and what each nested pass added. One for all the
/// nested passes, so a pass nested inside a task's poll (`block_on` in a
/// task) also polls the tasks the passes further up had not reached yet:
/// with a batch of each pass's own, those waited (their wakes ignored, as
/// their slots were queued) until the nested pass ended, and a nested
/// `block_on` waiting for one of them never ended.
static PASS: MainCell<Batch> = MainCell::new(Batch::new());

/// A pass begins: the ready list joins the batch under way.
#[allow(dead_code)]
pub(crate) fn begin_pass() {
    let b = take_ready();
    if b.is_empty() {
        return;
    }
    PASS.with(|p| {
        if p.is_empty() {
            *p = b;
        } else {
            // SAFETY: `p.tail` is a live `'static` slot of a non-empty batch.
            unsafe { (*p.tail).next_ready.set(b.head) };
            p.tail = b.tail;
        }
    });
}

/// The next slot of the batch under way (still marked queued).
#[allow(dead_code)]
pub(crate) fn next_in_pass() -> Option<&'static Slot> {
    PASS.with(|p| p.pop())
}

/// A pass stopped at its time budget: `slot` and the rest of the batch go
/// back to the front of the ready list (for every pass under way: the
/// outer ones then find the batch empty and end too).
#[allow(dead_code)]
pub(crate) fn stop_pass(slot: &'static Slot) {
    let rest = PASS.with(|p| core::mem::replace(p, Batch::new()));
    put_back(Batch::with_front(slot, rest));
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

