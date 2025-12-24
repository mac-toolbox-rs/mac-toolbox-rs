//! Simple panic test - static string only (no formatting)
//!
//! This tests whether the panic alert works with a simple static string
//! to isolate formatting issues from display issues.
//!
//! Build with:
//!   cargo build --example panic_simple --release --target powerpc-unknown-macos9 --features panic_alert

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

    // Test simple panic message (no format arguments)
    panic!("Simple panic message");
}
