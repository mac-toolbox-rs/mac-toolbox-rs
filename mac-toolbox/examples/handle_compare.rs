//! Minimal Handle test for zero-cost comparison with C
//!
//! This is a simplified version of handle_test.rs for direct comparison
//! with handle_c_compare.c to verify zero-cost abstractions.
//!
//! Build with: cargo build --example handle_compare --release

#![no_std]
#![no_main]

use mac_toolbox::handle::Handle;
use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

/// Test single handle - equivalent to test_single_handle() in C
#[inline(never)]
fn test_single_handle() {
    // Allocate handle for a u32
    let h = match Handle::new(42u32) {
        Ok(h) => h,
        Err(_) => return,
    };

    // Lock and read
    {
        let guard = h.lock();
        if *guard == 42 {
            sys_beep(5);
            delay(15);
        }
    }

    // Lock and modify
    h.with_mut(|val| *val = 100);

    // Lock high and verify
    {
        let guard = h.lock_high();
        if *guard == 100 {
            sys_beep(5);
            delay(15);
        }
    }

    // h disposed when dropped
}

#[mac_main]
fn main() {
    test_single_handle();

    // Final beep
    sys_beep(30);
    delay(60);
}
