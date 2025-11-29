//! Handle memory test using relocatable memory blocks
//!
//! This demonstrates using Mac OS Handles for relocatable memory,
//! which helps reduce heap fragmentation. Handles must be locked
//! before accessing their contents.
//!
//! Build with: cargo build --example handle_test --release

#![no_std]
#![no_main]

use mac_toolbox::collections::{hvec, HVec};
use mac_toolbox::handle::Handle;
use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Test 1: Single value in a handle
    if let Ok(h) = Handle::new(42u32) {
        // Lock the handle to access its contents
        {
            let guard = h.lock();
            if *guard == 42 {
                sys_beep(5); // Success beep
                delay(15);
            }
        }
        // Handle automatically unlocked when guard is dropped

        // Modify the value using lock_mut
        h.with_mut(|val| *val = 100);

        // Verify modification
        {
            let guard = h.lock_high(); // Lock high in heap
            if *guard == 100 {
                sys_beep(5); // Success beep
                delay(15);
            }
        }
    }
    // Handle disposed when h goes out of scope

    // Test 2: HVec using hvec! macro (single lock/unlock cycle)
    let hv = hvec![1i32, 2, 3];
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
    let hv = hvec![7i32; 5];
    {
        let guard = hv.lock();
        if guard.len() == 5 && guard[0] == 7 && guard[4] == 7 {
            sys_beep(5); // Success beep
            delay(15);
        }
    }

    // Test 4: HVec with manual push/pop
    if let Ok(mut hv) = HVec::<i32>::new() {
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
    }

    // Final success beep - longer
    sys_beep(30);
    delay(60); // Wait for beep to finish before exiting
}
