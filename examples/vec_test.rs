//! MacVec test using the Mac OS Memory Manager
//!
//! This demonstrates heap allocation on Classic Mac OS using our custom MacVec
//! which doesn't depend on the `alloc` crate (avoiding TOC overflow from large lookup tables).
//!
//! Build with: just build-test examples/vec_test.rs

#![no_std]
#![no_main]

extern crate mac_toolbox;
extern crate mac_toolbox_macros;

use mac_toolbox::{beep, delay, MacVec};
use mac_toolbox_macros::cfm_main;

#[cfm_main]
fn main() {
    // Test MacVec allocation
    let mut v: MacVec<i32> = MacVec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // Beep once per element to confirm it worked
    for _ in &v {
        beep(5);
        delay(30);
    }
}
