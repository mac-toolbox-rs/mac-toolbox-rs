//! Beep test using #[cfm_main(no_alloc)] macro and safe Toolbox wrappers
//!
//! This demonstrates a simple Mac OS 9 app that doesn't need heap allocation.
//! Using `no_alloc` results in smaller binary size.
//!
//! Build with: just build-test examples/beep_test.rs

#![no_std]
#![no_main]

extern crate mac_toolbox;
extern crate mac_toolbox_macros;

use mac_toolbox::{beep, delay};
use mac_toolbox_macros::cfm_main;

#[cfm_main(no_alloc)]
fn main() {
    // Beep for 30 ticks (half second)
    beep(30);

    // Delay for 60 ticks (1 second)
    delay(60);
}
