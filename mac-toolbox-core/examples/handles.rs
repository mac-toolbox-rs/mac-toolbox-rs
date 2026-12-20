//! Handle memory test using relocatable memory blocks
//!
//! This demonstrates using Mac OS Handles for relocatable memory,
//! which helps reduce heap fragmentation. Handles must be locked
//! before accessing their contents.
//!
//! Build with: cargo build --example handle_test --release

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_core::collections::{hvec, HVec};
use mac_toolbox_core::handle::Handle;
use mac_toolbox_core::os::delay;
use mac_toolbox_core::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Test 1: Single value in a handle
    let mut h = Handle::new(42u32);
    // Lock the handle to access its contents
    {
        let guard = h.lock();
        if *guard == 42 {
            sys_beep(5); // Success beep
            delay(15);
        }
    }
    // The handle's state is put back when the guard is dropped

    // Modify the value using lock_mut
    h.with_mut(|val| *val = 100);

    // Verify modification
    {
        let guard = h.lock_high(); // Moved high in the heap, then locked
        if *guard == 100 {
            sys_beep(5); // Success beep
            delay(15);
        }
    }
    // Handle disposed when h goes out of scope

    // Test 2: HVec using hvec! macro (one allocation)
    let mut hv = hvec![1i32, 2, 3];
    // Lock and iterate
    {
        let guard = hv.lock();
        let mut sum = 0i32;
        for val in guard.iter() {
            sum += val;
        }
        // sum should be 6
        if sum == 6 {
            sys_beep(5); // Success beep
            delay(15);
        }
    }

    // Test 3: HVec with repeated value
    let mut hv = hvec![7i32; 5];
    {
        let guard = hv.lock();
        if guard.len() == 5 && guard[0] == 7 && guard[4] == 7 {
            sys_beep(5); // Success beep
            delay(15);
        }
    }

    // Test 4: HVec with manual push/pop
    let mut hv = HVec::<i32>::new();
    let _ = hv.push(10);
    let _ = hv.push(20);
    let _ = hv.push(30);

    // Pop a value
    if let Some(val) = hv.pop() {
        if val == 30 {
            sys_beep(5); // Success beep
            delay(15);
        }
    }

    // Final success beep - longer
    sys_beep(30);
    delay(60); // Wait for beep to finish before exiting
}
