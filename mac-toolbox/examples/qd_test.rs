//! Test QuickDraw initialization and globals.
//!
//! This example validates that our QuickDraw globals implementation
//! correctly initializes via InitGraf. It tests:
//! - QDGlobals memory layout and initialization
//! - InitGraf FFI call
//! - Access to initialized patterns, screen bitmap, and cursor
//! - Pattern constant correctness

#![no_std]
#![no_main]

use mac_toolbox::os::delay;
use mac_toolbox::quickdraw::{init_graf, Pattern, QDGlobals};
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

// Global storage for QuickDraw - must be static for program lifetime
static mut QD: QDGlobals = QDGlobals::new();

/// Test that QDGlobals can be created and has correct initial state.
fn test_globals_creation() -> bool {
    // Before init_graf, thePort should be null
    // SAFETY: We have exclusive access at this point in program startup
    let qd = unsafe { &*(&raw const QD) };

    // thePort should be None before initialization
    if qd.the_port().is_some() {
        return false;
    }

    // rand_seed should be 0 before initialization
    if qd.rand_seed() != 0 {
        return false;
    }

    true
}

/// Test InitGraf call - this is the critical FFI test.
fn test_init_graf() -> bool {
    // Initialize QuickDraw
    // SAFETY: We have exclusive access during initialization
    unsafe {
        init_graf(&mut *(&raw mut QD));
    }

    // After initialization, verify that patterns are populated
    // The Toolbox fills in standard patterns:
    // - black: all 0xFF
    // - white: all 0x00
    // - gray: checkerboard

    // SAFETY: Initialization is complete, we only read from here on
    let qd = unsafe { &*(&raw const QD) };

    // Check black pattern (should be all 0xFF)
    let black = qd.black();
    for &byte in black.as_bytes() {
        if byte != 0xFF {
            return false;
        }
    }

    // Check white pattern (should be all 0x00)
    let white = qd.white();
    for &byte in white.as_bytes() {
        if byte != 0x00 {
            return false;
        }
    }

    // Gray should be alternating (checkerboard)
    let gray = qd.gray();
    let gray_bytes = gray.as_bytes();
    // Standard gray is 0xAA, 0x55 alternating
    if gray_bytes[0] != 0xAA || gray_bytes[1] != 0x55 {
        return false;
    }

    true
}

/// Test screen bitmap is populated after initialization.
fn test_screen_bits() -> bool {
    // SAFETY: QD is initialized and we only read
    let qd = unsafe { &*(&raw const QD) };
    let screen = qd.screen_bits();

    // Screen bounds should have non-zero dimensions
    // Typical Mac screen was at least 512x342 (original Mac)
    // but could be larger. Just verify it's not all zeros.
    let bounds = &screen.bounds;

    // Right edge should be > 0 (screen width)
    if bounds.right <= 0 {
        return false;
    }

    // Bottom edge should be > 0 (screen height)
    if bounds.bottom <= 0 {
        return false;
    }

    // Top-left is typically (0,0) but could vary with multiple monitors
    // Just verify we got something reasonable

    // rowBytes should be positive (bytes per scanline)
    if screen.rowBytes <= 0 {
        return false;
    }

    true
}

/// Test arrow cursor is populated after initialization.
fn test_arrow_cursor() -> bool {
    // SAFETY: QD is initialized and we only read
    let qd = unsafe { &*(&raw const QD) };
    let arrow = qd.arrow();

    // Arrow cursor data should not be all zeros
    // The standard arrow has some pixels set
    let mut has_data = false;
    for &word in &arrow.data {
        if word != 0 {
            has_data = true;
            break;
        }
    }

    if !has_data {
        return false;
    }

    // Arrow mask should also have data
    let mut has_mask = false;
    for &word in &arrow.mask {
        if word != 0 {
            has_mask = true;
            break;
        }
    }

    if !has_mask {
        return false;
    }

    true
}

/// Test Pattern constants match expected values.
fn test_pattern_constants() -> bool {
    // BLACK constant should be all 0xFF
    let black = Pattern::BLACK;
    for &byte in black.as_bytes() {
        if byte != 0xFF {
            return false;
        }
    }

    // WHITE constant should be all 0x00
    let white = Pattern::WHITE;
    for &byte in white.as_bytes() {
        if byte != 0x00 {
            return false;
        }
    }

    // GRAY constant should be checkerboard
    let gray = Pattern::GRAY;
    let expected_gray = [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55];
    if gray.as_bytes() != &expected_gray {
        return false;
    }

    // Test that constants equal the initialized patterns from QD
    // SAFETY: QD is initialized and we only read
    let qd = unsafe { &*(&raw const QD) };
    if *qd.black() != Pattern::BLACK {
        return false;
    }
    if *qd.white() != Pattern::WHITE {
        return false;
    }
    if *qd.gray() != Pattern::GRAY {
        return false;
    }

    true
}

/// Test that thePort is set after initialization.
fn test_the_port() -> bool {
    // SAFETY: QD is initialized and we only read
    let qd = unsafe { &*(&raw const QD) };

    // After InitGraf, thePort should be set (not null)
    // It points to the default/screen port
    qd.the_port().is_some()
}

#[mac_main]
fn main() {
    // Run all tests, count failures
    let mut failed = 0;

    // Test 1: Globals creation (before init)
    if !test_globals_creation() {
        failed += 1;
    }

    // Test 2: InitGraf call and pattern initialization
    if !test_init_graf() {
        failed += 1;
    }

    // Test 3: Screen bitmap populated
    if !test_screen_bits() {
        failed += 1;
    }

    // Test 4: Arrow cursor populated
    if !test_arrow_cursor() {
        failed += 1;
    }

    // Test 5: Pattern constants
    if !test_pattern_constants() {
        failed += 1;
    }

    // Test 6: thePort is set
    if !test_the_port() {
        failed += 1;
    }

    // Signal results via beeps
    // One short beep = all passed, multiple beeps = failures
    if failed == 0 {
        sys_beep(5); // Short beep = success!
        delay(10);
    } else {
        // Beep once for each failure
        for _ in 0..failed {
            sys_beep(30);
            delay(30);
        }
    }
}
