//! What the running system has, for code that also runs on old 68k Macs.
//!
//! A PowerPC Mac always has Color QuickDraw and `WaitNextEvent`. A 68k program
//! may be running on a Macintosh Plus with System 3, which has neither, so on
//! 68k these functions look, and the window and event calls in this crate fall
//! back to the calls every Mac has.

use crate::sys;

/// Low-memory global `ROM85`: the version of the ROM's Toolbox.
#[cfg(target_arch = "m68k")]
const ROM85: *const u16 = 0x28E as *const u16;

/// True when the Mac has Color QuickDraw (a Macintosh II or later).
#[inline]
pub fn has_color_quickdraw() -> bool {
    crate::main_thread::assert_main("compat::has_color_quickdraw");
    #[cfg(target_arch = "m68k")]
    {
        // Bit 14 of ROM85 is clear when Color QuickDraw is in the ROM.
        unsafe { *ROM85 & 0x4000 == 0 }
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        true
    }
}

/// True when the system has `WaitNextEvent` (System 6 with MultiFinder, and System 7 on).
#[inline]
pub fn has_wait_next_event() -> bool {
    crate::main_thread::assert_main("compat::has_wait_next_event");
    #[cfg(target_arch = "m68k")]
    {
        const WAIT_NEXT_EVENT: u16 = 0xA860;
        const UNIMPLEMENTED: u16 = 0xA89F;
        unsafe {
            // The 64K ROM (bit 15 set) has no way to ask, and no WaitNextEvent.
            if *ROM85 & 0x8000 != 0 {
                return false;
            }
            // Two trap addresses, compared as numbers.
            let address = |trap| core::mem::transmute::<sys::ProcPtr, usize>(sys::GetToolTrapAddress(trap));
            address(WAIT_NEXT_EVENT) != address(UNIMPLEMENTED)
        }
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        true
    }
}

/// `NewCWindow` where there is Color QuickDraw, `NewWindow` elsewhere; null
/// when the heap has no room for a window ([`crate::mem::has_room`]).
///
/// # Safety
///
/// As for the Toolbox call: the pointers must be valid.
#[allow(clippy::too_many_arguments)]
#[inline]
pub unsafe fn new_cwindow(
    storage: *mut core::ffi::c_void,
    bounds: *const sys::Rect,
    title: sys::ConstStringPtr,
    visible: sys::Boolean,
    proc_id: i16,
    behind: sys::WindowPtr,
    go_away: sys::Boolean,
    ref_con: i32,
) -> sys::WindowPtr {
    if !crate::mem::has_room_for_window(proc_id, if title.is_null() { 0 } else { *title as usize }) {
        return core::ptr::null_mut();
    }
    if has_color_quickdraw() {
        sys::NewCWindow(storage, bounds, title, visible, proc_id, behind, go_away, ref_con)
    } else {
        sys::NewWindow(storage, bounds, title, visible, proc_id, behind, go_away, ref_con)
    }
}

/// `GetNewCWindow` where there is Color QuickDraw, `GetNewWindow` elsewhere;
/// null when the heap has no room for a window.
///
/// # Safety
///
/// As for the Toolbox call.
#[inline]
pub unsafe fn get_new_cwindow(
    id: i16,
    storage: *mut core::ffi::c_void,
    behind: sys::WindowPtr,
) -> sys::WindowPtr {
    if !crate::mem::has_room_for_window_resource(id) {
        return core::ptr::null_mut();
    }
    if has_color_quickdraw() {
        sys::GetNewCWindow(id, storage, behind)
    } else {
        sys::GetNewWindow(id, storage, behind)
    }
}

/// True when the system has real temporary memory that it tracks (Gestalt
/// `'os  '` with `gestaltTempMemSupport`, `gestaltRealTempMemory` and
/// `gestaltTempStrongMem`: System 7 and later), so that `TempNewHandle`
/// gives an ordinary handle and the Process Manager releases what a program
/// still holds when it quits. False on systems without Gestalt (before
/// System 6.0.4: a Macintosh Plus with System 3) and with MultiFinder's older
/// temporary memory. [`crate::handle::RawHandle::try_new_large`] uses it.
#[inline]
pub fn has_temp_memory() -> bool {
    crate::main_thread::assert_main("compat::has_temp_memory");
    const OS_ATTR: u32 = u32::from_be_bytes(*b"os  ");
    /// gestaltTempMemSupport (4), gestaltRealTempMemory (5), gestaltTempStrongMem (6).
    const NEEDED: i32 = (1 << 4) | (1 << 5) | (1 << 6);
    #[cfg(target_arch = "m68k")]
    {
        const GESTALT: u16 = 0xA1AD;
        const UNIMPLEMENTED: u16 = 0xA89F;
        unsafe {
            // The 64K ROM (bit 15 set) has no way to ask, and no Gestalt.
            if *ROM85 & 0x8000 != 0 {
                return false;
            }
            let gestalt = core::mem::transmute::<sys::ProcPtr, usize>(sys::GetOSTrapAddress(GESTALT));
            let unimplemented = core::mem::transmute::<sys::ProcPtr, usize>(sys::GetToolTrapAddress(UNIMPLEMENTED));
            if gestalt == unimplemented {
                return false;
            }
        }
    }
    let mut response: i32 = 0;
    let err = unsafe { sys::Gestalt(OS_ATTR, &mut response) };
    err == 0 && response & NEEDED == NEEDED
}

// ============================================================================
// The Macintosh 128K and 512K (64K ROM) and the systems before System 6
// ============================================================================
//
// What the 64K ROM lacks is not a clean failure: OS and Toolbox traps share
// one 512-entry dispatch table there, so a trap the ROM does not have often
// runs some other routine (MoveHHi, A064, lands on a Toolbox entry). Every
// call of this crate and the crates above that the 64K ROM or an early
// System lacks goes through a check below, and falls back to what the old
// machine can do (see each caller). All of it is `#[inline]` and reads low
// memory first, so a program pays for a check only where it calls one.

/// True on the 64K ROM of the Macintosh 128K and 512K (low-memory `ROM85`
/// is $FFFF there): no HFS, no `MoveHHi`/`HGetState`/`HSetState`, no
/// `Get1Resource` family, no `Draw1Control`, no `TEAutoView`, no
/// `GetOSTrapAddress`/`GetToolTrapAddress`. False on every other Mac.
#[inline]
pub fn is_64k_rom() -> bool {
    #[cfg(target_arch = "m68k")]
    {
        unsafe { core::ptr::read_volatile(ROM85) & 0x8000 != 0 }
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        false
    }
}

/// True when the trap `trap` (an A-line word such as `0xA090` for
/// `SysEnvirons`) is implemented on this Mac. Always true on PowerPC.
///
/// Right on every 68k ROM from the 64K ROM on (the SDK's `TrapAvailable`,
/// in Rust): on the 64K ROM it looks in the one shared table; above
/// `0xA9FF` it needs the 1024-entry Toolbox table (a Mac II, or System 7);
/// for Toolbox traps `0xA800` to `0xA84F` before System 6, whose unused
/// entries hold copies of OS entries rather than `_Unimplemented`, it also
/// requires the entry to differ from the OS entry of the same number.
#[inline]
pub fn trap_available(trap: u16) -> bool {
    crate::main_thread::assert_main("compat::trap_available");
    #[cfg(target_arch = "m68k")]
    unsafe {
        let address = |p: sys::ProcPtr| core::mem::transmute::<sys::ProcPtr, usize>(p);
        let toolbox = trap & 0x0800 != 0;
        if is_64k_rom() {
            let index = if toolbox { trap & 0x1FF } else { trap & 0xFF };
            if if toolbox { index < 0x50 || trap & 0x200 != 0 } else { index >= 0x50 } { // $200: not in 512 entries
                return false;
            }
            return address(sys::GetTrapAddress(index)) != address(sys::GetTrapAddress(0x9F));
        }
        let unimplemented = address(sys::GetToolTrapAddress(0xA89F));
        if !toolbox {
            return address(sys::GetOSTrapAddress(0xA000 | (trap & 0xFF))) != unimplemented;
        }
        let index = trap & 0x3FF;
        // A 512-entry Toolbox table: _InitGraf (A86E) and AA6E are one entry.
        if index >= 0x200
            && address(sys::GetToolTrapAddress(0xA86E)) == address(sys::GetToolTrapAddress(0xAA6E))
        {
            return false;
        }
        let entry = address(sys::GetToolTrapAddress(0xA800 | index));
        if index < 0x50 && core::ptr::read_volatile(0x15A as *const i16) < 0x0600 {
            // SysVersion before 6.0 (0 on System 3): the entries the Plus
            // and Mac II ROMs really use (the SDK's measurement), and not
            // a copy of the OS entry of the same number.
            const PLUS: [u8; 10] = [0x00, 0xFF, 0xFF, 0xC9, 0xC3, 0x9F, 0xDF, 0xFF, 0xFF, 0xF7];
            const MAC_II: [u8; 10] = [0x7F, 0xFF, 0xFF, 0xC9, 0xC3, 0x9F, 0xDF, 0xFF, 0xFF, 0xFF];
            let real = if core::ptr::read_volatile(ROM85) & 0x4000 != 0 { PLUS } else { MAC_II };
            if real[(index >> 3) as usize] & (0x80 >> (index & 7)) == 0 {
                return false;
            }
            if entry == address(sys::GetOSTrapAddress(0xA000 | index)) {
                return false;
            }
        }
        entry != unimplemented
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        let _ = trap;
        true
    }
}

/// True when the File Manager knows HFS (the 128K ROM and later, or the
/// Hard Disk 20 file in the System of a 512K): low-memory `FSFCBLen` is
/// positive. False on a Macintosh 128K or 512K with only MFS. Every file
/// call of this crate works either way (the flat MFS calls); HFS only adds
/// folders.
#[inline]
pub fn has_hfs() -> bool {
    #[cfg(target_arch = "m68k")]
    {
        unsafe { core::ptr::read_volatile(0x3F6 as *const i16) > 0 }
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        true
    }
}

/// True when `HGetState` and `HSetState` (A069, A06A) can be called: not on
/// the 64K ROM, and not on a 128K ROM Mac (a 512Ke or a Plus) started from
/// System 1 or 2, whose System file leaves those two entries of the trap
/// table at `_Unimplemented` (seen in Snow: system error 12 at `HGetState`).
/// Asked once per run; the answer is kept.
#[cfg(target_arch = "m68k")]
#[inline]
fn has_handle_state() -> bool {
    use core::sync::atomic::{AtomicU8, Ordering::Relaxed};
    // 0: not asked yet, 1: there, 2: not there.
    static HANDLE_STATE: AtomicU8 = AtomicU8::new(0);
    match HANDLE_STATE.load(Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let there = !is_64k_rom() && trap_available(0xA069) && trap_available(0xA06A);
            HANDLE_STATE.store(if there { 1 } else { 2 }, Relaxed);
            there
        }
    }
}

/// `HGetState`; where it is missing (the 64K ROM, and System 1 and 2 on a
/// 128K ROM: see [`has_handle_state`]), the flags byte of the master
/// pointer (24-bit Memory Manager: bit 7 locked, 6 purgeable, 5 resource),
/// which is what `HGetState` returns.
///
/// # Safety
///
/// `h` must be a valid handle.
#[inline]
pub unsafe fn h_get_state(h: sys::Handle) -> i8 {
    #[cfg(target_arch = "m68k")]
    if !has_handle_state() {
        return core::ptr::read_volatile(h as *const i8) & (0xE0u8 as i8);
    }
    sys::HGetState(h)
}

/// `HSetState`; where it is missing (see [`h_get_state`]) it writes the
/// flags byte of the master pointer.
///
/// # Safety
///
/// `h` must be a valid handle that is not purged.
#[inline]
pub unsafe fn h_set_state(h: sys::Handle, state: i8) {
    #[cfg(target_arch = "m68k")]
    if !has_handle_state() {
        let flags = h as *mut u8;
        let kept = core::ptr::read_volatile(flags) & 0x1F;
        core::ptr::write_volatile(flags, kept | (state as u8 & 0xE0));
        return;
    }
    sys::HSetState(h, state)
}

/// `MoveHHi`; nothing on the 64K ROM, which lacks it (the block stays
/// where it is: locking it there is still correct, only the heap may
/// fragment more).
///
/// # Safety
///
/// `h` must be a valid handle.
#[inline]
pub unsafe fn move_hhi(h: sys::Handle) {
    #[cfg(target_arch = "m68k")]
    if is_64k_rom() {
        return;
    }
    // Guarded: moving the block may need room, never the reserve's.
    crate::mem::guarded(|| sys::MoveHHi(h));
}

/// `HLockHi` (`MoveHHi`, then `HLock`), with [`move_hhi`]'s fall-back.
///
/// # Safety
///
/// `h` must be a valid handle.
#[inline]
pub unsafe fn h_lock_hi(h: sys::Handle) {
    move_hhi(h);
    sys::HLock(h);
}

/// True when styled TextEdit is there (`TEStyleNew` and `TEDispatch`,
/// A83E and A83D: System 4.1 and later, and the Mac II ROM). Without it a
/// program has plain TextEdit, and the framework's style calls do nothing.
#[inline]
pub fn has_styled_text() -> bool {
    !is_64k_rom() && trap_available(0xA83D)
}

/// Puts back only the lock of a handle's `state` (from [`h_get_state`]):
/// unlocks it if it was unlocked then, and leaves every other flag as it is
/// now. For a lock on a handle that the Toolbox shares (a resource's), whose
/// purgeable and resource flags the Toolbox may change while it is locked.
///
/// # Safety
///
/// `h` must be a valid handle.
#[inline]
pub unsafe fn h_restore_lock(h: sys::Handle, state: i8) {
    if state as u8 & 0x80 == 0 {
        sys::HUnlock(h);
    }
}
