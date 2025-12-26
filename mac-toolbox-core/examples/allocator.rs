//! Allocator test using the allocator_api feature
//!
//! This demonstrates using the unstable allocator_api feature to create a
//! custom per-collection allocator. This is useful when you want different
//! allocation strategies for different data structures.
//!
//! Build with: cargo build --example alloc_test --release

#![no_std]
#![no_main]
#![feature(allocator_api)]

extern crate alloc;

use alloc::vec::Vec;
use core::alloc::{AllocError, Allocator, Layout};
use core::ptr::NonNull;
use mac_toolbox_core::os::delay;
use mac_toolbox_core::sound::sys_beep;
use mac_toolbox_macros::mac_main;

/// Custom allocator using Mac OS Memory Manager (NewPtr/DisposePtr)
/// This demonstrates the Allocator trait for per-collection allocation.
#[derive(Clone, Copy)]
pub struct MacAlloc;

unsafe impl Allocator for MacAlloc {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let ptr = unsafe { mac_toolbox_core::sys::NewPtr(layout.size() as i32) };
        NonNull::new(ptr as *mut u8)
            .map(|p| NonNull::slice_from_raw_parts(p, layout.size()))
            .ok_or(AllocError)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, _layout: Layout) {
        mac_toolbox_core::sys::DisposePtr(ptr.as_ptr() as *mut i8);
    }
}

#[mac_main(with_alloc)]
fn main() {
    // Create allocator instance for per-collection use
    let alloc = MacAlloc;

    // Test Vec allocation with our custom allocator
    let mut v: Vec<i32, MacAlloc> = Vec::new_in(alloc);
    v.push(1);
    v.push(2);
    v.push(3);

    // Beep once per element to confirm it worked
    for _ in &v {
        sys_beep(5);
        delay(30);
    }
}
