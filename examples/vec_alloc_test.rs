//! Test using standard Vec with the default global allocator
//!
//! This demonstrates using the standard alloc::vec::Vec with the
//! automatically-injected global allocator from #[cfm_main].
//!
//! Build with: just build-alloc-app examples/vec_alloc_test.rs

#![no_std]
#![no_main]

extern crate alloc;
extern crate mac_toolbox;
extern crate mac_toolbox_macros;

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
