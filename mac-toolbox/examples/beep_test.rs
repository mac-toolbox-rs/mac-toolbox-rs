//! Simple beep test
//!
//! This demonstrates a minimal Mac OS 9 app.
//!
//! Build with: cargo build --example beep_test --release

#![no_std]
#![no_main]

use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Beep for 30 ticks (half second)
    sys_beep(30);

    // Delay for 60 ticks (1 second)
    delay(60);
}
