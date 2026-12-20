/// Play the system alert sound.
///
/// # Arguments
///
/// * `duration` - Duration in ticks (1/60th of a second). Typical values are 1-30.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::beep;
/// sys_beep(30); // Beep for half a second
/// ```
#[inline(always)]
pub fn sys_beep(duration: i16) {
    crate::main_thread::assert_main("sound::sys_beep");
    unsafe { mac_toolbox_sys::SysBeep(duration) }
}
