//! The panic alert in a program that uses std (feature `std`): with the
//! framework's feature `panic_alert` a panic shows a stop alert with its
//! message and location, and the program then ends through
//! [`crate::processes::exit_to_shell`] (the `at_exit` hooks run, the console
//! does not wait for a key).
//!
//! The program writes nothing for it, neither an attribute nor a call: an
//! ordinary `fn main` gets it.
//!
//! - **The hook is std's panic hook, set before `main`** on classic Mac OS:
//!   a static constructor, which the C library's start-up (`__crt_main`)
//!   runs before std's `main` (68k: a `.init_array` entry; PowerPC: a
//!   `__sinit` function, which `peflink` puts in the constructor table),
//!   sets it. So a panic before the program has started the Toolbox shows
//!   the alert too; the alert starts what it needs of the Toolbox itself,
//!   each manager once (see `init`). The console's `__mac_console_close`,
//!   which every std program links, refers to the constructor, so that it is
//!   linked without LTO as well. On A/UX, which has no constructor here, the
//!   first start of the Toolbox (`init::init_graf`) sets it.
//! - **The alert or std's message:** the hook shows the alert when the
//!   program has the alert's resources (`ALRT` and `DITL` 32100, which
//!   mac-toolbox-core defines with its features `std` and `panic_alert`), and
//!   otherwise hands the panic to the hook it replaced (std's message on
//!   standard error, then `abort`). The resources decide, and not a feature
//!   of this crate: a feature here would change this crate's symbol names in
//!   programs without std too, and their PowerPC code holds those names (the
//!   traceback tables), so that it would no longer be byte for byte the same.
//!
//! A program that wants another hook sets it with `std::panic::set_hook` in
//! `main`, as for any Rust program; the framework does not set its own again
//! (on A/UX, where the first start of the Toolbox sets the framework's: set
//! the program's hook after that).

use core::fmt::Write;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

use crate::strings::Pstr255;
use crate::sys;

/// Reserved resource ID for the panic alert.
pub const PANIC_ALERT_ID: i16 = 32100;

static INSTALLED: AtomicBool = AtomicBool::new(false);

/// Set std's panic hook to the framework's: a panic shows the panic alert
/// and ends the program when the program has the alert's resources (the
/// feature `panic_alert`), and otherwise goes to the hook it replaces (std's
/// message). A panic in any thread is handled so. The framework calls it by
/// itself (see the module); a program need not.
pub fn install_alert_hook() {
    INSTALLED.store(true, Relaxed);
    let previous = std::panic::take_hook();
    std::panic::set_hook(std::boxed::Box::new(move |info| {
        // Another thread may not call the Toolbox, not even the Resource
        // Manager to look for the alert: std's message (which the C library
        // writes to the console through the main thread), then `abort`; with
        // panic=unwind only that thread ends.
        if !crate::main_thread::is_current() || !program_has_alert() {
            return previous(info);
        }
        let message = match info.payload().downcast_ref::<&str>() {
            Some(text) => *text,
            None => match info.payload().downcast_ref::<std::string::String>() {
                Some(text) => text.as_str(),
                None => "Box<dyn Any>",
            },
        };
        match info.location() {
            Some(loc) => show_alert_text(message, loc.file(), loc.line(), loc.column()),
            None => show_alert_text(message, "<unknown>", 0, 0),
        }
    }));
}

/// [`install_alert_hook`] unless it has run already. Not while a panic is
/// being handled (the console may start the Toolbox to show std's panic
/// message): `set_hook` would panic again there, and the program would end
/// with neither the message nor the alert.
pub(crate) fn install_once() {
    if !INSTALLED.load(Relaxed) && !std::thread::panicking() {
        install_alert_hook();
    }
}

/// True when the program's own resource file has `ALRT` 32100 (the Resource
/// Manager is ready from the launch on, before the Toolbox is started). The
/// resource is not loaded.
fn program_has_alert() -> bool {
    unsafe {
        sys::SetResLoad(0);
        let alert = sys::GetResource(u32::from_be_bytes(*b"ALRT"), PANIC_ALERT_ID);
        sys::SetResLoad(1);
        !alert.is_null() && sys::HomeResFile(alert) == sys::LMGetCurApRefNum()
    }
}

/// Count the number of decimal digits in a u32.
fn count_digits(mut n: u32) -> usize {
    let mut count = 1;
    while n >= 10 {
        n /= 10;
        count += 1;
    }
    count
}

/// The panic alert for std's panic hook: the Toolbox is started only as far
/// as it is not yet (with std each manager is started once, see `init`).
fn show_alert_text(message: &str, file: &str, line: u32, col: u32) -> ! {
    static EMPTY: [u8; 1] = [0];
    crate::init::init_graf();
    crate::init::init_fonts();
    crate::init::init_windows();
    crate::init::init_menus();
    crate::init::te_init();
    crate::init::init_dialogs();
    let location = 1 + file.len().min(200) + 1 + count_digits(line) + 1 + count_digits(col);
    let mut buf = Pstr255::new();
    let _ = buf.write_str(message);
    let room = Pstr255::MAX_LEN.saturating_sub(location);
    if buf.len() > room {
        buf.as_raw_buffer_mut()[0] = room as u8;
    }
    let _ = buf.write_str("\r");
    let mut end = file.len().min(200);
    while !file.is_char_boundary(end) {
        end -= 1;
    }
    let _ = buf.write_str(&file[..end]);
    let _ = write!(buf, ":{}:{}", line, col);
    unsafe {
        sys::ParamText(buf.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr());
        sys::StopAlert(PANIC_ALERT_ID, core::ptr::null_mut());
    }
    crate::processes::__exit_to_shell()
}

// ---------------------------------------------------------------------------
// Set before `main` (classic Mac OS)
// ---------------------------------------------------------------------------

#[cfg(not(target_os = "aux"))]
extern "C" fn install_at_start() {
    // On the main thread, before `main`: the bounds of its stack, which tell
    // it apart from the other threads (see `main_thread`).
    crate::main_thread::record_main_stack();
    // The C library's time zone, read here on the main thread (`os::gmt_offset`).
    crate::os::read_zone_at_start();
    install_once();
}

// 68k: the C library's `__libc_init_array` calls each entry of `.init_array`;
// `codelink` keeps the section and lays the table out. `static mut`, so that
// the section is writable as a C compiler makes it: `codelink` takes only a
// writable `.init_array` into the table (an immutable static's section is
// read-only, and was left out: tried, the constructor did not run).
#[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
#[used]
#[link_section = ".init_array"]
static mut INSTALL_AT_START: extern "C" fn() = install_at_start;

// PowerPC: `peflink` puts every function named `__sinit<8 hex digits>...`
// (as clang names an XCOFF object's constructors) in the constructor table,
// lowest number first.
#[cfg(target_arch = "powerpc")]
#[no_mangle]
pub extern "C" fn __sinit80000000_mac_toolbox_panic_alert() {
    install_at_start();
}

/// Called from the console's `__mac_console_close`, which every std program
/// links (the C library's `_exit` calls it): its reference to the
/// constructor keeps the constructor's object in the link when the crate's
/// objects are taken from an archive one by one (no LTO).
#[cfg(not(target_os = "aux"))]
#[inline(always)]
pub(crate) fn keep_constructor() {
    #[cfg(target_arch = "m68k")]
    core::hint::black_box(&raw const INSTALL_AT_START);
    #[cfg(target_arch = "powerpc")]
    core::hint::black_box(__sinit80000000_mac_toolbox_panic_alert as extern "C" fn());
}
