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
    let mut final_ticks: mac_toolbox_sys::c_ulong = 0;
    unsafe { mac_toolbox_sys::Delay(ticks as mac_toolbox_sys::c_ulong, &mut final_ticks) }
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
    unsafe { mac_toolbox_sys::TickCount() as u32 }
}
