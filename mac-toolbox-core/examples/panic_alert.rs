//! Panic alert test
//!
//! This demonstrates the panic_alert feature showing a stop alert on panic.
//! The alert now displays both the panic message and the file:line:col location.
//!
//! Build with:
//!   cargo build --example panic_test --release --target powerpc-unknown-macos9 --features panic_alert

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_core::os::delay;
use mac_toolbox_core::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Beep once to show we started
    sys_beep(10);
    delay(30);

    // Test formatted panic message
    let value = 42;
    panic!("Invalid value: {}, expected < 10", value);
}
