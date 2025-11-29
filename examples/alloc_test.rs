//! Allocator test using the allocator_api feature
//!
//! This demonstrates using the unstable allocator_api feature to create a
//! custom per-collection allocator. This is useful when you want different
//! allocation strategies for different data structures.
//!
//! Note: Since #[cfm_main] now includes a global allocator by default,
//! we use #[cfm_main(no_alloc)] to avoid conflicts.
//!
//! Build with: just build-alloc-app examples/alloc_test.rs

#![no_std]
#![no_main]
#![feature(allocator_api)]

extern crate alloc;
extern crate mac_toolbox;
extern crate mac_toolbox_macros;

use alloc::vec::Vec;
use core::alloc::{AllocError, Allocator, Layout};
use core::ptr::NonNull;
use mac_toolbox::{beep, delay};
use mac_toolbox_macros::cfm_main;

// Mac OS Memory Manager functions
extern "C" {
    fn NewPtr(byteCount: i32) -> *mut u8;
    fn DisposePtr(p: *mut u8);
}

/// Custom allocator using Mac OS Memory Manager (NewPtr/DisposePtr)
/// This demonstrates the Allocator trait for per-collection allocation.
#[derive(Clone, Copy)]
pub struct MacAlloc;

unsafe impl Allocator for MacAlloc {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let ptr = unsafe { NewPtr(layout.size() as i32) };
        NonNull::new(ptr)
            .map(|p| NonNull::slice_from_raw_parts(p, layout.size()))
            .ok_or(AllocError)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, _layout: Layout) {
        DisposePtr(ptr.as_ptr());
    }
}

// Global allocator is required by alloc crate.
// We define a simple one here since we use no_alloc in the macro.
struct SimpleAlloc;

unsafe impl core::alloc::GlobalAlloc for SimpleAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        NewPtr(layout.size() as i32)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _: Layout) {
        DisposePtr(ptr);
    }
}

#[global_allocator]
static ALLOC: SimpleAlloc = SimpleAlloc;

#[cfm_main(no_alloc)]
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
        beep(5);
        delay(30);
    }
}
