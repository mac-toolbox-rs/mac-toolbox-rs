//! Operations: one asynchronous call each, in a nonrelocatable block.
//!
//! ```text
//! [Head][parameter block][..]    one NewPtr block (or one of the pool's)
//! [data buffer]                  NewPtr, the operation's own (optional)
//! ```
//!
//! The system gets only the parameter block's address (and the addresses of
//! the operation's own buffer, or of a buffer the operation owns: see
//! [`OpBox::keep`]). The completion routine steps back from the parameter
//! block to the header, writes `done_tick` and `done`, then sets `PENDING` and
//! calls `WakeUpProcess`. An operation counts as finished **only** when its
//! completion routine has run (`done`): not when `ioResult` <= 0 (with
//! virtual memory on, `ioResult` is set before a deferred completion runs),
//! and not by the trap's D0 (garbage on System 3: -14728, -11048, -9164 seen
//! while the routine had already run with -51).
//!
//! An `OpBox` dropped while its call is in flight becomes an *orphan*: it
//! stays on the in-flight list, with any buffer it owns, and [`turn`] frees
//! it after its completion routine has run. So the system never writes into
//! freed memory, whatever the program drops.

use core::marker::PhantomData;
use core::mem::{size_of, MaybeUninit};
use core::ptr::{addr_of, addr_of_mut, null_mut, NonNull};
use core::task::{Context, Poll, Waker};

use super::cell::MainCell;
use super::io::{Error, Result};
use super::irq::{self, IrqCount, IrqFlag};
use crate::sys;

/// What kind of call an operation makes (for the exit drain).
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Kind {
    /// A File Manager call: always completes (waited for without a bound at exit).
    File = 0,
    /// A driver call that may wait for ever (MacTCP, serial): ended by an
    /// abort call at exit, then waited for with a bound.
    Device = 1,
}

/// What `turn` does with an orphan whose call has completed.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum After {
    /// Free it.
    Free = 0,
    /// It was a `PBOpen`: if it succeeded, close the file it opened (a
    /// `PBCloseAsync` on the same block, still an orphan), then free it.
    CloseRefNum = 1,
}

/// Which convention a call uses for its completion routine.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Convention {
    /// File Manager, Device Manager (`IODone`): the parameter block in A0.
    Register,
    /// MacTCP's `.IPP` driver: a C function with one stack argument.
    CStack,
}

/// Bytes kept for a buffer an operation owns (`keep`): a `Box<[u8]>`,
/// `Vec<u8>`, `IoBuffer` or a `&'static` slice fits.
const KEEP_BYTES: usize = 16;

#[repr(C)]
pub(crate) struct Head {
    /// interrupt: set once the completion routine has run.
    done: IrqFlag,
    /// main: state (IDLE, IN_FLIGHT, FINISHED).
    state: u8,
    /// main: no future owns it any more.
    orphan: bool,
    /// main: Kind.
    kind: u8,
    /// interrupt: `Ticks` when the routine ran.
    done_tick: u32,
    /// main: `Ticks` when the call was made.
    issue_tick: u32,
    /// main: the in-flight list.
    next: *mut Head,
    /// main: the future that waits.
    waker: Option<Waker>,
    /// main: the operation's own data buffer (NewPtr), or null.
    buf: *mut u8,
    buf_len: u32,
    /// main: an owned buffer kept alive while the call is in flight.
    keep: [MaybeUninit<u32>; KEEP_BYTES / 4],
    keep_drop: Option<unsafe fn(*mut u8)>,
    /// main: After.
    after: u8,
    /// main: the call completed before its trap returned.
    inline: bool,
    /// main: the block came from the pool.
    pooled: bool,
}

const IDLE: u8 = 0;
const IN_FLIGHT: u8 = 1;
const FINISHED: u8 = 2;

/// The largest parameter block an operation holds.
const PB_WORDS: usize = {
    const fn max(a: usize, b: usize) -> usize {
        if a > b {
            a
        } else {
            b
        }
    }
    let n = max(size_of::<sys::ParamBlockRec>(), size_of::<sys::TCPiopb>());
    let n = max(n, size_of::<sys::CInfoPBRec>());
    max(n, size_of::<sys::HParamBlockRec>()).div_ceil(4)
};

#[repr(C)]
pub(crate) struct Block {
    head: Head,
    pb: [u32; PB_WORDS],
}

/// Where the parameter block starts in an operation's block.
const PB_OFFSET: usize = core::mem::offset_of!(Block, pb);

/// Statistics, from [`stats`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Calls made.
    pub issued: u32,
    /// Calls seen completed (by a future or by `turn`).
    pub completed: u32,
    /// Calls that completed before their trap returned.
    pub inline: u32,
    /// Operations dropped while in flight.
    pub orphaned: u32,
    /// Orphans freed after their completion.
    pub reaped: u32,
    /// Calls in flight now (orphans included).
    pub in_flight: u32,
    /// Calls whose trap gave a nonzero D0 while the routine had not run
    /// (waited for all the same: a debug count; never seen).
    pub suspect: u32,
    /// Completion routines run (counted at interrupt level).
    pub completions: u32,
    /// Time Manager task runs.
    pub timer_fires: u32,
    /// `Ticks` of the last completion seen, from its routine.
    pub last_done_tick: u32,
    /// The longest time, in ticks, from a completion routine to the reactor
    /// waking the future that waits for it.
    pub max_wake_ticks: u32,
    /// Wakes from a completion that took more than 2 ticks.
    pub late_wakes: u32,
    /// The longest time, in ticks, spent inside a call's trap: the system
    /// working synchronously before it queued the call or completed it
    /// (no event-loop pass can happen meanwhile).
    pub max_trap_ticks: u32,
}

struct Reactor {
    head: *mut Head,
    stats: Stats,
    pool: [*mut Block; POOL],
    pooled: usize,
}

const POOL: usize = 4;

static REACTOR: MainCell<Reactor> =
    MainCell::new(Reactor { head: null_mut(), stats: Stats::new(), pool: [null_mut(); POOL], pooled: 0 });

/// Completion routines run.
static COMPLETIONS: IrqCount = IrqCount::new();

impl Stats {
    const fn new() -> Self {
        Stats {
            issued: 0,
            completed: 0,
            inline: 0,
            orphaned: 0,
            reaped: 0,
            in_flight: 0,
            suspect: 0,
            completions: 0,
            timer_fires: 0,
            last_done_tick: 0,
            max_wake_ticks: 0,
            late_wakes: 0,
            max_trap_ticks: 0,
        }
    }
}

/// The counters so far. Main thread.
pub fn stats() -> Stats {
    let mut s = REACTOR.with(|r| r.stats);
    s.completions = COMPLETIONS.get();
    s.timer_fires = super::tm::fires();
    s
}

/// Calls in flight now. Main thread.
pub fn in_flight() -> u32 {
    REACTOR.with(|r| r.stats.in_flight)
}

/// Fills the pool with `n` blocks (at most 4), against fragmentation of a
/// small heap. Main thread.
pub(crate) fn fill_pool(n: usize) {
    REACTOR.with(|r| {
        while r.pooled < n.min(POOL) {
            // SAFETY: NewPtr gives a nonrelocatable block or null.
            let b = unsafe { sys::NewPtr(size_of::<Block>() as sys::Size) } as *mut Block;
            if b.is_null() {
                break;
            }
            r.pool[r.pooled] = b;
            r.pooled += 1;
        }
    });
}

// ---------------------------------------------------------------------------
// The completion routines (interrupt level)
// ---------------------------------------------------------------------------

/// The completion routine proper, given the parameter block's address.
///
/// Runs at interrupt level (or deferred-task level with virtual memory), on
/// whatever stack was current, with A5 whatever it was: it writes only the
/// operation's header (reached from `pb`) and statics through `IrqFlag`, reads
/// `Ticks`, and calls `WakeUpProcess`, which is interrupt safe. No
/// allocation, no Toolbox, no Memory Manager.
///
/// # Safety
///
/// `pb` is the parameter block of a live operation made by [`OpBox::new`].
#[no_mangle]
pub unsafe extern "C" fn mtb_aio_complete(pb: *mut u8) {
    // SAFETY: (caller) `pb` lies PB_OFFSET bytes into a live Block, which is
    // freed only after `done` has been seen set on the main thread.
    unsafe {
        let head = pb.sub(PB_OFFSET) as *mut Head;
        core::ptr::write_volatile(addr_of_mut!((*head).done_tick), irq::ticks_now());
        (*head).done.set();
    }
    COMPLETIONS.bump();
    irq::signal();
}

/// 68k: the File Manager and the Device Manager call `ioCompletion` with the
/// parameter block in A0 (and the result in D0); the routine may change
/// D0-D2/A0-A1 and must keep the rest. `mtb_aio_complete` is a C function,
/// which keeps D2-D7/A2-A6, so pushing A0 as its argument is enough.
#[cfg(target_arch = "m68k")]
#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn mtb_aio_iodone_68k() {
    core::arch::naked_asm!(
        "move.l %a0, -(%sp)",
        "jsr {f}",
        ".short 0x588F", // addq.l #4,sp
        "rts",
        f = sym mtb_aio_complete,
    )
}

struct Upps {
    register: sys::ProcPtr,
    cstack: sys::ProcPtr,
}

static UPPS: MainCell<Upps> = MainCell::new(Upps { register: None, cstack: None });

/// The routine's address for `ioCompletion`, made once (on PowerPC a
/// routine descriptor, which allocates: main thread only).
fn completion(convention: Convention) -> sys::ProcPtr {
    UPPS.with(|u| {
        let slot = match convention {
            Convention::Register => &mut u.register,
            Convention::CStack => &mut u.cstack,
        };
        if slot.is_none() {
            #[cfg(target_arch = "m68k")]
            {
                let f: usize = match convention {
                    Convention::Register => mtb_aio_iodone_68k as *const () as usize,
                    Convention::CStack => mtb_aio_complete as *const () as usize,
                };
                // SAFETY: a code address as the bindings' ProcPtr (an
                // optional function pointer): the system calls it with the
                // convention chosen above.
                *slot = unsafe { core::mem::transmute::<usize, sys::ProcPtr>(f) };
            }
            #[cfg(not(target_arch = "m68k"))]
            {
                // uppIOCompletionProcInfo: kRegisterBased, parameter in A0, 4
                // bytes (0x9802); uppTCPIOCompletionProcInfo: kCStackBased, one
                // 4-byte parameter (0xC1).
                let info: sys::ProcInfoType = match convention {
                    Convention::Register => 0x9802,
                    Convention::CStack => 0xC1,
                };
                // SAFETY: main thread; a routine descriptor for a native
                // function with the matching signature, kept for the program's
                // life (never disposed).
                unsafe {
                    let f = core::mem::transmute::<unsafe extern "C" fn(*mut u8), sys::ProcPtr>(mtb_aio_complete);
                    let upp = sys::NewRoutineDescriptor(f, info, 1);
                    *slot = core::mem::transmute::<sys::UniversalProcPtr, sys::ProcPtr>(upp);
                }
            }
        }
        *slot
    })
}

// ---------------------------------------------------------------------------
// One operation, owned
// ---------------------------------------------------------------------------

/// An operation's block, owned by a future or a stream. Not `Send`: main
/// thread only.
pub(crate) struct OpBox {
    ptr: NonNull<Block>,
    _not_send: PhantomData<*mut ()>,
}

impl OpBox {
    /// A zeroed operation with a data buffer of `buf_len` bytes (0: none).
    pub(crate) fn new(kind: Kind, buf_len: usize) -> Result<OpBox> {
        crate::main_thread::assert_main("aio operation");
        super::init();
        if super::shut_down() {
            // After the exit's drain nothing would wait for a new call.
            return Err(Error::new(super::io::ErrorKind::Other));
        }
        let from_pool = REACTOR.with(|r| {
            if r.pooled > 0 {
                r.pooled -= 1;
                Some(r.pool[r.pooled])
            } else {
                None
            }
        });
        let (block, pooled) = match from_pool {
            Some(b) => (b, true),
            // SAFETY: NewPtr gives a nonrelocatable block or null.
            None => (unsafe { sys::NewPtr(size_of::<Block>() as sys::Size) } as *mut Block, false),
        };
        let Some(ptr) = NonNull::new(block) else {
            return Err(Error::out_of_memory());
        };
        let mut buf = null_mut();
        if buf_len > 0 {
            // SAFETY: NewPtr gives a nonrelocatable block or null.
            buf = unsafe { sys::NewPtr(buf_len as sys::Size) } as *mut u8;
            if buf.is_null() {
                give_back(block, pooled);
                return Err(Error::out_of_memory());
            }
        }
        // SAFETY: `block` is a live block of the right size, ours alone; the
        // header is written whole and the parameter block zeroed.
        unsafe {
            addr_of_mut!((*block).head).write(Head {
                done: IrqFlag::new(),
                state: IDLE,
                orphan: false,
                kind: kind as u8,
                done_tick: 0,
                issue_tick: 0,
                next: null_mut(),
                waker: None,
                buf,
                buf_len: buf_len as u32,
                keep: [MaybeUninit::uninit(); KEEP_BYTES / 4],
                keep_drop: None,
                after: After::Free as u8,
                inline: false,
                pooled,
            });
            addr_of_mut!((*block).pb).write([0; PB_WORDS]);
        }
        Ok(OpBox { ptr, _not_send: PhantomData })
    }

    fn head(&self) -> *mut Head {
        // SAFETY: the block is alive while `self` is.
        unsafe { addr_of_mut!((*self.ptr.as_ptr()).head) }
    }

    fn pb_bytes(&self) -> *mut u8 {
        // SAFETY: as in `head`.
        unsafe { addr_of_mut!((*self.ptr.as_ptr()).pb) as *mut u8 }
    }

    /// The parameter block as a File Manager / Device Manager block.
    pub(crate) fn io(&mut self) -> *mut sys::ParamBlockRec {
        self.debug_not_in_flight();
        self.pb_bytes() as *mut sys::ParamBlockRec
    }

    /// The parameter block as an HFS catalog block (`PBGetCatInfo`).
    pub(crate) fn cat(&mut self) -> *mut sys::CInfoPBRec {
        self.debug_not_in_flight();
        self.pb_bytes() as *mut sys::CInfoPBRec
    }

    /// The parameter block as an HFS block (`PBDirCreate`).
    pub(crate) fn hio(&mut self) -> *mut sys::HParamBlockRec {
        self.debug_not_in_flight();
        self.pb_bytes() as *mut sys::HParamBlockRec
    }

    /// The parameter block as a MacTCP block.
    pub(crate) fn tcp(&mut self) -> *mut sys::TCPiopb {
        self.debug_not_in_flight();
        self.pb_bytes() as *mut sys::TCPiopb
    }

    /// Zeroes the parameter block (for a new call on the same operation).
    pub(crate) fn clear_pb(&mut self) {
        self.debug_not_in_flight();
        // SAFETY: the block's own parameter block, not in flight.
        unsafe { addr_of_mut!((*self.ptr.as_ptr()).pb).write([0; PB_WORDS]) };
    }

    #[inline]
    fn debug_not_in_flight(&self) {
        // SAFETY: a main-thread field of the live block.
        debug_assert!(unsafe { (*self.head()).state } != IN_FLIGHT);
    }

    /// The operation's own data buffer (not while its call is in flight).
    pub(crate) fn buf(&mut self) -> &mut [u8] {
        // SAFETY: the buffer is `buf_len` bytes of the operation's own. The
        // system reads or writes it only while a call is in flight, which is
        // refused here; `&mut self` keeps a call from starting while the
        // slice lives.
        unsafe {
            let h = self.head();
            assert!((*h).state != IN_FLIGHT, "aio: buffer of an operation in flight");
            if (*h).buf.is_null() {
                &mut []
            } else {
                core::slice::from_raw_parts_mut((*h).buf, (*h).buf_len as usize)
            }
        }
    }

    /// Whether the operation's buffer starts with `data`: for a write in
    /// flight, whether a new write of `data` would write the same bytes.
    /// Allowed while in flight: a write call only reads the buffer.
    pub(crate) fn buf_starts_with(&self, data: &[u8]) -> bool {
        // SAFETY: the buffer is `buf_len` bytes of the operation's own,
        // initialized (the caller copied the data in before the call); a
        // write in flight only reads it, so reading it here races with no
        // write. The callers ask only about write calls.
        unsafe {
            let h = self.head();
            if (*h).buf.is_null() || ((*h).buf_len as usize) < data.len() {
                return false;
            }
            core::slice::from_raw_parts((*h).buf, data.len()) == data
        }
    }

    pub(crate) fn buf_ptr(&self) -> *mut u8 {
        // SAFETY: a main-thread field of the live block.
        unsafe { (*self.head()).buf }
    }

    pub(crate) fn buf_len(&self) -> usize {
        // SAFETY: as above.
        unsafe { (*self.head()).buf_len as usize }
    }

    /// Keeps `value` (a buffer the call reads or writes) alive until the
    /// call has completed, also when the operation is orphaned. Not while
    /// in flight; at most one value.
    pub(crate) fn keep<B>(&mut self, value: B) {
        const { assert!(size_of::<B>() <= KEEP_BYTES && core::mem::align_of::<B>() <= 4) };
        self.debug_not_in_flight();
        unsafe fn drop_it<B>(p: *mut u8) {
            // SAFETY: (caller) `p` holds a `B` written by `keep` and not yet
            // taken.
            unsafe { core::ptr::drop_in_place(p as *mut B) }
        }
        // SAFETY: the keep area is big and aligned enough (checked above) and
        // empty (taken or never filled: `keep_drop` is None).
        unsafe {
            let h = self.head();
            assert!((*h).keep_drop.is_none());
            (addr_of_mut!((*h).keep) as *mut B).write(value);
            (*h).keep_drop = Some(drop_it::<B>);
        }
    }

    /// Takes back what [`keep`] kept (after completion).
    pub(crate) fn take_kept<B>(&mut self) -> B {
        self.debug_not_in_flight();
        // SAFETY: `keep::<B>` wrote a B there (the callers pair the types),
        // and `keep_drop` set says it is still there.
        unsafe {
            let h = self.head();
            assert!((*h).keep_drop.is_some());
            (*h).keep_drop = None;
            (addr_of!((*h).keep) as *const B).read()
        }
    }

    pub(crate) fn set_after(&mut self, after: After) {
        // SAFETY: a main-thread field.
        unsafe { (*self.head()).after = after as u8 };
    }

    /// Makes the call: sets `ioCompletion` (offset 12 of every parameter
    /// block) and `ioResult` (offset 16) and links the operation in flight,
    /// then runs `trap`. The trap's own result is not used (see the module).
    ///
    /// # Safety
    ///
    /// The parameter block is filled in for the call, and every address in
    /// it points into this operation's block, its buffer, what it `keep`s, or
    /// memory that outlives the call by other means (a stream's buffer that
    /// is freed only after the stream is released).
    pub(crate) unsafe fn start(&mut self, convention: Convention, trap: impl FnOnce(*mut u8) -> i16) {
        let routine = completion(convention);
        let h = self.head();
        // SAFETY: main thread; the block is ours and not in flight (asserted).
        unsafe {
            assert!((*h).state != IN_FLIGHT, "aio: call started twice");
            (*h).done.clear();
            (*h).inline = false;
            let pb = self.pb_bytes();
            (pb.add(12) as *mut sys::ProcPtr).write_unaligned(routine);
            (pb.add(16) as *mut i16).write_unaligned(1);
            (*h).issue_tick = irq::ticks_now();
            (*h).state = IN_FLIGHT;
            REACTOR.with(|r| {
                (*h).next = r.head;
                r.head = h;
                r.stats.issued = r.stats.issued.wrapping_add(1);
                r.stats.in_flight += 1;
            });
            let d0 = trap(pb);
            let in_trap = irq::ticks_now().wrapping_sub((*h).issue_tick);
            REACTOR.with(|r| r.stats.max_trap_ticks = r.stats.max_trap_ticks.max(in_trap));
            if (*h).done.get() {
                (*h).inline = true;
                REACTOR.with(|r| r.stats.inline = r.stats.inline.wrapping_add(1));
            } else if d0 != 0 {
                REACTOR.with(|r| r.stats.suspect = r.stats.suspect.wrapping_add(1));
            }
        }
    }

    /// The call's `ioResult` once its routine has run, else `Pending` with
    /// the waker kept for [`turn`]. Before any call: `Ready(0)`.
    pub(crate) fn poll_done(&mut self, cx: &mut Context<'_>) -> Poll<i16> {
        let h = self.head();
        // SAFETY: main thread; `done` is read through IrqFlag; once it is set
        // the system has finished with the block.
        unsafe {
            if (*h).state == IN_FLIGHT {
                if !(*h).done.get() {
                    match &(*h).waker {
                        Some(w) if w.will_wake(cx.waker()) => {}
                        _ => (*h).waker = Some(cx.waker().clone()),
                    }
                    return Poll::Pending;
                }
                finish(h);
            }
            Poll::Ready(self.result())
        }
    }

    /// Like `poll_done` without a waker: `Some(ioResult)` once done.
    pub(crate) fn check_done(&mut self) -> Option<i16> {
        let h = self.head();
        // SAFETY: as in `poll_done`.
        unsafe {
            if (*h).state == IN_FLIGHT {
                if !(*h).done.get() {
                    return None;
                }
                finish(h);
            }
            Some(self.result())
        }
    }

    fn result(&self) -> i16 {
        // SAFETY: not in flight: the parameter block is ours to read.
        unsafe { (self.pb_bytes().add(16) as *const i16).read_unaligned() }
    }

    /// True between the call and the main thread seeing its completion.
    pub(crate) fn in_flight(&self) -> bool {
        // SAFETY: a main-thread field.
        unsafe { (*self.head()).state == IN_FLIGHT }
    }

    /// The last call completed inside its trap.
    pub(crate) fn was_inline(&self) -> bool {
        // SAFETY: a main-thread field.
        unsafe { (*self.head()).inline }
    }

}

/// Marks a completed operation finished and takes it off the list.
/// SAFETY (caller): main thread; `h` is in flight and done.
unsafe fn finish(h: *mut Head) {
    // SAFETY: (caller).
    unsafe {
        unlink(h);
        (*h).state = FINISHED;
        let tick = core::ptr::read_volatile(addr_of!((*h).done_tick));
        REACTOR.with(|r| {
            r.stats.completed = r.stats.completed.wrapping_add(1);
            r.stats.in_flight -= 1;
            r.stats.last_done_tick = tick;
        });
    }
}

unsafe fn unlink(h: *mut Head) {
    REACTOR.with(|r| {
        // SAFETY: main thread; every node on the list is a live block.
        unsafe {
            let mut link: *mut *mut Head = &mut r.head;
            while !(*link).is_null() {
                if *link == h {
                    *link = (*h).next;
                    (*h).next = null_mut();
                    return;
                }
                link = addr_of_mut!((**link).next);
            }
        }
    })
}

fn give_back(block: *mut Block, pooled: bool) {
    let returned = pooled
        && REACTOR.with(|r| {
            if r.pooled < POOL {
                r.pool[r.pooled] = block;
                r.pooled += 1;
                true
            } else {
                false
            }
        });
    if !returned {
        // SAFETY: a NewPtr block nothing refers to any more.
        unsafe { sys::DisposePtr(block as sys::Ptr) };
    }
}

/// Frees an operation that is not in flight and on no list.
/// SAFETY (caller): nothing refers to the block, its buffer or its kept
/// value any more.
unsafe fn free_block(h: *mut Head) {
    // SAFETY: (caller).
    unsafe {
        (*h).waker = None;
        if let Some(d) = (*h).keep_drop.take() {
            d(addr_of_mut!((*h).keep) as *mut u8);
        }
        if !(*h).buf.is_null() {
            sys::DisposePtr((*h).buf as sys::Ptr);
            (*h).buf = null_mut();
        }
        let pooled = (*h).pooled;
        give_back(h as *mut Block, pooled);
    }
}

impl Drop for OpBox {
    fn drop(&mut self) {
        let h = self.head();
        // SAFETY: main thread (OpBox is not Send). In flight and not done:
        // the block becomes an orphan on the list, freed by `turn` after its
        // routine has run. Otherwise nothing refers to it: freed now, or
        // reused for the background close of a file its finished open
        // opened (the open's future was dropped before it took the refNum).
        unsafe {
            if (*h).state == IN_FLIGHT {
                if !(*h).done.get() {
                    (*h).orphan = true;
                    (*h).waker = None;
                    REACTOR.with(|r| r.stats.orphaned = r.stats.orphaned.wrapping_add(1));
                    return;
                }
                finish(h);
            }
            if (*h).state == FINISHED && (*h).after == After::CloseRefNum as u8 {
                (*h).orphan = true;
                (*h).waker = None;
                if reissue_close(h) {
                    REACTOR.with(|r| r.stats.orphaned = r.stats.orphaned.wrapping_add(1));
                    return;
                }
            }
            free_block(h);
        }
    }
}

// ---------------------------------------------------------------------------
// The reactor's turn
// ---------------------------------------------------------------------------

/// The first operation on the list whose routine has run.
fn first_done() -> Option<*mut Head> {
    REACTOR.with(|r| {
        let mut h = r.head;
        // SAFETY: main thread; the list holds live blocks.
        unsafe {
            while !h.is_null() {
                if (*h).done.get() {
                    return Some(h);
                }
                h = (*h).next;
            }
        }
        None
    })
}

/// The main thread's half of the completions: wakes the futures whose calls
/// have ended and frees the orphans whose calls have ended. Called by
/// `aio::turn` when `PENDING` was set (and by the exit drain).
pub(crate) fn turn_ops() {
    while let Some(h) = first_done() {
        // SAFETY: main thread; `h` is a live block in flight whose routine
        // has run, so the system is done with it.
        unsafe {
            finish(h);
            if (*h).orphan {
                if (*h).after == After::CloseRefNum as u8 && reissue_close(h) {
                    continue;
                }
                REACTOR.with(|r| r.stats.reaped = r.stats.reaped.wrapping_add(1));
                free_block(h);
            } else if let Some(w) = (*h).waker.take() {
                let lat = irq::ticks_now().wrapping_sub(core::ptr::read_volatile(addr_of!((*h).done_tick)));
                REACTOR.with(|r| {
                    if lat > r.stats.max_wake_ticks {
                        r.stats.max_wake_ticks = lat;
                    }
                    if lat > 2 {
                        r.stats.late_wakes = r.stats.late_wakes.wrapping_add(1);
                    }
                });
                // The list is not borrowed here, so a waker that does more
                // than set a flag cannot upset it.
                w.wake();
            }
        }
    }
}

/// A finished orphaned `PBOpen` that opened a file: close it in the
/// background on the same block. False when there is nothing to close.
/// SAFETY (caller): main thread; `h` is finished and orphaned.
unsafe fn reissue_close(h: *mut Head) -> bool {
    // SAFETY: (caller): the block is ours again.
    unsafe {
        (*h).after = After::Free as u8;
        let pb = (h as *mut u8).add(PB_OFFSET) as *mut sys::ParamBlockRec;
        if (*pb).ioParam.ioResult != 0 {
            return false;
        }
        let ref_num = (*pb).ioParam.ioRefNum;
        let mut op = OpBox { ptr: NonNull::new_unchecked(h as *mut Block), _not_send: PhantomData };
        op.clear_pb();
        (*op.io()).ioParam.ioRefNum = ref_num;
        op.start(Convention::Register, |pb| sys::PBCloseAsync(pb as sys::ParmBlkPtr));
        // Still an orphan: `turn` frees it when the close has completed.
        core::mem::forget(op);
        true
    }
}

/// Waits for calls in flight at exit: File Manager calls without a bound
/// (they always complete; an offline volume goes through the system's
/// disk-switch dialog), the others for at most `device_ticks`. Gives the
/// calls still in flight.
pub(crate) fn drain(device_ticks: u32) -> u32 {
    let start = irq::ticks_now();
    loop {
        irq::PENDING.clear();
        turn_ops();
        let (n, files) = REACTOR.with(|r| {
            let mut files = 0;
            let mut h = r.head;
            // SAFETY: main thread; live blocks.
            unsafe {
                while !h.is_null() {
                    if (*h).kind == Kind::File as u8 {
                        files += 1;
                    }
                    h = (*h).next;
                }
            }
            (r.stats.in_flight, files)
        });
        if n == 0 || (files == 0 && irq::ticks_now().wrapping_sub(start) > device_ticks) {
            return n;
        }
        // SAFETY: main thread; SystemTask takes no arguments.
        unsafe { sys::SystemTask() };
    }
}
