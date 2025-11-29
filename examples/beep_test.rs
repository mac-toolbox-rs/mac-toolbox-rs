//! Beep test using #[cfm_main] macro and safe Toolbox wrappers
//!
//! This demonstrates the cleanest way to write a Mac OS 9 app in Rust.
//!
//! Build with: just build-test examples/beep_test.rs

#![no_std]
#![no_main]

extern crate mac_toolbox;
extern crate mac_toolbox_macros;

use mac_toolbox::{beep, delay};
use mac_toolbox_macros::cfm_main;

#[cfm_main]
fn main() {
    // Beep for 30 ticks (half second)
    beep(30);

    // Delay for 60 ticks (1 second)
    delay(60);
}
