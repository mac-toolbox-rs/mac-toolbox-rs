const MAX_EXIT_HOOKS: usize = 4;
/// With the asynchronous layer, slot 0 is its own (`aio::shutdown`, see
/// [`at_exit_runtime`]): it never lacks room and runs first (the calls in
/// flight have ended, and the files the layer opened are closed, before the
/// program's own hooks run). Without it there is no such slot, and the code
/// is what it was before the slot.
const RUNTIME_SLOTS: usize = if cfg!(feature = "aio") { 1 } else { 0 };
/// The hooks of [`at_exit`] in `RUNTIME_SLOTS..`.
static mut EXIT_HOOKS: [Option<fn()>; MAX_EXIT_HOOKS + RUNTIME_SLOTS] = [None; MAX_EXIT_HOOKS + RUNTIME_SLOTS];

/// Have `hook` run once when the program ends: through [`exit_to_shell`]
/// (`Command::Quit`, the panic alert, and without std when `main` returns),
/// and with std (feature `std`) also when `main` returns or the program calls
/// `std::process::exit`, on any thread.
///
/// With std, a hook runs on the thread that ends the program: when a worker
/// calls `std::process::exit`, on that worker (seen 2026-12-17 on Mac OS
/// 9.2.1, where it is a preemptive task, and on a Quadra 800, a cooperative
/// thread: `main_thread::is_current()` was false in the hook, which ran
/// once). A hook that calls the Toolbox is then only safe in a program that
/// ends from the main thread.
///
/// It is for what the system does not take back by itself when a program
/// ends and that then harms the whole Mac: an open MacTCP stream keeps
/// writing into the program's memory, and Open Transport has to be closed.
/// The networking code (`net`, without std) registers its own; a program rarely needs to.
/// There is room for four (beside the asynchronous layer's own, which
/// does not count); registering one twice has no effect. The hooks
/// run the last registered first, each once however the program ends.
///
/// With std the C library's `exit` (which std's start-up calls when `main`
/// returns, and `std::process::exit` calls) runs them, as a static
/// destructor of this crate: a `.fini_array` entry on 68k, a `__sterm`
/// function on PowerPC (the SDK's linkers put both in the table that
/// `exit` walks), after the functions registered with C's `atexit`. Not
/// through `atexit` itself: the SDK's C library calls what it registered
/// only since the end of 2026. On A/UX, whose C library has always done so,
/// each new hook registers the runner there. A panic
/// without the panic alert ends through `abort`, which runs no hooks (the
/// targets' default, `panic=abort`). In a program built with `panic=unwind`
/// a panic of the main thread unwinds out of `main` and the program ends
/// through `exit`, so the hooks run; a panic of another thread ends only
/// that thread.
pub fn at_exit(hook: fn()) {
    try_at_exit(hook);
}

/// [`at_exit`], and whether `hook` will run: `false` when there is no room.
/// For what must not be started without its end.
pub(crate) fn try_at_exit(hook: fn()) -> bool {
    crate::main_thread::assert_main("processes::at_exit");
    // Safety: Classic Mac OS programs have one thread.
    unsafe {
        let hooks = &mut (&mut *(&raw mut EXIT_HOOKS))[RUNTIME_SLOTS..];
        if hooks.iter().flatten().any(|h| core::ptr::fn_addr_eq(*h, hook)) {
            return true;
        }
        let Some(free) = hooks.iter_mut().find(|h| h.is_none()) else { return false };
        *free = Some(hook);
        register_runner();
        true
    }
}

/// The asynchronous layer's exit hook (`aio::shutdown`): kept apart from the
/// four of [`at_exit`], so a program that has used those up still ends its
/// asynchronous calls; it runs before them.
#[cfg(feature = "aio")]
pub(crate) fn at_exit_runtime(hook: fn()) {
    crate::main_thread::assert_main("processes::at_exit");
    // Safety: main thread (checked).
    unsafe {
        let hooks = &mut *(&raw mut EXIT_HOOKS);
        if hooks[0].is_none() {
            hooks[0] = Some(hook);
            register_runner();
        }
    }
}

/// Runs the hooks once: the asynchronous layer's first, then those of
/// [`at_exit`], the last registered first. Each is taken before it runs, so
/// a hook that ends up here again does not loop.
fn run_hooks() {
    // SAFETY: the program's end, on the thread that ends it (see
    // `at_exit`); nothing registers a hook meanwhile.
    unsafe {
        let hooks = &mut *(&raw mut EXIT_HOOKS);
        #[cfg(feature = "aio")]
        if let Some(hook) = hooks[0].take() {
            hook();
        }
        for hook in hooks[RUNTIME_SLOTS..].iter_mut().rev() {
            if let Some(hook) = hook.take() {
                hook();
            }
        }
    }
}

/// With std, the first hook makes sure the runner is linked and called.
#[inline(always)]
fn register_runner() {
    // With std: make sure the destructor that runs the hooks is linked (an
    // archive's objects are taken one by one without LTO).
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    keep_exit_destructor();
    #[cfg(all(feature = "std", target_os = "aux"))]
    // SAFETY: the C library's atexit with a function of ours that never unwinds.
    unsafe {
        extern "C" {
            fn atexit(function: extern "C" fn()) -> core::ffi::c_int;
        }
        atexit(run_hooks_at_exit);
    }
}

/// With std: the C library's `exit` calls this (see [`at_exit`]). The hooks
/// that have not run yet run now, the last registered first; after
/// [`exit_to_shell`] none are left.
#[cfg(feature = "std")]
extern "C" fn run_hooks_at_exit() {
    unsafe {
        run_hooks();
        // A/UX: the 68k glue's own `atexit` list (nothing with std on
        // classic Mac OS, where the C library runs that list itself).
        mac_toolbox_sys::run_exit_functions();
    }
    // The handles that workers gave back (dropped `Pinned` values), when the
    // main thread ends the program (`reclaim_returned` does nothing on
    // another thread, which must not call the Memory Manager).
    crate::handle::reclaim_returned();
}

// The destructor (classic Mac OS with std). 68k: `codelink` takes a writable
// `.fini_array` section into the table that `__libc_fini_array` walks (hence
// `static mut`; an immutable static's section is read-only and left out).
#[cfg(all(feature = "std", target_arch = "m68k", not(target_os = "aux")))]
#[used]
#[link_section = ".fini_array"]
static mut RUN_HOOKS_AT_EXIT: extern "C" fn() = run_hooks_at_exit;

// PowerPC: `peflink` puts every function named `__sterm<8 hex digits>...` in
// the destructor table, as clang names an XCOFF object's destructors.
#[cfg(all(feature = "std", target_arch = "powerpc"))]
#[no_mangle]
pub extern "C" fn __sterm80000000_mac_toolbox_exit_hooks() {
    run_hooks_at_exit()
}

#[cfg(all(feature = "std", not(target_os = "aux")))]
#[inline(always)]
pub(crate) fn keep_exit_destructor() {
    #[cfg(target_arch = "m68k")]
    core::hint::black_box(&raw const RUN_HOOKS_AT_EXIT);
    #[cfg(target_arch = "powerpc")]
    core::hint::black_box(__sterm80000000_mac_toolbox_exit_hooks as extern "C" fn());
}

/// Makes the program ready for Toolbox calls: on A/UX it points A5 at the
/// Macintosh environment's globals (see `sys::aux_enter_mac_environment`),
/// which a UNIX process does not start with; elsewhere there is nothing to do.
///
/// `#[mac_main]` calls it first thing. With std (feature `std`) the first
/// start of the Toolbox through `init` (`init::init_graf`, which the app
/// framework, mac-toolbox-gui and the console go through) calls it, so an
/// ordinary `fn main` needs it only for a Toolbox call made before that.
/// Calling it again does no harm.
#[inline(always)]
pub fn enter() {
    #[cfg(target_os = "aux")]
    unsafe {
        mac_toolbox_sys::aux_enter_mac_environment()
    }
}

crate::__std_replaces! { "with the feature `std` a program ends with std::process::exit(0) or by returning from main; the at_exit hooks run either way";
/// Terminate the application and return to the Finder. For programs without
/// std: with the feature `std` it is not public, and a program calls
/// `std::process::exit(0)` or returns from `main` (from any thread; the
/// hooks of [`at_exit`] run either way).
///
/// This function never returns. It first runs the hooks of [`at_exit`], the
/// last registered first. With the feature `std` (where the framework still
/// calls it: `Command::Quit`, the panic alert) it then calls
/// `std::process::exit(0)`, which leaves through the C library; the console
/// window then does not wait for a key.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::processes::exit_to_shell;
/// exit_to_shell(); // Never returns
/// ```
#[allow(unreachable_code)]
pub fn exit_to_shell() -> ! {
    // Another thread: the C library's `exit` ends the program and runs the
    // hooks as a static destructor, on this thread (see `at_exit`).
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    if !crate::main_thread::is_current() {
        std::process::exit(0)
    }
    unsafe {
        run_hooks();
        mac_toolbox_sys::run_exit_functions();
        // With std the C library ends the program: `exit` flushes std's and
        // the C library's buffers, runs the static destructors (the hooks'
        // runner among them, which finds none left) and closes the console,
        // whose window then does not wait for a key.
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
}

/// [`exit_to_shell`] for the framework's own code, with or without std
/// (`Command::Quit`, the panic alert, the panic handler of `#[mac_main]`).
#[doc(hidden)]
#[inline(always)]
#[allow(deprecated)]
pub fn __exit_to_shell() -> ! {
    exit_to_shell()
}

/// The value the panic handler of a smoke-test build stores in DSErrCode
/// (0x7E57): see [`__panic_exit`].
#[doc(hidden)]
pub const SMOKE_PANIC_DSERRCODE: i16 = 0x7E57;

/// The end of a program without std after a panic, when the panic shows no
/// alert (the panic handler of `#[mac_main]` without the feature
/// `panic_alert`): [`exit_to_shell`], which looks like a clean quit.
///
/// A program built with the environment variable `MAC_TOOLBOX_SMOKE` set (the
/// smoke tests, `smoke/examples.toml`) first stores
/// [`SMOKE_PANIC_DSERRCODE`] in the low-memory global DSErrCode, where the
/// test runner sees that the program panicked; the Process Manager then also
/// says the program "unexpectedly quit, because an error of type 32343
/// occurred". Ordinary builds are not changed.
#[doc(hidden)]
#[allow(deprecated)]
pub fn __panic_exit() -> ! {
    #[cfg(not(target_os = "aux"))]
    if option_env!("MAC_TOOLBOX_SMOKE").is_some() {
        // SAFETY: DSErrCode is a word of low memory that every process may
        // write (the System Error Handler's last error).
        unsafe { mac_toolbox_sys::LMSetDSErrCode(SMOKE_PANIC_DSERRCODE) }
    }
    exit_to_shell()
}

/// Whether this program is the one the user works with. Also `true` where
/// there is only one at a time (before System 7, or without MultiFinder).
#[inline]
pub fn is_in_front() -> bool {
    crate::main_thread::assert_main("processes::is_in_front");
    /// gestaltLaunchControl: there is a Process Manager.
    const PROCESS_MANAGER: i32 = 1 << 3;
    if crate::os::gestalt(*b"os  ").is_none_or(|has| has & PROCESS_MANAGER == 0) {
        return true;
    }
    let (mut front, mut this) = (crate::sys::ProcessSerialNumber::default(), crate::sys::ProcessSerialNumber::default());
    let mut same = 0;
    // SAFETY: places for the results. Without an answer there is no other.
    unsafe {
        crate::sys::GetFrontProcess(&mut front) != 0
            || crate::sys::GetCurrentProcess(&mut this) != 0
            || crate::sys::SameProcess(&mut front, &mut this, &mut same) != 0
            || same != 0
    }
}

/// Makes this program the one the user works with, at the next turn of its
/// event loop. Where there is only one program at a time (before System 7,
/// or without MultiFinder) nothing happens.
#[inline]
pub fn come_to_front() {
    if is_in_front() {
        return;
    }
    let mut this = crate::sys::ProcessSerialNumber::default();
    // SAFETY: a place for the result; `is_in_front` has found that there is a
    // Process Manager.
    unsafe {
        if crate::sys::GetCurrentProcess(&mut this) == 0 {
            crate::sys::SetFrontProcess(&mut this);
        }
    }
}
