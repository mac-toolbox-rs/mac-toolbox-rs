/// Terminate the application and return to the Finder.
///
/// This function never returns.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::exit_to_shell;
/// exit_to_shell(); // Never returns
/// ```
#[inline(always)]
pub fn exit_to_shell() -> ! {
    unsafe { mac_toolbox_sys::ExitToShell() }
    // ExitToShell is declared as returning () in the bindings,
    // but it actually never returns. Loop to satisfy the ! return type.
    #[allow(clippy::empty_loop)]
    loop {}
}
