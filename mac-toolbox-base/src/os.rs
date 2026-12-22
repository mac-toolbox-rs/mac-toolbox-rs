//! OSUtils and Gestalt support for Classic Mac OS.
//!
//! This module provides safe wrappers for system utility functions.

use crate::sys;

// ============================================================================
// System Environment
// ============================================================================

/// System environment information.
///
/// This structure contains information about the current system configuration,
/// including hardware capabilities and system version.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default)]
pub struct SysEnvRec(sys::SysEnvRec);

impl SysEnvRec {
    /// Check if the system has Color QuickDraw.
    #[inline]
    pub fn has_color_qd(&self) -> bool {
        self.0.hasColorQD != 0
    }

    /// Check if the system has a floating-point unit.
    #[inline]
    pub fn has_fpu(&self) -> bool {
        self.0.hasFPU != 0
    }

    /// Get the system version.
    ///
    /// The version is encoded as a BCD value, e.g., 0x0755 for System 7.5.5.
    #[inline]
    pub fn system_version(&self) -> u16 {
        self.0.systemVersion as u16
    }

    /// Get the machine type.
    #[inline]
    pub fn machine_type(&self) -> i16 {
        self.0.machineType
    }

    /// Get the processor type.
    #[inline]
    pub fn processor(&self) -> i16 {
        self.0.processor
    }

    /// Get the keyboard type.
    #[inline]
    pub fn keyboard_type(&self) -> i16 {
        self.0.keyBoardType
    }
}

/// Get system environment information.
///
/// Returns `Some(SysEnvRec)` on success, `None` on error.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::os::sys_environs;
///
/// if let Some(env) = sys_environs() {
///     if env.has_color_qd() {
///         // Color QuickDraw is available
///     }
/// }
/// ```
#[inline]
pub fn sys_environs() -> Option<SysEnvRec> {
    crate::main_thread::assert_main("os::sys_environs");
    let mut env = sys::SysEnvRec {
        environsVersion: 0,
        machineType: 0,
        systemVersion: 0,
        processor: 0,
        hasFPU: 0,
        hasColorQD: 0,
        keyBoardType: 0,
        atDrvrVersNum: 0,
        sysVRefNum: 0,
    };

    // SysEnvirons (A090) came with System 4.1: the Macintosh 128K and 512K
    // and a 512Ke or Plus with System 3 do not have it (the 64K ROM would
    // run another routine). There the record is filled in from what the
    // ROM tells: machine envMac (-1) on the 64K ROM, env512KE (1) or
    // envMacPlus (2) on the 128K ROM by the memory size; system version 0
    // (unknown), a 68000, no FPU, no Color QuickDraw, the startup volume
    // from low-memory BootDrive.
    if !crate::compat::trap_available(0xA090) {
        #[cfg(target_arch = "m68k")]
        unsafe {
            env.environsVersion = 1;
            env.machineType = if crate::compat::is_64k_rom() {
                -1
            } else if core::ptr::read_volatile(0x108 as *const u32) <= 512 * 1024 {
                1
            } else {
                2
            };
            env.processor = 1;
            env.sysVRefNum = core::ptr::read_volatile(0x210 as *const i16);
            return Some(SysEnvRec(env));
        }
    }
    let err = unsafe { sys::SysEnvirons(1, &mut env) };
    if err == 0 {
        Some(SysEnvRec(env))
    } else {
        None
    }
}

crate::__std_replaces! { "with the feature `std` the date and time is std::time::SystemTime::now() (UTC, any thread)";
/// Get the current date and time as seconds since midnight, January 1, 1904.
///
/// This is the Mac OS epoch, in local time. For programs without std: with
/// the feature `std` it is not public, and a program reads
/// `std::time::SystemTime::now()` (UTC, from any thread).
#[inline]
pub fn get_date_time() -> u32 {
    crate::main_thread::assert_main("os::get_date_time");
    let mut secs: u32 = 0;
    unsafe { sys::GetDateTime(&mut secs) };
    secs
}
}

// ============================================================================
// Timing
// ============================================================================

crate::__std_replaces! { "with the feature `std` use std::thread::sleep(Duration) (any thread; the program's other threads run meanwhile)";
/// Delay execution for a specified number of ticks. For programs without
/// std: with the feature `std` it is not public, and a program calls
/// `std::thread::sleep` (from any thread).
///
/// # Arguments
///
/// * `ticks` - Number of ticks to delay (1 tick = 1/60th of a second).
///
/// # Returns
///
/// The actual number of ticks that elapsed.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::delay;
/// delay(60); // Delay for 1 second
/// ```
#[inline(always)]
pub fn delay(ticks: u32) -> u32 {
    crate::main_thread::assert_main("os::delay");
    let mut final_ticks: i32 = 0;
    unsafe { mac_toolbox_sys::Delay(ticks as i32, &mut final_ticks) }
    final_ticks as u32
}
}

crate::__std_replaces! { "with the feature `std` measure time with std::time::Instant (monotonic, any thread); an event's when() and double_click_time() are ticks and compare with each other";
/// Get the current tick count. For programs without std: with the feature
/// `std` it is not public, and a program measures time with
/// `std::time::Instant` (from any thread). The Toolbox's own tick values
/// stay: an event's `when()`, `double_click_time()` and `caret_time()` are
/// ticks, and compare with each other (two clicks are a double click when
/// their `when()`s are at most `double_click_time()` apart).
///
/// Returns the number of ticks (1/60th of a second) since system startup.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::tick_count;
/// let ticks = tick_count();
/// ```
#[inline(always)]
pub fn tick_count() -> u32 {
    crate::main_thread::assert_main("os::tick_count");
    unsafe { mac_toolbox_sys::TickCount() as u32 }
}
}

// ============================================================================
// Local time: the time zone, and calendar dates (with and without std)
// ============================================================================

// The calendar arithmetic (pure: any thread, and host-tested).
mod date;
pub use date::{DateTime, Location, MAC_EPOCH_TO_UNIX_EPOCH};

/// Where the Mac is and its time zone, read from parameter RAM now
/// (`ReadLocation`): the Map control panel's settings (Date & Time on Mac OS
/// 8 and 9). `None` where the system has no `ReadLocation` (its trap
/// `_ReadXPRam` is not implemented: the 64K ROM of the first Macs). A
/// Macintosh Plus with System 3.0 has it (in Snow: all zeros, UTC, and a
/// `WriteLocation` reads back).
///
/// Main thread only, as other Toolbox calls (with std it panics elsewhere).
/// A program that only wants the offset for dates uses [`gmt_offset`],
/// which works from any thread with std.
#[inline]
pub fn location() -> Option<Location> {
    crate::main_thread::assert_main("os::location");
    #[cfg(target_arch = "m68k")]
    {
        const READ_XPRAM: u16 = 0xA051;
        const UNIMPLEMENTED: u16 = 0xA89F;
        /// Low-memory global `ROM85`: bit 15 set on the 64K ROM.
        const ROM85: *const u16 = 0x28E as *const u16;
        unsafe {
            // The 64K ROM has no way to ask (and no _ReadXPRam).
            if *ROM85 & 0x8000 != 0 {
                return None;
            }
            let address = core::mem::transmute::<sys::ProcPtr, usize>(sys::GetOSTrapAddress(READ_XPRAM));
            let unimplemented = core::mem::transmute::<sys::ProcPtr, usize>(sys::GetToolTrapAddress(UNIMPLEMENTED));
            if address == unimplemented {
                return None;
            }
        }
    }
    let mut loc = sys::MachineLocation::default();
    unsafe { sys::ReadLocation(&mut loc) };
    // A packed record: copy each field out before use.
    let (latitude, longitude, delta) = (loc.latitude, loc.longitude, unsafe { loc.u.gmtDelta });
    Some(Location::from_raw(latitude, longitude, delta))
}

/// Seconds east of UTC, daylight saving included: local time (the Mac's
/// clock) minus UTC. 0 where the system has no `ReadLocation` ([`location`]
/// is `None`).
///
/// With std (classic Mac OS) it is the C library's zone, the one
/// `std::time::SystemTime` was made UTC with: read from parameter RAM once,
/// on the main thread before `main` (the framework's start-up asks the C
/// library for it), and the same for the whole run. So it works from any
/// thread, and [`local_date_time`] of `SystemTime::now()` is the Mac's clock.
/// A change made in the control panel while the program runs shows in
/// [`location`], not here (nor in `SystemTime`).
///
/// Without std (and on A/UX) it is [`location`]'s, read now, on the main
/// thread.
#[inline]
pub fn gmt_offset() -> i32 {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    {
        zone::c_library_offset()
    }
    #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
    {
        crate::main_thread::assert_main("os::gmt_offset");
        location().map_or(0, |l| l.gmt_offset)
    }
}

/// The local calendar reading of a `SystemTime` (UTC): its seconds plus
/// [`gmt_offset`], as a [`DateTime`]. Any thread (classic Mac OS).
/// `local_date_time(SystemTime::now())` is what the Mac's clock says.
///
/// std's `SystemTime` is UTC and std has no local time; without std the
/// clock is local already: `DateTime::from_mac_seconds(get_date_time())`.
#[cfg(feature = "std")]
#[inline]
pub fn local_date_time(time: std::time::SystemTime) -> DateTime {
    let secs = match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(after) => after.as_secs() as i64,
        // Before 1970: round down to the whole second.
        Err(before) => {
            let d = before.duration();
            -(d.as_secs() as i64) - if d.subsec_nanos() > 0 { 1 } else { 0 }
        }
    };
    DateTime::from_unix_seconds(secs + gmt_offset() as i64)
}

/// The C library's time zone (std, classic Mac OS).
#[cfg(all(feature = "std", not(target_os = "aux")))]
mod zone {
    extern "C" {
        /// Seconds east of UTC of the Mac's clock, read once
        /// (clang-retro-mac-sdk `runtime/libc/time.c`).
        fn __mac_gmt_delta() -> core::ffi::c_long;
    }

    /// The C library's offset; its first call reads parameter RAM.
    #[inline]
    pub(crate) fn c_library_offset() -> i32 {
        unsafe { __mac_gmt_delta() as i32 }
    }

    /// Called on the main thread before `main` (`panic_alert`'s
    /// constructor): the C library reads the zone then, and never on
    /// another thread (`ReadLocation` is not one a preemptive task may
    /// make).
    #[inline]
    pub(crate) fn read_at_start() {
        core::hint::black_box(c_library_offset());
    }
}

#[cfg(all(feature = "std", not(target_os = "aux")))]
pub(crate) use zone::read_at_start as read_zone_at_start;

// ============================================================================
// What the system has, and its appearance (at the end: see the crate's note on
// panic locations).
// ============================================================================

/// What the system answers for a Gestalt selector, such as `*b"sysv"` (its
/// version, 0x0921 for 9.2.1) or `*b"qtim"`; `None` for one it does not know,
/// and on a Mac without Gestalt (before System 6.0.4).
#[inline]
pub fn gestalt(selector: [u8; 4]) -> Option<i32> {
    crate::main_thread::assert_main("os::gestalt");
    const GESTALT: u16 = 0xA1AD;
    if !crate::compat::trap_available(GESTALT) {
        return None;
    }
    let mut response = 0;
    let error = unsafe { sys::Gestalt(u32::from_be_bytes(selector), &mut response) };
    if error == 0 { Some(response) } else { None }
}

/// Tell the Appearance Manager that this program is made for it
/// (`RegisterAppearanceClient`), so that its menus, controls and dialogs look
/// like the system's (Platinum) whatever the user has chosen in the Appearance
/// control panel. Call it once, after the managers have been started and
/// before the first window. `false` where there is no Appearance Manager
/// (before Mac OS 8, unless the user installed it), and when it refuses (it
/// is an error to register twice): nothing changes then.
#[inline]
pub fn register_appearance() -> bool {
    /// gestaltAppearanceExists
    const EXISTS: i32 = 1;
    if gestalt(*b"appr").is_none_or(|attributes| attributes & EXISTS == 0) {
        return false;
    }
    appearance::register()
}

mod appearance {
    use crate::sys;

    /// PowerPC: looked up while the program runs. Naming it as an import
    /// would keep a program from starting on a Mac without AppearanceLib.
    #[cfg(target_arch = "powerpc")]
    #[inline]
    pub(super) fn register() -> bool {
        type Call = unsafe extern "C" fn() -> sys::OSStatus;
        let mut connection: sys::ConnectionID = core::ptr::null_mut();
        let mut entry: sys::Ptr = core::ptr::null_mut();
        let mut symbol: sys::Ptr = core::ptr::null_mut();
        let mut class: sys::SymClass = 0;
        let mut message = [0u8; 256];
        unsafe {
            // kPowerPCCFragArch; kLoadCFrag, as nothing else may have loaded it.
            sys::GetSharedLibrary(b"\x0DAppearanceLib".as_ptr(), u32::from_be_bytes(*b"pwpc"), 1,
                &mut connection, &mut entry, message.as_mut_ptr()) == 0
                && sys::FindSymbol(connection, b"\x18RegisterAppearanceClient".as_ptr(), &mut symbol, &mut class) == 0
                && !symbol.is_null()
                // A routine's address is its transition vector, as a function pointer is.
                && core::mem::transmute::<sys::Ptr, Call>(symbol)() == 0
        }
    }

    #[cfg(not(target_arch = "powerpc"))]
    #[inline]
    pub(super) fn register() -> bool {
        unsafe { sys::RegisterAppearanceClient() == 0 }
    }
}
