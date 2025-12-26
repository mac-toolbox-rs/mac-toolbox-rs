//! Test using standard Vec with the default global allocator
//!
//! This demonstrates using the standard alloc::vec::Vec with the
//! automatically-injected global allocator from #[mac_main].
//!
//! Build with: cargo build --example vec_alloc_test --release

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main(with_alloc)]
fn main() {
    // Create a Vec using the global allocator
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // Beep once per element to confirm it worked
    for _ in &v {
        sys_beep(5);
        delay(30);
    }
}
