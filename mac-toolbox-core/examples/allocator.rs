//! A collection with its own allocator.
//!
//! `Vec::new_in(MacAllocator)` keeps one vector in Memory Manager blocks
//! (`NewPtr`/`DisposePtr`), separately from the program's global allocator.
//! `MacAllocator` is the framework's; nothing here needs `unsafe`.
//!
//! Build with: just build-example allocator alloc

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::vec::Vec;
use mac_toolbox_core::alloc::MacAllocator;
use mac_toolbox_core::os::delay;
use mac_toolbox_core::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main(with_alloc)]
fn main() {
    // A vector that allocates from the Memory Manager directly
    let mut v: Vec<i32, MacAllocator> = Vec::new_in(MacAllocator);
    v.push(1);
    v.push(2);
    v.push(3);

    // Beep once per element to confirm it worked
    for _ in &v {
        sys_beep(5);
        delay(30);
    }
}
