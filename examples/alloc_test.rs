//! Allocator test using Vec and the Mac OS Memory Manager
//!
//! This demonstrates heap allocation on Classic Mac OS using Rust's allocator_api.
//! Uses Vec::new_in() with a custom Allocator implementation that calls NewPtr/DisposePtr.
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

/// Allocator using Mac OS Memory Manager (NewPtr/DisposePtr)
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

// Dummy global allocator - required by alloc crate even when using new_in()
// This will never be called since we use Vec::new_in() with MacAlloc
struct DummyAlloc;

unsafe impl core::alloc::GlobalAlloc for DummyAlloc {
    unsafe fn alloc(&self, _: Layout) -> *mut u8 {
        core::ptr::null_mut()
    }
    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}

#[global_allocator]
static ALLOC: DummyAlloc = DummyAlloc;

#[cfm_main]
fn main() {
    // Create allocator instance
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
