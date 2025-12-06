//! Panic alert test
//!
//! This demonstrates the panic_alert feature showing a stop alert on panic.
//!
//! Build with: cargo build --example panic_test --release --features panic_alert

#![no_std]
#![no_main]

use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Beep once to show we started
    sys_beep(10);
    delay(30);

    // Trigger a panic - should show stop alert with message and location
    panic!("Something went wrong!");
}
