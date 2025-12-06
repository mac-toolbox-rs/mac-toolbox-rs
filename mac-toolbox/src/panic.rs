//! Panic alert support for Classic Mac OS.
//!
//! This module provides a stop alert-based panic handler that displays
//! panic information before exiting. It is only compiled when the
//! `panic_alert` feature is enabled.
//!
//! # Resource Requirements
//!
//! The panic alert requires ALRT and DITL resources at ID 32100.
//! These are automatically registered by the `#[mac_main]` macro
//! when the `panic_alert` feature is enabled.
//!
//! # Implementation Notes
//!
//! All buffer manipulation uses raw pointer operations instead of slice
//! operations. Slice bounds checking generates code that crashes on
//! PowerPC Classic Mac OS.

use mac_toolbox_sys::{
    ExitToShell, InitDialogs, InitFonts, InitGraf, InitMenus, InitWindows, ParamText, StopAlert,
    TEInit,
};

/// Reserved resource ID for the panic alert.
pub const PANIC_ALERT_ID: i16 = 32100;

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
    // Use static mutable buffers for Pascal strings
    // Pre-initialize with "panic at line " prefix (14 bytes)
    static mut PSTR_BUF: [u8; 256] = [0; 256];
    static EMPTY: [u8; 1] = [0];

    unsafe {
        // Initialize Toolbox managers needed for alerts
        static mut QD_GLOBALS: [u8; 206] = [0; 206];
        InitGraf(
            core::ptr::addr_of_mut!(QD_GLOBALS)
                .cast::<u8>()
                .add(206)
                .cast(),
        );
        InitFonts();
        InitWindows();
        InitMenus();
        TEInit();
        InitDialogs(core::ptr::null_mut());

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

        // Exit
        ExitToShell();
        core::hint::unreachable_unchecked()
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
    static mut PSTR_BUF: [u8; 256] = [0; 256];
    static EMPTY: [u8; 1] = [0];

    unsafe {
        // Initialize Toolbox managers needed for alerts
        static mut QD_GLOBALS: [u8; 206] = [0; 206];
        InitGraf(
            core::ptr::addr_of_mut!(QD_GLOBALS)
                .cast::<u8>()
                .add(206)
                .cast(),
        );
        InitFonts();
        InitWindows();
        InitMenus();
        TEInit();
        InitDialogs(core::ptr::null_mut());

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

        // Exit
        ExitToShell();
        core::hint::unreachable_unchecked()
    }
}
