const MAX_EXIT_HOOKS: usize = 4;
static mut EXIT_HOOKS: [Option<fn()>; MAX_EXIT_HOOKS] = [None; MAX_EXIT_HOOKS];

/// Have `hook` run once when the program ends through [`exit_to_shell`]:
/// when `main` returns, on `Command::Quit`, and after a panic.
///
/// It is for what the system does not take back by itself when a program
/// ends and that then harms the whole Mac: an open MacTCP stream keeps
/// writing into the program's memory, and Open Transport has to be closed.
/// The networking code registers its own hooks; a program rarely needs to.
/// There is room for four; registering one twice has no effect.
pub fn at_exit(hook: fn()) {
    // Safety: Classic Mac OS programs have one thread.
    unsafe {
        let hooks = &mut *(&raw mut EXIT_HOOKS);
        if hooks.iter().flatten().any(|h| core::ptr::fn_addr_eq(*h, hook)) {
            return;
        }
        if let Some(free) = hooks.iter_mut().find(|h| h.is_none()) {
            *free = Some(hook);
        }
    }
}

/// Called first thing in the program by `#[mac_main]`.
///
/// On A/UX it makes the UNIX process ready for Toolbox calls (see
/// `sys::aux_enter_mac_environment`); elsewhere there is nothing to do.
#[inline(always)]
pub fn enter() {
    #[cfg(target_os = "aux")]
    unsafe {
        mac_toolbox_sys::aux_enter_mac_environment()
    }
}

/// Terminate the application and return to the Finder.
///
/// This function never returns. It first runs the hooks of [`at_exit`], the
/// last registered first. With the feature `std` it then calls
/// `std::process::exit(0)`, which leaves through the C library.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::exit_to_shell;
/// exit_to_shell(); // Never returns
/// ```
#[allow(unreachable_code)]
pub fn exit_to_shell() -> ! {
    unsafe {
        let hooks = &mut *(&raw mut EXIT_HOOKS);
        for hook in hooks.iter_mut().rev() {
            // Taken first, so that a hook that ends up here again does not loop.
            if let Some(hook) = hook.take() {
                hook();
            }
        }
        mac_toolbox_sys::run_exit_functions();
        // With std the C library ends the program: `exit` flushes std's and
        // the C library's buffers, runs what was registered with `atexit`
        // and closes the console, whose window then does not wait for a key.
        #[cfg(all(feature = "std", not(target_os = "aux")))]
        {
            crate::console::ending_cleanly();
            std::process::exit(0)
        }
        // A/UX: the program is a UNIX process. `exit` in its start-up code
        // leaves the Macintosh environment and then the process. (With std
        // that is the same `exit`, through std, which flushes its buffers.)
        #[cfg(all(target_os = "aux", feature = "std"))]
        std::process::exit(0);
        #[cfg(all(target_os = "aux", not(feature = "std")))]
        {
            unsafe extern "C" {
                fn exit(status: i32);
            }
            exit(0)
        }
        #[cfg(not(any(target_os = "aux", feature = "std")))]
        mac_toolbox_sys::ExitToShell()
    }
    // ExitToShell is declared as returning () in the bindings,
    // but it actually never returns. Loop to satisfy the ! return type.
    #[allow(clippy::empty_loop)]
    loop {}
}
