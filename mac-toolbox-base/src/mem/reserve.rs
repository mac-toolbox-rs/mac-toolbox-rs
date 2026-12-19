//! The memory reserve and the grow-zone function (68k without std).
//!
//! What Apple documents for low memory (Inside Macintosh: Memory, "Low-
//! Memory Conditions"; MacApp's reserve): keep a block in the heap that the
//! program does not use, and install a grow-zone function (`SetGrowZone`,
//! there from the 64K ROM on) that gives the block up when the Memory
//! Manager cannot satisfy a request any other way (it has compacted the heap
//! and purged every purgeable block). The Toolbox's own constructors,
//! disposers and drawing do not check their allocations (on the 64K ROM a
//! failed one is system error 25, or an endless retry: the Control Manager
//! loads a `CDEF` until it gets it); with the reserve such an allocation
//! succeeds. The framework's checks (`has_room_for_*`) then say yes only
//! while the reserve is intact, with a rough estimate on top, and the
//! reserve is taken back when memory allows: at the next check (purging what
//! is purgeable), before a window, dialog or control is disposed, and at
//! each event (`get_next_event`, `wait_next_event`, the gui's loop; without
//! purging).
//!
//! The program's own allocations (handles, `HVec`, strings, maps,
//! `MacAllocator`) never take the reserve: they fail first, as they did
//! before it existed ([`guarded`]). Only the Toolbox gets it.
//!
//! Installed by `#[mac_main]`'s entry point. Not with std (the C library owns
//! start-up and the heap), not on A/UX, not on PowerPC: there every function
//! here does nothing ([`reserve_intact`] is true).

#[cfg(all(target_arch = "m68k", not(target_os = "aux"), not(feature = "std")))]
use mac_toolbox_sys as sys;

/// Whether this build has the reserve.
const ACTIVE: bool = cfg!(all(target_arch = "m68k", not(target_os = "aux"), not(feature = "std")));

/// Bytes of the reserve, on every ROM ([`set_reserve_size`] changes it).
/// Measured in Snow (2026-12-18), the most an unchecked Toolbox call needed
/// with the heap otherwise full to its last byte: closing a window whose
/// scroll bar's `CDEF` 1 (1,268 bytes) had been purged, 1,281 to 1,536 bytes
/// on the 64K and the 128K ROM; disposing of a dialog of 38 controls with
/// both CDEFs purged, the same (the 128K ROM managed with 1,280); a push
/// button's window, 1,025 to 1,280; the panic alert with no window open
/// before (the 64K ROM loads WDEF 0 for it), 513 to 768 on top of its own
/// 3 KB. 2 KB is the largest of these with 512 bytes to spare.
///
/// Measured again (2026-12-19) with the reserve set smaller and the heap
/// taken to its last byte after a purge, one run each on the 64K ROM with
/// System 1.1 and the 128K ROM with Systems 1.1 and 3.2: closing a window of
/// 20 controls (push buttons, check boxes, radio buttons, scroll bars; both
/// CDEFs purged) failed with 1,280 bytes on all three (system error 10 on
/// the 64K ROM, 3 on the 128K ROM) and passed with 1,536; disposing of a
/// 35-item dialog (10 editable texts, 12 check boxes, a CNTL scroll bar,
/// 6 icons, 6 user items) failed with 768 and passed with 1,024 on the 64K
/// ROM and with System 3.2, and needed 1,025 to 1,280 with System 1.1 on
/// the 128K ROM; the panic alert with six windows open showed with 768. A
/// program whose own definition procedures are larger than CDEF 1 (1,268
/// bytes) sets a larger reserve ([`set_reserve_size`]).
pub const RESERVE_DEFAULT: usize = 2048;

/// The reserve's handle (null: none); its master pointer is nil while the
/// reserve is given up.
static mut RESERVE: usize = 0;
/// Its size.
static mut SIZE: usize = 0;
/// True while the program's own allocation (or a check) runs: the grow-zone
/// function then gives nothing.
static mut GUARD: bool = false;
/// How many times the grow-zone function gave the reserve up.
static mut GIVEN_UP: u32 = 0;

/// The grow-zone function: gives the reserve up (`EmptyHandle`, which keeps
/// its master pointer) unless a guarded allocation is asking, the reserve is
/// already gone, or it is the block being grown (`GZRootHnd`, $328).
#[cfg(all(target_arch = "m68k", not(target_os = "aux"), not(feature = "std")))]
unsafe extern "pascal" fn grow_zone(_needed: sys::Size) -> sys::LONGINT {
    let reserve = RESERVE as sys::Handle;
    if GUARD || reserve.is_null() || (*reserve).is_null() || core::ptr::read_volatile(0x328 as *const usize) == reserve as usize {
        return 0;
    }
    sys::EmptyHandle(reserve);
    GIVEN_UP = GIVEN_UP.wrapping_add(1);
    SIZE as sys::LONGINT
}

/// What the Plus ROM's routine (see [`avoid_plus_rom_make_space_bug`]) does
/// before it calls the grow-zone function, without its `ResrvMem`: while the
/// Memory Manager moves a block (`GZMoveHnd`, $330, set and not the block
/// being grown, `GZRootHnd`) it calls the function only when the zone's
/// flags (byte $16 of its header) have bit 2 set; otherwise it gives
/// nothing. Read from the ROM at $410C6C (Snow's decoder, 2026-12-19).
/// Without this check the reserve could be emptied while it was itself the
/// block being moved (found by reading the ROM, not seen happen).
#[cfg(all(target_arch = "m68k", not(target_os = "aux"), not(feature = "std")))]
unsafe extern "pascal" fn plus_rom_spare(needed: sys::Size) -> sys::LONGINT {
    let moving = core::ptr::read_volatile(0x330 as *const usize);
    let zone = core::ptr::read_volatile(0x2AA as *const usize) & 0x00FF_FFFF;
    if moving != 0 && moving != core::ptr::read_volatile(0x328 as *const usize) && core::ptr::read_volatile((zone + 0x16) as *const u8) & 4 == 0 {
        return 0;
    }
    grow_zone(needed)
}

/// Sets the reserve aside and installs the grow-zone function, once (the
/// application heap must be the current zone, as at start). `#[mac_main]`
/// calls it before the program's `main`.
#[doc(hidden)]
#[inline]
pub fn __install_reserve() {
    #[cfg(all(target_arch = "m68k", not(target_os = "aux"), not(feature = "std")))]
    unsafe {
        if RESERVE != 0 {
            return;
        }
        let size = RESERVE_DEFAULT;
        let handle = sys::NewHandle(size as sys::Size);
        if handle.is_null() {
            return;
        }
        RESERVE = handle as usize;
        SIZE = size;
        let upp = sys::NewGrowZoneUPP(Some(grow_zone));
        sys::SetGrowZone(upp);
        avoid_plus_rom_make_space_bug(sys::NewGrowZoneUPP(Some(plus_rom_spare)) as usize);
    }
}

/// The Macintosh Plus ROM's Memory Manager (the 128K ROM, version $75, also
/// in the 512Ke) started from System 1.1 or 2.0, which predate it and do not
/// patch it, corrupts the heap when an allocation fails with the heap
/// nearly full: the ROM routine a zone calls when an allocation fails (its
/// header's `sparePtr`, $2C; the ROM's own at $410C6C) calls `ResrvMem`
/// before the grow-zone function, and `ResrvMem`'s search for room moves a
/// block out of the way with an allocation that may compact the heap under
/// it; it then goes on from the block's old address. Seen in Snow
/// (2026-12-19, the round 3 review's 35-item dialog descent, `x_mixc`, on
/// the 512Ke with Systems 1.1 and 2.0): an address error (system error 2)
/// at $410B8C, reading a block header at an odd address inside a free
/// block, with the instruction history showing the compaction that moved
/// the block (handle at $DB3C) from $76072 to $7600E during the move; before
/// the reserve existed, a hang in the same descent. System 3.x replaces the
/// application zone's routine with one of its own (in RAM) and patches the
/// Memory Manager's traps; there the same program passes. Here the
/// application zone's routine is replaced by the grow-zone function
/// (the same Pascal function of one `Size`, which the ROM calls with every
/// register saved), so a failed allocation goes straight to the reserve,
/// without the `ResrvMem` that walks into the bug ([`plus_rom_spare`], which
/// keeps the routine's other checks). Only when the zone's routine is still
/// the ROM's (System 3.x's is left alone).
#[cfg(all(target_arch = "m68k", not(target_os = "aux"), not(feature = "std")))]
#[inline]
unsafe fn avoid_plus_rom_make_space_bug(grow_zone: usize) {
    if crate::compat::is_64k_rom() {
        return;
    }
    let rom = core::ptr::read_volatile(0x2AE as *const usize) & 0x00FF_FFFF;
    let version = core::ptr::read_volatile((rom + 8) as *const u16);
    let zone = core::ptr::read_volatile(0x2AA as *const usize) & 0x00FF_FFFF;
    if version != 0x0075 || zone == 0 {
        return;
    }
    let spare = (zone + 0x2C) as *mut usize;
    let routine = core::ptr::read_volatile(spare) & 0x00FF_FFFF;
    if routine >= rom && routine < rom + 0x2_0000 {
        core::ptr::write_volatile(spare, grow_zone);
    }
}

/// True when the reserve is in place (or this build has none).
#[inline]
pub fn reserve_intact() -> bool {
    // Safety: main thread; a read of the reserve's master pointer.
    unsafe { !ACTIVE || RESERVE == 0 || !(*(RESERVE as *const *const u8)).is_null() }
}

/// Makes the reserve `bytes` long (at least 256), for a program whose
/// Toolbox work needs more than [`RESERVE_DEFAULT`] (its own definition
/// procedures, big pictures) or that wants it smaller. The block is resized now if it
/// is in place (`SetHandleSize`, not taking the reserve itself); false when
/// that fails (the size is then unchanged) or the build has no reserve.
#[inline]
pub fn set_reserve_size(bytes: usize) -> bool {
    crate::main_thread::assert_main("mem::set_reserve_size");
    let _ = bytes;
    #[cfg(all(target_arch = "m68k", not(target_os = "aux"), not(feature = "std")))]
    unsafe {
        let bytes = bytes.max(256);
        let reserve = RESERVE as sys::Handle;
        if reserve.is_null() {
            return false;
        }
        if !(*reserve).is_null() {
            guarded(|| sys::SetHandleSize(reserve, bytes as sys::Size));
            if sys::MemError() != 0 {
                return false;
            }
        }
        SIZE = bytes;
        return true;
    }
    #[allow(unreachable_code)]
    false
}

/// The reserve's size in bytes (0: none).
#[inline]
pub fn reserve_size() -> usize {
    unsafe { SIZE }
}

/// How many times the Toolbox has needed the reserve (the grow-zone function
/// gave it up) since the program started.
#[inline]
pub fn reserve_given_up() -> u32 {
    unsafe { GIVEN_UP }
}

/// Takes the reserve back if it was given up: `ReallocHandle`, guarded. With
/// `purge` the Memory Manager may purge purgeable blocks for it (before new
/// Toolbox work); without, it is tried only when the heap has the bytes free
/// already (at an event, before disposing). True when the reserve is in
/// place after it.
#[inline]
pub fn restore_reserve_with(purge: bool) -> bool {
    let _ = purge;
    if reserve_intact() {
        return true;
    }
    #[cfg(all(target_arch = "m68k", not(target_os = "aux"), not(feature = "std")))]
    unsafe {
        let reserve = RESERVE as sys::Handle;
        if !purge && (sys::FreeMem().max(0) as usize) < SIZE + 64 {
            return false;
        }
        guarded(|| sys::ReallocateHandle(reserve, SIZE as sys::Size));
    }
    reserve_intact()
}

/// Takes the reserve back if it was given up and the heap has the room free
/// now (no purging). The framework's event calls do this; a program with an
/// event loop of its own may call it once a pass.
#[inline]
pub fn restore_reserve() -> bool {
    restore_reserve_with(false)
}

/// Runs `f` (the program's own allocation, or a check) so that the grow-zone
/// function gives it nothing: the reserve is for the Toolbox.
#[doc(hidden)]
#[inline(always)]
pub fn guarded<R>(f: impl FnOnce() -> R) -> R {
    if !ACTIVE {
        return f();
    }
    // Safety: main thread (every allocation is).
    unsafe {
        let old = GUARD;
        GUARD = true;
        let result = f();
        GUARD = old;
        result
    }
}

/// Before the Toolbox disposes of something (it allocates while it does:
/// regions, a definition procedure loaded again): the reserve back if the heap
/// has the room free.
#[doc(hidden)]
#[inline]
pub fn __before_dispose() {
    if ACTIVE {
        let _ = restore_reserve_with(false);
    }
}

/// True in the low-space state: the reserve is gone (the Toolbox needed it)
/// and cannot be taken back now, even by purging what is purgeable. Every
/// allocation the program asks for is refused while this is so (see
/// [`program_alloc`]); the program should give memory back (close a
/// window, drop handles) until it is false again. Tries to take the
/// reserve back first. Always false where the build has no reserve.
#[inline]
pub fn low_space() -> bool {
    !restore_reserve_with(true)
}

/// Runs `f`, an allocation the program asks for: a block of its own
/// (`RawHandle`, `MacAllocator`), or a Toolbox call that loads or makes
/// something for it and fails cleanly when the heap is full (`GetResource`,
/// `LoadResource`, `GetMenu`, `GetIcon`, ...). In the low-space state
/// ([`low_space`]: the reserve gone and not to be had back even by purging)
/// it is refused: `refused` is returned and `f` does not run. Otherwise `f`
/// runs guarded (the grow-zone function gives it nothing), so it can never
/// take the reserve, nor the space an emptied reserve left: the reserve is
/// taken back before any of the program's allocations. This is Apple's and
/// MacApp's rule: the reserve is only for the Toolbox's own work that the
/// program cannot refuse (closing, disposing, drawing, the panic alert).
#[inline(always)]
pub fn program_alloc<R>(refused: R, f: impl FnOnce() -> R) -> R {
    if !ACTIVE {
        return f();
    }
    if !restore_reserve_with(true) {
        return refused;
    }
    guarded(f)
}

/// For the panic alert: lets the Toolbox have the reserve whatever was
/// running (the panic may come from inside a guarded call).
#[doc(hidden)]
#[inline]
pub fn __unguard() {
    if ACTIVE {
        unsafe { GUARD = false };
    }
}
