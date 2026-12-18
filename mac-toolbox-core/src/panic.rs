//! Panic alert support for Classic Mac OS.
//!
//! This module provides a stop alert-based panic handler that displays
//! panic information before exiting. It is only compiled when the
//! `panic_alert` feature is enabled.
//!
//! # Resource Requirements
//!
//! The panic alert requires ALRT and DITL resources at ID 32100: without std `#[mac_main]`
//! writes them; with std this module defines them, and `mac-toolbox-base` sets the hook that
//! shows the alert before `main` runs (`mac_toolbox_base::panic_alert`).

use core::fmt::Write;

use crate::strings::Pstr255;
use mac_toolbox_sys::{
    InitDialogs, InitFonts, InitGraf, InitMenus, InitWindows, ParamText, StopAlert,
    TEInit,
};

/// Reserved resource ID for the panic alert.
pub const PANIC_ALERT_ID: i16 = 32100;

/// Bytes set aside at start for the alert: the managers' second start, the
/// dialog record, its items and their TextEdit record (an estimate with a
/// margin; in Snow the alert showed with the heap otherwise full on the
/// 128K, 512K, 512Ke and Plus).
const RESERVE_SIZE: i32 = 3 * 1024;

/// The block set aside by [`reserve_memory`] (null: none). Nonrelocatable,
/// made first thing, so it sits at the bottom of the heap out of the way.
static mut RESERVE: mac_toolbox_sys::Ptr = core::ptr::null_mut();

/// Sets aside the memory the panic alert needs, so that a panic when the
/// heap is full (the usual way a program on a Macintosh 128K or 512K runs
/// out) still shows the alert: [`show_panic_alert_with_message`] frees it
/// first. `#[mac_main]` calls it before `main` (feature `panic_alert`).
#[inline]
pub fn reserve_memory() {
    // Safety: the main thread, at start, before anything else runs.
    unsafe {
        if (*core::ptr::addr_of!(RESERVE)).is_null() {
            *core::ptr::addr_of_mut!(RESERVE) = mac_toolbox_sys::NewPtr(RESERVE_SIZE);
        }
    }
}

/// Gives the reserve back to the heap, and what can be purged with it.
#[inline]
fn release_reserve() {
    // Safety: the main thread; the handle is ours and used nowhere else.
    unsafe {
        let reserve = *core::ptr::addr_of!(RESERVE);
        if !reserve.is_null() {
            *core::ptr::addr_of_mut!(RESERVE) = core::ptr::null_mut();
            mac_toolbox_sys::DisposePtr(reserve);
        }
        mac_toolbox_sys::PurgeMem(0x7FFF_FFFF);
        mac_toolbox_sys::CompactMem(0x7FFF_FFFF);
    }
}

/// Display a panic alert with just the line number, then exit.
///
/// This is a simpler version that avoids dereferencing the file string pointer,
/// which may have relocation issues in PEF.
///
/// # Arguments
///
/// * `line` - The line number where the panic occurred
///
/// # Returns
///
/// This function never returns - it displays the alert and then exits.
pub fn show_panic_alert_with_line(line: u32) -> ! {
    crate::main_thread::assert_main("panic::show_panic_alert_with_line");
    release_reserve();
    // Use static mutable buffers for Pascal strings
    // Pre-initialize with "panic at line " prefix (14 bytes)
    static mut PSTR_BUF: [u8; 256] = [0; 256];
    static EMPTY: [u8; 1] = [0];

    unsafe {
        // Initialize Toolbox managers needed for alerts
        // The program's own globals, again: InitGraf takes the address of
        // `thePort`, their last field (4 bytes), and fills in what lies below.
        InitGraf(
            crate::quickdraw::qd_globals_mut_ptr()
                .cast::<u8>()
                .add(202)
                .cast(),
        );
        InitFonts();
        InitWindows();
        InitMenus();
        TEInit();
        InitDialogs(None);

        // Get raw pointer to buffer - avoid all slice operations
        let buf = core::ptr::addr_of_mut!(PSTR_BUF).cast::<u8>();

        // Write "panic at line " manually (14 bytes) starting at offset 1
        // "panic at line " = [112, 97, 110, 105, 99, 32, 97, 116, 32, 108, 105, 110, 101, 32]
        *buf.add(1) = b'p';
        *buf.add(2) = b'a';
        *buf.add(3) = b'n';
        *buf.add(4) = b'i';
        *buf.add(5) = b'c';
        *buf.add(6) = b' ';
        *buf.add(7) = b'a';
        *buf.add(8) = b't';
        *buf.add(9) = b' ';
        *buf.add(10) = b'l';
        *buf.add(11) = b'i';
        *buf.add(12) = b'n';
        *buf.add(13) = b'e';
        *buf.add(14) = b' ';

        // Convert line number to decimal digits (max 10 digits for u32)
        // Write digits into a small stack buffer, then copy to main buffer
        let mut digits: [u8; 10] = [0; 10];
        let mut n = line;
        let mut digit_count = 0usize;

        // Extract digits in reverse order
        loop {
            digits[digit_count] = b'0' + (n % 10) as u8;
            digit_count += 1;
            n /= 10;
            if n == 0 {
                break;
            }
        }

        // Write digits in correct order starting at position 15
        let mut pos = 15usize;
        let mut i = digit_count;
        while i > 0 {
            i -= 1;
            *buf.add(pos) = digits[i];
            pos += 1;
        }

        // Set length byte (total length = 14 + digit_count)
        *buf = (14 + digit_count) as u8;

        // Set the message text (^0 placeholder)
        ParamText(buf, EMPTY.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr());

        // Show stop alert with the stop icon
        StopAlert(PANIC_ALERT_ID, core::ptr::null_mut());

        // Exit, through the exit hooks (open network streams are released)
        crate::processes::__exit_to_shell()
    }
}

/// Display a panic alert with file path, line, and column, then exit.
///
/// Displays a message in the format "Panicked at <PATH>:<LINE>:<COLUMN>".
/// Uses raw pointer operations to avoid slice bounds checking.
///
/// # Arguments
///
/// * `file_ptr` - Raw pointer to the file name bytes
/// * `file_len` - Length of the file name
/// * `line` - The line number where the panic occurred
/// * `col` - The column number where the panic occurred
///
/// # Safety
///
/// `file_ptr` must point to valid UTF-8 bytes of length `file_len`.
///
/// # Returns
///
/// This function never returns - it displays the alert and then exits.
pub fn show_panic_alert_with_location(
    file_ptr: *const u8,
    file_len: usize,
    line: u32,
    col: u32,
) -> ! {
    crate::main_thread::assert_main("panic::show_panic_alert_with_location");
    static mut PSTR_BUF: [u8; 256] = [0; 256];
    static EMPTY: [u8; 1] = [0];

    unsafe {
        // Initialize Toolbox managers needed for alerts
        // The program's own globals, again: InitGraf takes the address of
        // `thePort`, their last field (4 bytes), and fills in what lies below.
        InitGraf(
            crate::quickdraw::qd_globals_mut_ptr()
                .cast::<u8>()
                .add(202)
                .cast(),
        );
        InitFonts();
        InitWindows();
        InitMenus();
        TEInit();
        InitDialogs(None);

        // Get raw pointer to buffer - avoid all slice operations
        let buf = core::ptr::addr_of_mut!(PSTR_BUF).cast::<u8>();

        // Write "Panicked at:" (12 bytes) starting at offset 1, then newline
        *buf.add(1) = b'P';
        *buf.add(2) = b'a';
        *buf.add(3) = b'n';
        *buf.add(4) = b'i';
        *buf.add(5) = b'c';
        *buf.add(6) = b'k';
        *buf.add(7) = b'e';
        *buf.add(8) = b'd';
        *buf.add(9) = b' ';
        *buf.add(10) = b'a';
        *buf.add(11) = b't';
        *buf.add(12) = b':';
        *buf.add(13) = 0x0D; // Carriage return (newline on Classic Mac)

        let mut pos = 14usize;

        // Copy the file path (truncate if needed)
        let max_file_len = if file_len < 215 { file_len } else { 215 };
        let mut i = 0usize;
        while i < max_file_len {
            *buf.add(pos) = *file_ptr.add(i);
            pos += 1;
            i += 1;
        }

        // Write colon separator before line number
        *buf.add(pos) = b':';
        pos += 1;

        // Convert line number to decimal digits (max 10 digits for u32)
        let mut digits: [u8; 10] = [0; 10];
        let digits_ptr = digits.as_mut_ptr();
        let mut n = line;
        let mut digit_count = 0usize;

        loop {
            *digits_ptr.add(digit_count) = b'0' + (n % 10) as u8;
            digit_count += 1;
            n /= 10;
            if n == 0 {
                break;
            }
        }

        // Write line digits in correct order
        let mut j = digit_count;
        while j > 0 {
            j -= 1;
            *buf.add(pos) = *digits_ptr.add(j);
            pos += 1;
        }

        // Write colon separator before column number
        *buf.add(pos) = b':';
        pos += 1;

        // Convert column number to decimal digits
        n = col;
        digit_count = 0;

        loop {
            *digits_ptr.add(digit_count) = b'0' + (n % 10) as u8;
            digit_count += 1;
            n /= 10;
            if n == 0 {
                break;
            }
        }

        // Write column digits in correct order
        j = digit_count;
        while j > 0 {
            j -= 1;
            *buf.add(pos) = *digits_ptr.add(j);
            pos += 1;
        }

        // Set length byte (pos - 1 because pos is 1-indexed position after last char)
        *buf = (pos - 1) as u8;

        // Set the message text (^0 placeholder)
        ParamText(buf, EMPTY.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr());

        // Show stop alert with the stop icon
        StopAlert(PANIC_ALERT_ID, core::ptr::null_mut());

        // Exit, through the exit hooks (open network streams are released)
        crate::processes::__exit_to_shell()
    }
}

/// Count the number of decimal digits in a u32.
#[inline]
fn count_digits(mut n: u32) -> usize {
    let mut count = 1;
    while n >= 10 {
        n /= 10;
        count += 1;
    }
    count
}

/// Display a panic alert with the panic message and location, then exit.
///
/// Shows the panic message on the first line and the source location
/// (file:line:col) on the second line. If the message is too long to fit,
/// it is truncated to preserve the location information.
///
/// # Arguments
///
/// * `message` - The panic message from `PanicInfo::message()`
/// * `file` - The source file where the panic occurred
/// * `line` - The line number where the panic occurred
/// * `col` - The column number where the panic occurred
///
/// # Returns
///
/// This function never returns - it displays the alert and then exits.
pub fn show_panic_alert_with_message(
    message: &core::panic::PanicMessage<'_>,
    file: &str,
    line: u32,
    col: u32,
) -> ! {
    crate::main_thread::assert_main("panic::show_panic_alert_with_message");
    static EMPTY: [u8; 1] = [0];
    release_reserve();

    unsafe {
        // Initialize Toolbox managers needed for alerts
        // The program's own globals, again: InitGraf takes the address of
        // `thePort`, their last field (4 bytes), and fills in what lies below.
        InitGraf(
            crate::quickdraw::qd_globals_mut_ptr()
                .cast::<u8>()
                .add(202)
                .cast(),
        );
        InitFonts();
        InitWindows();
        InitMenus();
        TEInit();
        InitDialogs(None);

        // Calculate space needed for location line:
        // newline (1) + file + ":" (1) + line_digits + ":" (1) + col_digits
        let line_digits = count_digits(line);
        let col_digits = count_digits(col);
        let file_len = file.len().min(200); // Cap file length to leave room
        let location_len = 1 + file_len + 1 + line_digits + 1 + col_digits;

        // Space available for message
        let message_capacity = Pstr255::MAX_LEN.saturating_sub(location_len);

        // Format the message into a buffer
        let mut buf = Pstr255::new();
        let _ = write!(buf, "{}", message);

        // Truncate message if it's too long to leave room for location
        if buf.len() > message_capacity {
            buf.as_raw_buffer_mut()[0] = message_capacity as u8;
        }

        // Append newline (carriage return on Classic Mac)
        let _ = buf.write_str("\r");

        // Append file path (truncated if needed)
        let file_bytes = file.as_bytes();
        let file_to_write = &file_bytes[..file_len];
        // Safety: file is valid UTF-8, and we're just taking a prefix
        let _ = buf.write_str(core::str::from_utf8_unchecked(file_to_write));

        // Append :line:col
        let _ = write!(buf, ":{}:{}", line, col);

        // Set the message text (^0 placeholder)
        ParamText(buf.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr());

        // Show stop alert with the stop icon
        StopAlert(PANIC_ALERT_ID, core::ptr::null_mut());

        // Exit, through the exit hooks (open network streams are released)
        crate::processes::__exit_to_shell()
    }
}

/// With std (feature `std`): make a panic show the alert and end the program,
/// in place of std's message on standard error. The framework installs it by
/// itself, before `main` (see `mac_toolbox_base::panic_alert`), so a program
/// with the feature `panic_alert` and a plain `fn main` need not call it.
#[cfg(feature = "std")]
pub use mac_toolbox_base::panic_alert::install_alert_hook;

// With std: the alert's resources, as the resource macros define theirs (a
// static in the section `.mac_rsrc`, which `tools/mac_link.py` writes to the
// resource fork; a record of mac-toolbox-rsrc-macros/src/registry.rs:
// "MacRsrc", version 2, the type, the ID, no attributes, no name, the length,
// the data). The bytes are those `#[mac_main]` writes without std. Their
// presence is what makes mac-toolbox-base's panic hook show the alert.

// ALRT 32100: 360 by 130 at (60, 76) to (190, 436) (below the menu bar of
// a 512 by 342 screen, where it is drawn before System 7), DITL 32100,
// stages 0x5555 (beep, bold button 1), then the System 7 position word
// (alertPositionMainScreen).
#[cfg(all(feature = "std", any(target_arch = "m68k", target_arch = "powerpc")))]
#[used]
#[link_section = ".mac_rsrc"]
static PANIC_ALRT: [u8; 34] = *b"MacRsrc\x02ALRT\x7d\x64\x00\x00\x00\x00\x00\x0e\
\x00\x3c\x00\x4c\x00\xbe\x01\xb4\x7d\x64\x55\x55\x30\x0a";

// DITL 32100: an OK button (95,150 to 115,210) and a disabled static text
// "^0" (10,72 to 80,350), which `ParamText` fills with the message.
#[cfg(all(feature = "std", any(target_arch = "m68k", target_arch = "powerpc")))]
#[used]
#[link_section = ".mac_rsrc"]
static PANIC_DITL: [u8; 54] = *b"MacRsrc\x02DITL\x7d\x64\x00\x00\x00\x00\x00\x22\
\x00\x01\
\x00\x00\x00\x00\x00\x5f\x00\x96\x00\x73\x00\xd2\x04\x02OK\
\x00\x00\x00\x00\x00\x0a\x00\x48\x00\x50\x01\x5e\x88\x02^0";
