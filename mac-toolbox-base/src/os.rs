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

/// Delay execution for a specified number of ticks.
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

/// Get the current tick count.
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
