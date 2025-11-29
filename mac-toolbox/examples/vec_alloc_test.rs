//! Test using standard Vec with the default global allocator
//!
//! This demonstrates using the standard alloc::vec::Vec with the
//! automatically-injected global allocator from #[cfm_main].
//!
//! Build with: cargo build --example vec_alloc_test --release

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use mac_toolbox::{beep, delay};
use mac_toolbox_macros::cfm_main;

#[cfm_main]
fn main() {
    // Create a Vec using the global allocator
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // Beep once per element to confirm it worked
    for _ in &v {
        beep(5);
        delay(30);
    }
}
