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

/// `NewCWindow` where there is Color QuickDraw, `NewWindow` elsewhere.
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
    if has_color_quickdraw() {
        sys::NewCWindow(storage, bounds, title, visible, proc_id, behind, go_away, ref_con)
    } else {
        sys::NewWindow(storage, bounds, title, visible, proc_id, behind, go_away, ref_con)
    }
}

/// `GetNewCWindow` where there is Color QuickDraw, `GetNewWindow` elsewhere.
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
