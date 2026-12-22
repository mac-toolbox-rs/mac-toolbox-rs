/// Compact the application heap.
///
/// The Memory Manager will move unlocked relocatable blocks to create
/// the largest possible contiguous free block. Returns the size of the
/// largest contiguous free block after compaction.
///
/// # Arguments
///
/// * `needed` - The amount of contiguous space needed. The Memory Manager
///   will stop compacting once this much space is available.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::compact_mem;
/// let largest_block = compact_mem(0); // Compact as much as possible
/// ```
#[inline(always)]
pub fn compact_mem(needed: usize) -> usize {
    crate::main_thread::assert_main("mem::compact_mem");
    // Guarded: a compaction the program asks for never gives up the reserve.
    guarded(|| unsafe { mac_toolbox_sys::CompactMem(needed as mac_toolbox_sys::Size) as usize })
}

/// Get the total amount of free memory in the application heap.
///
/// This includes both relocatable and non-relocatable free space,
/// but the memory may be fragmented.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::free_mem;
/// let free = free_mem();
/// ```
#[inline(always)]
pub fn free_mem() -> usize {
    crate::main_thread::assert_main("mem::free_mem");
    unsafe { mac_toolbox_sys::FreeMem() as usize }
}

/// Get the size of the largest contiguous free block.
///
/// Also compacts memory and returns the amount of additional space
/// that could be obtained by purging.
///
/// # Arguments
///
/// * `grow` - If provided, will be set to the amount of additional space
///   available by purging purgeable blocks.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::max_mem;
/// let mut purgeable = 0;
/// let largest = max_mem(Some(&mut purgeable));
/// ```
#[inline(always)]
pub fn max_mem(grow: Option<&mut usize>) -> usize {
    crate::main_thread::assert_main("mem::max_mem");
    let mut grow_val: mac_toolbox_sys::Size = 0;
    let result = guarded(|| unsafe { mac_toolbox_sys::MaxMem(&mut grow_val) });
    if let Some(g) = grow {
        *g = grow_val as usize;
    }
    result as usize
}

/// Bytes kept free for a window besides its title and its `WDEF` (record,
/// regions, drawing, with a margin). See [`has_room_for_window`].
pub const ROOM_WINDOW: usize = 1024;
/// Bytes for a control besides its title and `CDEF`: [`has_room_for_control`].
pub const ROOM_CONTROL: usize = 192;
/// Bytes kept free for a TextEdit record (`TENew`, `TEStyleNew`).
pub const ROOM_TEXT_EDIT: usize = 768;
/// Bytes for a dialog or an alert besides its resources, its item list and
/// the definition procedures they use. See [`has_room_for_dialog`].
pub const ROOM_DIALOG: usize = 1024;

/// True when a block of `bytes` can be had now (the Memory Manager compacts
/// and purges the heap to find it, as it would for the real request): a
/// trial `NewHandle` that is given back at once.
///
/// The Toolbox's own constructors (`NewWindow`, `NewControl`, `TENew`,
/// `GetNewDialog`, the alerts) do not check their allocations: on the 64K
/// ROM of the Macintosh 128K and 512K, and on later ROMs for some of them, a
/// full heap is a system error rather than a nil result. The framework's
/// constructors ask first ([`has_room_for`] and the functions after it, which
/// add what the Toolbox loads), and give `None` (or their failure value).
///
/// On 68k without std it is also false while the memory reserve is gone and
/// cannot be taken back (see [`reserve_intact`]); the trial block does not
/// count the reserve.
#[inline]
pub fn has_room(bytes: usize) -> bool {
    crate::main_thread::assert_main("mem::has_room");
    restore_reserve_with(true) && guarded(|| fits(bytes))
}

/// Purge the application heap: every unlocked purgeable block is released
/// (`PurgeMem`), until `needed` contiguous bytes are free (`usize::MAX` for
/// all). A pinned block (`handle::Pinned`) or a locked one (a guard of
/// `lock()`, `lock_high()` and the like is alive) stays.
#[inline]
pub fn purge_mem(needed: usize) {
    crate::main_thread::assert_main("mem::purge_mem");
    let needed = needed.min(mac_toolbox_sys::Size::MAX as usize) as mac_toolbox_sys::Size;
    // Guarded: the Memory Manager calls the grow-zone function when the
    // purge does not free `needed` bytes (seen on the Quadra 800 with
    // 7.6.1: `purge_mem(usize::MAX)` gave the reserve up, and the next
    // allocation took it back, 2 KB less free for the program than before);
    // a purge the program asks for never gives up the reserve.
    guarded(|| unsafe { mac_toolbox_sys::PurgeMem(needed) })
}

/// How far the application heap can still grow, in bytes: from its end
/// (low-memory `HeapEnd`) to its limit (`ApplLimit`), above which the stack
/// is. The heap starts small and grows on demand, so free memory is
/// [`free_mem`] plus this. Reads low memory only: no compaction, no purge
/// (unlike [`max_mem`]). 0 on PowerPC, where the heap is made whole.
#[inline]
pub fn heap_growth_room() -> usize {
    #[cfg(target_arch = "m68k")]
    unsafe {
        let end = core::ptr::read_volatile(0x114 as *const u32);
        let limit = core::ptr::read_volatile(0x130 as *const u32);
        (limit & 0x00FF_FFFF).saturating_sub(end & 0x00FF_FFFF) as usize
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        0
    }
}

// ============================================================================
// The main stack (68k)
// ============================================================================
//
// On 68k the program's stack runs down from `CurStackBase` (the start of the
// application's globals) to `ApplLimit`, the limit the heap may grow up to.
// The System gives 8 KB before Color QuickDraw (the 128K to the Plus and SE)
// and 24 KB with it; once the heap has grown to `ApplLimit` (a program that
// fills it), a stack deeper than that runs into the heap: system error 28
// when the stack sniffer (a VBL task) sees it, and silently corrupted heap
// blocks when it does not (seen on the 128K). Apple's way to get more is
// `SetApplLimit` before the heap grows (Inside Macintosh: Memory, "Changing
// the Size of the Stack"): `#[mac_main]` does it at start-up
// ([`default_stack_size`], or `#[mac_main(stack = BYTES)]`), and
// [`set_stack_size`] does it later. Without std a program's `async` tasks
// pinned with `core::pin::pin!` (`Executor`) live on this stack too.

/// The stack `#[mac_main]` gives a program on a Macintosh with 128 KB of
/// RAM (64K ROM): 12 KB, 4 KB more than the System's 8 KB, out of a heap of
/// about 80 KB.
pub const STACK_SMALL: usize = 12 * 1024;
/// The stack `#[mac_main]` gives a program on every other 68k Mac whose
/// System gives less (the 512K, 512Ke, Plus and SE: 8 KB): 16 KB. A System
/// that gives more (24 KB with Color QuickDraw) keeps its size.
pub const STACK_DEFAULT: usize = 16 * 1024;
/// The smallest stack [`set_stack_size`] sets.
pub const STACK_MIN: usize = 4 * 1024;

/// Why [`set_stack_size`] could not set the stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackError {
    /// The heap has already grown past where the new limit would be (ask
    /// before the heap grows: at start-up, or with `#[mac_main(stack = N)]`).
    HeapInTheWay,
    /// Smaller than [`STACK_MIN`], or smaller than what is in use now.
    TooSmall,
    /// Not on this system: PowerPC (the stack is the code fragment's, set
    /// by the linker's `--mac-stack`), A/UX.
    Unsupported,
}

#[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
mod stack {
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

    /// The stack's base as `#[mac_main]` saw it (a fallback for Systems
    /// whose `CurStackBase` is not set).
    pub(super) static TOP: AtomicU32 = AtomicU32::new(0);
    /// The painted range (see `paint_stack`).
    pub(super) static PAINTED: AtomicU32 = AtomicU32::new(0);
    pub(super) const PATTERN: u32 = 0x5AA5_C33C;

    /// A low-memory pointer, without the flags byte a 24-bit system may keep
    /// in its top byte.
    pub(super) fn lm_ptr(addr: usize) -> usize {
        // SAFETY: low memory, readable on every 68k Mac.
        let v = unsafe { core::ptr::read_volatile(addr as *const u32) } as usize;
        // SAFETY: as above (MemTop).
        let memtop = unsafe { core::ptr::read_volatile(0x108 as *const u32) } as usize;
        if memtop & 0xFF00_0000 == 0 && memtop <= 0x0100_0000 {
            v & 0x00FF_FFFF
        } else {
            v
        }
    }

    pub(super) fn sp() -> usize {
        let here = 0u8;
        core::hint::black_box(&here) as *const u8 as usize
    }

    /// `CurStackBase`, or (not set: 0 or above `MemTop`) what `#[mac_main]` saw.
    pub(super) fn base() -> usize {
        let b = lm_ptr(0x908);
        let limit = lm_ptr(0x130);
        let memtop = lm_ptr(0x108);
        if b > limit && b <= memtop && b != 0x00FF_FFFF {
            b
        } else {
            let t = TOP.load(Relaxed) as usize;
            if t > limit {
                t
            } else {
                (sp() + 255) & !255
            }
        }
    }
}

/// The main stack's size in bytes: from its base down to `ApplLimit`. 0 on
/// PowerPC and A/UX.
pub fn stack_size() -> usize {
    #[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
    {
        stack::base().saturating_sub(stack::lm_ptr(0x130))
    }
    #[cfg(not(all(target_arch = "m68k", not(target_os = "aux"))))]
    {
        0
    }
}

/// The stack left below the caller: from here down to `ApplLimit` (68k; 0
/// elsewhere). With the heap grown to its limit, using more than this is
/// system error 28.
pub fn stack_left() -> usize {
    #[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
    {
        stack::sp().saturating_sub(stack::lm_ptr(0x130))
    }
    #[cfg(not(all(target_arch = "m68k", not(target_os = "aux"))))]
    {
        0
    }
}

/// The stack `#[mac_main]` sets up on this Macintosh when the program does
/// not name one: [`STACK_SMALL`] with 128 KB of RAM, else
/// [`STACK_DEFAULT`]; never less than the System gave (0 on PowerPC and
/// A/UX: the System's).
pub fn default_stack_size() -> usize {
    #[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
    {
        let want = if stack::lm_ptr(0x108) <= 0x2_0000 { STACK_SMALL } else { STACK_DEFAULT };
        want.max(stack_size())
    }
    #[cfg(not(all(target_arch = "m68k", not(target_os = "aux"))))]
    {
        0
    }
}

/// Makes the main stack `bytes` long (rounded up to 4) by moving the heap's
/// limit (`SetApplLimit`), as Inside Macintosh describes: the heap gives up
/// what the stack gains. Gives the size now. Ask before the heap grows
/// (`#[mac_main(stack = BYTES)]` does it before `main`): once the heap has
/// grown past the new limit it is [`StackError::HeapInTheWay`]. Making the
/// stack smaller is refused below [`STACK_MIN`] or below what is in use.
/// 68k only.
pub fn set_stack_size(bytes: usize) -> Result<usize, StackError> {
    #[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
    {
        crate::main_thread::assert_main("mem::set_stack_size");
        let bytes = (bytes + 3) & !3;
        if bytes < STACK_MIN {
            return Err(StackError::TooSmall);
        }
        let base = stack::base();
        let Some(limit) = base.checked_sub(bytes) else { return Err(StackError::HeapInTheWay) };
        // What is in use, with room for interrupts on top of it.
        if limit + 512 > stack::sp() {
            return Err(StackError::TooSmall);
        }
        let heap_end = stack::lm_ptr(0x114);
        if limit < heap_end + 64 {
            return Err(StackError::HeapInTheWay);
        }
        // SAFETY: main thread; the new limit is above the heap's end and
        // below what the stack uses now, so neither the heap nor the stack
        // has anything in the range that changes hands.
        unsafe { mac_toolbox_sys::SetApplLimit(limit as mac_toolbox_sys::Ptr) };
        // SAFETY: MemError reads the low-memory error of the last call.
        if unsafe { mac_toolbox_sys::MemError() } != 0 {
            return Err(StackError::HeapInTheWay);
        }
        Ok(stack_size())
    }
    #[cfg(not(all(target_arch = "m68k", not(target_os = "aux"))))]
    {
        let _ = bytes;
        Err(StackError::Unsupported)
    }
}

/// Fills the stack below the caller with a pattern, for [`stack_peak`]: a
/// measure of how deep the program's stack goes (the program's frames,
/// the system's traps and interrupts that run on it). 68k; nothing elsewhere.
pub fn paint_stack() {
    #[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
    {
        use core::sync::atomic::Ordering::Relaxed;
        let limit = (stack::lm_ptr(0x130) + 3) & !3;
        // Leave this function's own frame and some room below it alone.
        let top = stack::sp().saturating_sub(256) & !3;
        let mut p = limit;
        while p < top {
            // SAFETY: [ApplLimit, SP - 256) is stack below the deepest live
            // frame: nothing lives there now (an interrupt pushes below the
            // stack pointer and pops before this code runs again), and the
            // heap never grows past ApplLimit.
            unsafe { core::ptr::write_volatile(p as *mut u32, stack::PATTERN) };
            p += 4;
        }
        stack::PAINTED.store(top as u32, Relaxed);
    }
}

/// The deepest the stack has gone since [`paint_stack`], in bytes from its
/// base: at most [`stack_size`] (and at that, it may have gone further,
/// into the heap). 0 before `paint_stack`, and on PowerPC and A/UX.
pub fn stack_peak() -> usize {
    #[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
    {
        use core::sync::atomic::Ordering::Relaxed;
        let top = stack::PAINTED.load(Relaxed) as usize;
        if top == 0 {
            return 0;
        }
        let limit = (stack::lm_ptr(0x130) + 3) & !3;
        let mut p = limit;
        // SAFETY: as in `paint_stack`: reads of the stack's own range.
        while p < top && unsafe { core::ptr::read_volatile(p as *const u32) } == stack::PATTERN {
            p += 4;
        }
        stack::base().saturating_sub(p)
    }
    #[cfg(not(all(target_arch = "m68k", not(target_os = "aux"))))]
    {
        0
    }
}

/// `#[mac_main]`'s start: the stack the program asked for (`stack = N`), or
/// [`default_stack_size`] (0). The same steps as [`set_stack_size`], written
/// out once for start-up (every 68k program has this code: kept small).
#[doc(hidden)]
#[inline(never)]
pub fn __start_stack(requested: usize) {
    #[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
    {
        use core::sync::atomic::Ordering::Relaxed;
        // The entry's frame is a few bytes below the base: the base is taken
        // as the stack pointer rounded up to 256 (`CurStackBase` is not set
        // on every System); off by less than 256 bytes at most.
        let sp = stack::sp();
        let base = (sp + 255) & !255;
        stack::TOP.store(base as u32, Relaxed);
        // SAFETY: low memory, readable on every 68k Mac: MemTop, ApplLimit,
        // HeapEnd (24-bit systems may keep flags in the top byte).
        let (memtop, limit, heap_end) = unsafe {
            let rd = |a: usize| core::ptr::read_volatile(a as *const u32) as usize;
            (rd(0x108), rd(0x130), rd(0x114))
        };
        let mask = if memtop <= 0x0100_0000 { 0x00FF_FFFF } else { usize::MAX };
        let (limit, heap_end) = (limit & mask, heap_end & mask);
        let want = if requested > 0 {
            (requested + 3) & !3
        } else if memtop <= 0x2_0000 {
            STACK_SMALL
        } else {
            STACK_DEFAULT
        };
        let have = base.saturating_sub(limit);
        if want == have || (requested == 0 && have > want) || want < STACK_MIN || want > base {
            return;
        }
        let new = base - want;
        if new + 512 > sp || new < heap_end + 64 {
            return;
        }
        // SAFETY: main thread, before `main`; the new limit is above the
        // heap's end and below the stack in use (as in `set_stack_size`).
        unsafe { mac_toolbox_sys::SetApplLimit(new as mac_toolbox_sys::Ptr) };
    }
    #[cfg(not(all(target_arch = "m68k", not(target_os = "aux"))))]
    let _ = requested;
}

// ============================================================================
// Room for what the Toolbox makes: its records and what it loads for them.
// At the end (see the crate's note on panic locations).
// ============================================================================
//
// Measured in Snow (2026-12-18): each kind made after a purge with less and
// less room, in steps of 16 bytes (32 for alerts), until it failed (system
// error 25 or a hang on both ROMs, nothing made). "Needs" is the room it
// was last made with, above the room it failed at. "First" is the first of
// its kind in a program, made once at a given room: it needs more than the
// ones after it (what it loads stays, purgeable). "Check" is where the
// checks below start to refuse (made at / refused at, the same descent
// against this code): never a failure, always above the need.
//
// | Kind (title)                   | 64K ROM, System 1.1    | 128K ROM, System 3.2   |
// |--------------------------------|------------------------|------------------------|
// | push button, check box, radio  | 737-752 (CDEF 0: 666)  | 881-896 (CDEF 0: 804)  |
// |   ("Button")                   |   check 928 / 912      |   check: above 960 *   |
// | scroll bar ("")                | 1341-1356 (CDEF 1: 1268) | 1341-1356 (CDEF 1: 1268) |
// |                                |   check 1516 / 1500    |   check: above 960 *   |
// | window: document, with and     | 561-576 (WDEF 0 in     | 545-560 (WDEF 0 in     |
// |   without go-away, no-grow     |   memory, not purgeable) |   ROM)                 |
// |                                |   check 1104 / 1088    |   check 1120 / 1104    |
// | window: dialog frames          | 545-560; check 1088    | 513-528; check 1072    |
// | window: rounded (rDocProc)     | 2313-2344 (WDEF 1: 838) | 2537-2568 (WDEF 1: 924) |
// |                                |   check 2920 / 2888    |   check 3560 / 3528    |
// | TextEdit record                | 105-120; first 136     | down to 40; first 136  |
// |                                |   check 840 / 808      |   check 808 / 776      |
// | alert (note, one static text   | 1449-1480 (CDEF 0)     | 1577-1608 (CDEF 0)     |
// |   and an OK button)            |   first 1501-1600      |   first 1701-1800      |
// |                                |   check 2100 / 2000    |   check 2536 / 2504    |
// | dialog (static text, editable  | first 1301-1400 (one   | 1341-1356;             |
// |   text, OK button; no title)   |   run hung at 1500)    |   first 1701-1800      |
// |                                |   check 2800 / 2400    |   check: above 1676 *  |
//
// * In that descent the largest free block on the 512Ke stayed under the
//   room (960 bytes for controls, 1676 for dialogs), and the checks ask for
//   one block: everything was refused, nothing failed.
//
// The definition procedures are what made the old fixed sizes too small:
// CDEF 0 and 1 come from the System file into the application heap
// (purgeable) on both ROMs, WDEF 1 too; WDEF 0 is in ROM on the 128K ROM
// and stays in memory once loaded on the 64K ROM. A control made after a
// purge needs its CDEF loaded again, and the Control Manager does not
// check that it could be. So the checks below count, for each resource the
// Toolbox will load, its size when it is not in memory or may be purged
// (`resource_room`), on top of a fixed size for the records (the `ROOM_*`
// constants, with a margin over the measurement), and they make sure there
// are master pointers for the handles made.
//
// A dialog's controls each have a record (`ROOM_CONTROL_RECORD` and the
// title), its text items a handle of text, its icon and picture items their
// `ICON` and `PICT` (counted since 2026-12-18; purgeable icons since
// 2026-12-19 only the largest, see `items_room`): a dialog of 40 items (30
// check boxes, 6 radio buttons, a scroll bar from a `CNTL`, an OK button, 2
// static texts) used 7,316 to 7,360 bytes on the 128K ROM with System 3.2,
// and the check refuses below a 7,744-byte block (before, it said yes at
// 5,952 and the dialog crashed in `GetNewDialog`).
//
// The checks are estimates; the memory reserve (`mem/reserve.rs`) is what
// makes a shortfall safe, and what disposing, closing and drawing (which
// nothing checks) live on when the heap is full: the checks say yes only
// while it is in place, and their trial block does not count it.

/// Resource types the Toolbox loads for what it makes.
const WDEF: u32 = u32::from_be_bytes(*b"WDEF");
const CDEF: u32 = u32::from_be_bytes(*b"CDEF");

/// The bytes the Toolbox would need to load resource `res_type` `id` now:
/// its size when it is not in memory, or when it is but may be purged (an
/// allocation before the Toolbox's own use may purge it, and it is then
/// loaded again); 0 when it is in memory and stays (in ROM, or not
/// purgeable, or locked), or when there is no such resource. `None` when
/// the Resource Manager has no room even to look it up (a master pointer,
/// and on the 64K ROM a 4-byte block: [`__room_to_look_up`]). Nothing is
/// loaded.
///
/// Looked up as the Window Manager looks up its `WDEF` on the 128K ROM and
/// later: the ROM's resources first (`RomMapInsert`), then the open files.
/// 0 on PowerPC, where these are in ROM or the system heap.
#[inline]
pub fn resource_room(res_type: u32, id: i16) -> Option<usize> {
    crate::main_thread::assert_main("mem::resource_room");
    #[cfg(target_arch = "m68k")]
    unsafe {
        use mac_toolbox_sys as sys;
        if !__room_to_look_up() {
            return None;
        }
        sys::SetResLoad(0);
        if !crate::compat::is_64k_rom() {
            // mapFalse: the ROM's map first, and not loaded, for this call.
            sys::LMSetROMMapInsert(0xFF);
            sys::LMSetTmpResLoad(0);
        }
        let handle = sys::GetResource(res_type, id);
        let error = sys::ResError();
        sys::SetResLoad(1);
        if handle.is_null() {
            // memFullErr: no master pointer for it.
            return if error == -108 { None } else { Some(0) };
        }
        if !(*handle).is_null() {
            let state = crate::compat::h_get_state(handle) as u8;
            // Locked (0x80), or not purgeable (0x40 clear): it stays.
            return if state & 0x80 != 0 || state & 0x40 == 0 {
                Some(0)
            } else {
                Some(sys::GetHandleSize(handle).max(0) as usize)
            };
        }
        Some(sys::GetResourceSizeOnDisk(handle).max(0) as usize)
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        let _ = (res_type, id);
        Some(0)
    }
}

/// True when the Resource Manager has the room to look a resource up
/// without loading it (`SetResLoad(false)`) now. The 64K ROM (Macintosh 128K
/// and 512K) makes a handle of 4 bytes for a resource that is not in memory
/// and empties it, without checking that it got one: with the heap full (no
/// free master pointer that can be had, or not 12 bytes), `EmptyHandle` of
/// nil and system error 2 (seen in Snow, 2026-12-19: `Menu::from_resource`
/// and a first rounded window, through [`resource_room`], with the heap
/// full, on all four 64K ROM configurations; the 128K ROM checks). So on the
/// 64K ROM a trial block of 4 bytes first, guarded: the Resource Manager's
/// own block then fits where the trial was. Always true on later ROMs.
#[doc(hidden)]
#[inline]
pub fn __room_to_look_up() -> bool {
    !crate::compat::is_64k_rom() || guarded(|| fits(4))
}

/// True when resource `res_type` `id` is purgeable (its `resPurgeable`
/// attribute; from its handle's state when it is in memory). Nothing is
/// loaded. False when there is no such resource, and on PowerPC.
#[inline]
fn resource_purgeable(res_type: u32, id: i16) -> bool {
    #[cfg(target_arch = "m68k")]
    unsafe {
        use mac_toolbox_sys as sys;
        if !__room_to_look_up() {
            return false;
        }
        sys::SetResLoad(0);
        let handle = sys::GetResource(res_type, id);
        sys::SetResLoad(1);
        if handle.is_null() {
            return false;
        }
        if !(*handle).is_null() {
            let state = crate::compat::h_get_state(handle) as u8;
            return state & 0xC0 == 0x40;
        }
        sys::GetResAttrs(handle) & 0x20 != 0
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        let _ = (res_type, id);
        false
    }
}

/// True when the Toolbox can make something that takes `bytes` and makes
/// `handles` handles, after loading `resources` (type, ID) as it will: the
/// memory reserve in place (taken back now if it was given up, purging what
/// is purgeable), then one block of `bytes`, plus what [`resource_room`]
/// says each resource needs, plus the blocks of master pointers the handles
/// need ([`master_room`]), beside the reserve ([`has_room`]).
#[inline]
pub fn has_room_for(bytes: usize, handles: usize, resources: &[(u32, i16)]) -> bool {
    crate::main_thread::assert_main("mem::has_room_for");
    restore_reserve_with(true)
        && guarded(|| {
            let mut total = bytes.saturating_add(master_room(handles));
            for &(res_type, id) in resources {
                match resource_room(res_type, id) {
                    Some(more) => total = total.saturating_add(more),
                    None => return false,
                }
            }
            fits(total)
        })
}

/// A trial block of `bytes` (`NewHandle`, given back at once). The caller
/// guards it.
#[inline]
fn fits(bytes: usize) -> bool {
    let bytes = bytes.min(mac_toolbox_sys::Size::MAX as usize) as mac_toolbox_sys::Size;
    unsafe {
        let trial = mac_toolbox_sys::NewHandle(bytes);
        if trial.is_null() {
            false
        } else {
            mac_toolbox_sys::DisposeHandle(trial);
            true
        }
    }
}

/// The bytes the Memory Manager needs for master pointers when `handles`
/// more handles are made now: nothing while the application heap's free
/// master pointers (the list from its zone header's `hFstFree`) are enough,
/// else a nonrelocatable block of `moreMast` of them for each lack of that
/// many (with its header). Reads the heap only. 0 on PowerPC.
#[inline]
pub fn master_room(handles: usize) -> usize {
    #[cfg(target_arch = "m68k")]
    unsafe {
        // ApplZone ($2AA); the zone's hFstFree (offset 8) and moreMast (20).
        let zone = core::ptr::read_volatile(0x2AA as *const usize);
        if zone == 0 {
            return 0;
        }
        let mut free = 0usize;
        let mut master = core::ptr::read_unaligned((zone + 8) as *const usize);
        // Each free master pointer holds the address of the next one.
        while master != 0 && free < handles {
            free += 1;
            master = core::ptr::read_unaligned(master as *const usize);
        }
        if free >= handles {
            return 0;
        }
        let per_block = (core::ptr::read_unaligned((zone + 20) as *const i16).max(1)) as usize;
        let blocks = (handles - free).div_ceil(per_block);
        blocks * (per_block * 4 + 12)
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        let _ = handles;
        0
    }
}

/// Bytes kept free for a window with rounded corners (`rDocProc`, WDEF 1)
/// besides its title and `WDEF`: its regions take more than [`ROOM_WINDOW`].
pub const ROOM_ROUND_WINDOW: usize = 2048;

/// The fixed part of a window's room: [`ROOM_ROUND_WINDOW`] for WDEF 1,
/// else [`ROOM_WINDOW`].
#[inline]
fn window_room(proc_id: i16) -> usize {
    if proc_id >> 4 == 1 { ROOM_ROUND_WINDOW } else { ROOM_WINDOW }
}

/// Room for a window (`NewWindow`) of definition `proc_id` with a title of
/// `title_len` bytes: [`ROOM_WINDOW`] (or [`ROOM_ROUND_WINDOW`]), the title,
/// and its `WDEF`.
#[inline]
pub fn has_room_for_window(proc_id: i16, title_len: usize) -> bool {
    has_room_for(window_room(proc_id) + title_len, 8, &[(WDEF, proc_id >> 4)])
}

/// Room for a control (`NewControl`) of definition `proc_id` with a title
/// of `title_len` bytes: [`ROOM_CONTROL`], the title, and its `CDEF`.
#[inline]
pub fn has_room_for_control(proc_id: i16, title_len: usize) -> bool {
    has_room_for(ROOM_CONTROL + title_len, 2, &[(CDEF, proc_id >> 4)])
}

/// Room for a TextEdit record (`TENew`, `TEStyleNew`): [`ROOM_TEXT_EDIT`].
#[inline]
pub fn has_room_for_text_edit() -> bool {
    has_room_for(ROOM_TEXT_EDIT, 3, &[])
}

/// Reads the big-endian `i16` at `offset` of a loaded resource `res_type`
/// `id`, and the byte after `title_at` (a Pascal string's length; 0 when
/// `title_at` is 0); `None` when it is missing or too short. Loading it is
/// what the Toolbox will do first; nothing moves while it is read.
#[inline]
fn template_field(res_type: u32, id: i16, offset: usize, title_at: usize) -> Option<(i16, usize)> {
    unsafe {
        let handle = mac_toolbox_sys::GetResource(res_type, id);
        if handle.is_null() || (*handle).is_null() {
            return None;
        }
        let size = mac_toolbox_sys::GetHandleSize(handle).max(0) as usize;
        if size < offset + 2 || (title_at != 0 && size <= title_at) {
            return None;
        }
        let bytes = *handle as *const u8;
        let field = i16::from_be_bytes([*bytes.add(offset), *bytes.add(offset + 1)]);
        let title = if title_at == 0 { 0 } else { *bytes.add(title_at) as usize };
        Some((field, title))
    }
}

/// Room for a window from its `WIND` resource (`GetNewWindow`): as
/// [`has_room_for_window`] with the template's definition and title, plus
/// the template. False when the template is missing.
#[inline]
pub fn has_room_for_window_resource(wind_id: i16) -> bool {
    const WIND: u32 = u32::from_be_bytes(*b"WIND");
    checked(|| match template_field(WIND, wind_id, 8, 18) {
        Some((proc_id, title_len)) => has_room_for(window_room(proc_id) + title_len, 8, &[(WIND, wind_id), (WDEF, proc_id >> 4)]),
        None => false,
    })
}

/// Room for a control from its `CNTL` resource (`GetNewControl`): as
/// [`has_room_for_control`] with the template's definition and title, plus
/// the template. False when the template is missing.
#[inline]
pub fn has_room_for_control_resource(cntl_id: i16) -> bool {
    const CNTL: u32 = u32::from_be_bytes(*b"CNTL");
    checked(|| match template_field(CNTL, cntl_id, 16, 22) {
        Some((proc_id, title_len)) => has_room_for(ROOM_CONTROL + title_len, 2, &[(CNTL, cntl_id), (CDEF, proc_id >> 4)]),
        None => false,
    })
}

/// Room for a dialog from its `DLOG` resource (`GetNewDialog`): see
/// [`has_room_for_items`]. False when a template is missing.
#[inline]
pub fn has_room_for_dialog(dlog_id: i16) -> bool {
    const DLOG: u32 = u32::from_be_bytes(*b"DLOG");
    checked(|| {
        let Some((proc_id, title_len)) = template_field(DLOG, dlog_id, 8, 20) else { return false };
        let Some((ditl_id, _)) = template_field(DLOG, dlog_id, 18, 0) else { return false };
        let window = title_len + window_room(proc_id) - ROOM_WINDOW;
        has_room_for_items(ditl_id, window, &[(DLOG, dlog_id), (WDEF, proc_id >> 4)])
    })
}

/// Room for an alert from its `ALRT` resource (`Alert`, `NoteAlert`, ...),
/// with the `ICON` it shows (`icon`: 0 stop, 1 note, 2 caution; -1 none):
/// see [`has_room_for_items`]; an alert's window is a dialog frame (WDEF 0).
/// False when a template is missing.
#[inline]
pub fn has_room_for_alert(alrt_id: i16, icon: i16) -> bool {
    const ALRT: u32 = u32::from_be_bytes(*b"ALRT");
    const ICON: u32 = u32::from_be_bytes(*b"ICON");
    checked(|| {
        let Some((ditl_id, _)) = template_field(ALRT, alrt_id, 8, 0) else { return false };
        if icon >= 0 {
            has_room_for_items(ditl_id, 0, &[(ALRT, alrt_id), (WDEF, 0), (ICON, icon)])
        } else {
            has_room_for_items(ditl_id, 0, &[(ALRT, alrt_id), (WDEF, 0)])
        }
    })
}

/// Room for a dialog or an alert whose item list is `DITL` `ditl_id`, with
/// `extra` bytes for its window (its title; more for rounded corners), after
/// loading `first`: [`ROOM_DIALOG`], `extra`, the item list twice (the
/// resource and the Dialog Manager's copy), [`ROOM_TEXT_EDIT`] when an item
/// is editable text, for each control item its record and title
/// ([`ROOM_CONTROL_RECORD`]) and its `CDEF` (`CNTL` templates read for
/// theirs), for each text item its text, for each icon and picture item its
/// `ICON` or `PICT`, and master pointers for two handles an item. False when
/// the item list is missing (or purged while it is read: no room).
#[inline]
pub fn has_room_for_items(ditl_id: i16, extra: usize, first: &[(u32, i16)]) -> bool {
    checked(|| items_room(ditl_id, extra, first))
}

/// A control's record and the header of its block, besides its title: what
/// `NewControl` allocates for each control item of a dialog.
pub const ROOM_CONTROL_RECORD: usize = 56;

/// [`has_room_for_items`], inside its guard.
#[inline]
fn items_room(ditl_id: i16, extra: usize, first: &[(u32, i16)]) -> bool {
    const DITL: u32 = u32::from_be_bytes(*b"DITL");
    const CNTL: u32 = u32::from_be_bytes(*b"CNTL");
    const ICON: u32 = u32::from_be_bytes(*b"ICON");
    const PICT: u32 = u32::from_be_bytes(*b"PICT");
    let mut total = ROOM_DIALOG + extra;
    // What is loaded: the templates, the item list, and each CDEF once
    // (`cdefs`: a bit for each of IDs 0 to 63; procID 1008, the popup menu,
    // is CDEF 63).
    let mut cdefs = 0u64;
    let mut load = |total: &mut usize, res_type: u32, id: i16| -> bool {
        if res_type == CDEF && (0..64).contains(&id) {
            if cdefs & 1 << id != 0 {
                return true;
            }
            cdefs |= 1 << id;
        }
        match resource_room(res_type, id) {
            Some(more) => {
                *total += more;
                true
            }
            None => false,
        }
    };
    for &(res_type, id) in first {
        if !load(&mut total, res_type, id) {
            return false;
        }
    }
    if !load(&mut total, DITL, ditl_id) {
        return false;
    }
    let handle = unsafe { mac_toolbox_sys::GetResource(DITL, ditl_id) };
    if handle.is_null() {
        return false;
    }
    // Read item by item, through the master pointer each time: looking up
    // a CNTL template can move (or purge) the item list.
    let (mut at, mut item, mut items, mut editable, mut purgeable_icons) = (2usize, 0usize, 1usize, false, 0usize);
    while item < items {
        let (size, bytes) = unsafe { (mac_toolbox_sys::GetHandleSize(handle).max(0) as usize, *handle as *const u8) };
        if bytes.is_null() {
            return false;
        }
        if item == 0 {
            if size < 2 {
                break;
            }
            total += size;
            items = unsafe { i16::from_be_bytes([*bytes, *bytes.add(1)]) }.max(-1) as usize + 1;
        }
        if at + 14 > size {
            break;
        }
        let (kind, len) = unsafe { (*bytes.add(at + 12) & 0x7F, *bytes.add(at + 13) as usize) };
        // The resource ID of a control, icon or picture item.
        let id = if len >= 2 && at + 16 <= size { unsafe { i16::from_be_bytes([*bytes.add(at + 14), *bytes.add(at + 15)]) } } else { 0 };
        let fine = match kind {
            4..=6 => {
                total += ROOM_CONTROL_RECORD + len;
                load(&mut total, CDEF, 0)
            }
            7 if len >= 2 => {
                load(&mut total, CNTL, id)
                    && match template_field(CNTL, id, 16, 22) {
                        Some((proc_id, title_len)) => {
                            total += ROOM_CONTROL_RECORD + title_len;
                            load(&mut total, CDEF, proc_id >> 4)
                        }
                        None => true,
                    }
            }
            8 | 16 => {
                // The item's text, in a handle of its own.
                total += len + 12;
                editable |= kind == 16;
                true
            }
            // A purgeable icon is loaded when the dialog is made and when it
            // is drawn, and may be purged in between (and to load the next
            // one): it needs room for the largest one, not for all of them.
            32 if len >= 2 && resource_purgeable(ICON, id) => match resource_room(ICON, id) {
                Some(more) => {
                    purgeable_icons = purgeable_icons.max(more);
                    true
                }
                None => false,
            },
            32 if len >= 2 => load(&mut total, ICON, id),
            64 if len >= 2 => load(&mut total, PICT, id),
            _ => true,
        };
        if !fine {
            return false;
        }
        at += 14 + len + (len & 1);
        item += 1;
    }
    if editable {
        total += ROOM_TEXT_EDIT;
    }
    total += purgeable_icons;
    fits(total.saturating_add(master_room(8 + 2 * items)))
}

/// Bytes for a Standard File dialog besides what [`has_room_for_items`]
/// counts for its `DLOG` and the package: the package's own blocks, and a
/// margin. See [`has_room_for_standard_file`].
///
/// Measured in Snow (2026-12-19), `SFGetFile` made after a purge with the
/// largest free block (and nearly all the free memory) at each size, in
/// 512-byte steps, with no check: the smallest size it was made at without
/// taking the memory reserve, and the next step, where it took it: 6,144
/// and 5,632 bytes on the 64K ROM with System 1.1 (6,656 and 6,144 with 30
/// more files on the volume), 5,120 and 4,608 on the 128K ROM with 1.1,
/// 10,752 and 10,240 with 3.2 (HFS), 9,216 and 8,704 on the Plus with 3.0;
/// `SFPutFile` 5,120 and 4,608 on the 64K ROM with 1.1, 10,240 and 9,728
/// with 3.2. Below the reserve's help, system error 25, 10, 3 or 20. With
/// the check (this, 32 bytes a file, and what it counts) the same descent
/// shows the open dialog down to 9,216 and refuses it from 8,704 with
/// Systems 1.1 and 2.0 on all three machines, 12,800 and 12,288 with 3.0
/// and 3.2 (the save dialog: 512 bytes more), never taking the reserve.
pub const ROOM_STANDARD_FILE: usize = 1536;
/// Bytes for each file of the volume in a Standard File dialog's list (30
/// more files took less than 512 bytes more).
pub const ROOM_STANDARD_FILE_NAME: usize = 32;

/// Room for a Standard File dialog (`SFGetFile` with `save` false,
/// `SFPutFile` with true) listing up to `files` files: the Standard File
/// package (`PACK` 3; loading it is not checked either: with the heap full,
/// system error 20 on the 128K ROM, 10 on the 64K ROM, seen in Snow
/// 2026-12-19), its dialog (`DLOG` -4000 or -3999, as
/// [`has_room_for_items`]), the scroll bar of the list (`CDEF` 1 and
/// [`ROOM_CONTROL_RECORD`]), [`ROOM_STANDARD_FILE`] and
/// [`ROOM_STANDARD_FILE_NAME`] for each file. Where the `DLOG` is not in
/// the System (a later System's own dialogs), the package and a fixed
/// estimate.
#[inline]
pub fn has_room_for_standard_file(save: bool, files: usize) -> bool {
    const DLOG: u32 = u32::from_be_bytes(*b"DLOG");
    const PACK: u32 = u32::from_be_bytes(*b"PACK");
    let dlog_id = if save { -3999 } else { -4000 };
    checked(|| {
        let extra = ROOM_STANDARD_FILE + ROOM_CONTROL_RECORD + files.min(512) * ROOM_STANDARD_FILE_NAME;
        match (template_field(DLOG, dlog_id, 8, 20), template_field(DLOG, dlog_id, 18, 0)) {
            (Some((proc_id, title_len)), Some((ditl_id, _))) => {
                let window = extra + title_len + window_room(proc_id) - ROOM_WINDOW;
                items_room(ditl_id, window, &[(PACK, 3), (DLOG, dlog_id), (WDEF, proc_id >> 4), (CDEF, 1)])
            }
            _ => match resource_room(PACK, 3) {
                Some(package) => fits(extra + package + ROOM_DIALOG + ROOM_WINDOW + 4096),
                None => false,
            },
        }
    })
}

/// Runs a room check: the reserve in place (taken back now if it can be,
/// purging what is purgeable), then `check`, guarded (the reserve is not
/// counted, and its loads and trial blocks do not take it).
#[inline]
fn checked(check: impl FnOnce() -> bool) -> bool {
    crate::main_thread::assert_main("mem::has_room_for");
    restore_reserve_with(true) && guarded(check)
}

// The memory reserve and the grow-zone function.
mod reserve;
pub use reserve::{
    __before_dispose, __install_reserve, __unguard, guarded, low_space, program_alloc, reserve_given_up, reserve_intact, reserve_size,
    restore_reserve, restore_reserve_with, set_reserve_size, RESERVE_DEFAULT,
};

/// The size in bytes of the largest free block the heap would have after a
/// compaction (`MaxBlock`), found without moving or purging anything, unlike
/// [`max_mem`]. Much less than [`free_mem`] means that the heap is
/// fragmented. A heap that can still grow ([`heap_growth_room`]) may give a
/// larger block than this. `None` on the 64K ROM, which has no such call.
#[inline]
pub fn max_block() -> Option<usize> {
    crate::main_thread::assert_main("mem::max_block");
    const MAX_BLOCK: u16 = 0xA061;
    if !crate::compat::trap_available(MAX_BLOCK) {
        return None;
    }
    Some(unsafe { mac_toolbox_sys::MaxBlock() }.max(0) as usize)
}
