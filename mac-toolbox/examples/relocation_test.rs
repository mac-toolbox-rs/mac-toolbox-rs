//! Handle relocation test
//!
//! This test verifies that handles remain valid after heap compaction.
//! We allocate several HVecs of different sizes to fragment the heap,
//! deallocate one in the middle, trigger compaction, and verify the
//! remaining handles still work correctly.
//!
//! Build with: just release relocation_test

#![no_std]
#![no_main]

use mac_toolbox::collections::HVec;
use mac_toolbox::{compact_mem, delay, exit, free_mem, max_mem, sys_beep};
use mac_toolbox_macros::mac_main;

/// Fill an HVec with a pattern based on its index
fn fill_pattern(hv: &mut HVec<u32>, id: u32, count: usize) {
    let mut guard = hv.lock_mut();
    for i in 0..count {
        // Pattern: (id << 16) | index
        guard.push((id << 16) | (i as u32));
    }
}

/// Verify an HVec contains the expected pattern
fn verify_pattern(hv: &HVec<u32>, id: u32, count: usize) -> bool {
    let guard = hv.lock();
    if guard.len() != count {
        return false;
    }
    for (i, &val) in guard.iter().enumerate() {
        let expected = (id << 16) | (i as u32);
        if val != expected {
            return false;
        }
    }
    true
}

/// Error beep and exit
fn fail() -> ! {
    sys_beep(60);
    delay(120);
    exit_to_shell()
}

#[mac_main]
fn main() {
    // Beep to indicate test start
    sys_beep(3);
    delay(10);

    // Record initial free memory
    let _initial_free = free_mem();

    // Allocate several HVecs of different sizes to fragment the heap
    // Pattern: small, LARGE, small, LARGE, small
    // We'll deallocate the middle large one to create a hole

    let mut hv1 = match HVec::<u32>::with_capacity(100) {
        Ok(h) => h,
        Err(_) => fail(),
    };
    fill_pattern(&mut hv1, 1, 100);

    let mut hv2_large = match HVec::<u32>::with_capacity(10000) {
        Ok(h) => h,
        Err(_) => fail(),
    };
    fill_pattern(&mut hv2_large, 2, 10000);

    let mut hv3 = match HVec::<u32>::with_capacity(200) {
        Ok(h) => h,
        Err(_) => fail(),
    };
    fill_pattern(&mut hv3, 3, 200);

    let mut hv4_large = match HVec::<u32>::with_capacity(8000) {
        Ok(h) => h,
        Err(_) => fail(),
    };
    fill_pattern(&mut hv4_large, 4, 8000);

    let mut hv5 = match HVec::<u32>::with_capacity(150) {
        Ok(h) => h,
        Err(_) => fail(),
    };
    fill_pattern(&mut hv5, 5, 150);

    // Verify all patterns before deallocation
    if !verify_pattern(&hv1, 1, 100)
        || !verify_pattern(&hv2_large, 2, 10000)
        || !verify_pattern(&hv3, 3, 200)
        || !verify_pattern(&hv4_large, 4, 8000)
        || !verify_pattern(&hv5, 5, 150)
    {
        fail(); // Verification failed before compaction
    }

    // Success beep - initial allocation and verification passed
    sys_beep(5);
    delay(10);

    // Now deallocate the middle large handle (hv2_large)
    // This creates a "hole" in the heap
    drop(hv2_large);

    // Record free memory after deallocation (should have increased)
    let _after_drop_free = free_mem();

    // Trigger heap compaction
    // The Memory Manager should move hv3, hv4_large, and hv5 to fill the gap
    let _largest_block = compact_mem(0);

    // Also call max_mem which does more aggressive compaction
    let mut purgeable = 0usize;
    let _max_block = max_mem(Some(&mut purgeable));

    // Record free memory after compaction
    let _after_compact_free = free_mem();

    // Verify that the remaining handles still work correctly
    // This is the key test - if relocation broke the handles, this will fail
    if !verify_pattern(&hv1, 1, 100) {
        fail(); // hv1 verification failed
    }
    sys_beep(3);
    delay(5);

    if !verify_pattern(&hv3, 3, 200) {
        fail(); // hv3 verification failed
    }
    sys_beep(3);
    delay(5);

    if !verify_pattern(&hv4_large, 4, 8000) {
        fail(); // hv4_large verification failed
    }
    sys_beep(3);
    delay(5);

    if !verify_pattern(&hv5, 5, 150) {
        fail(); // hv5 verification failed
    }
    sys_beep(3);
    delay(5);

    // Test iteration after relocation
    let mut sum: u32 = 0;
    for val in &hv1 {
        sum = sum.wrapping_add(*val);
    }
    // Expected sum for hv1: sum of (1 << 16) | i for i in 0..100
    // = 100 * (1 << 16) + sum(0..99) = 6553600 + 4950 = 6558550
    let expected_sum: u32 = 100 * (1 << 16) + (99 * 100 / 2);
    if sum != expected_sum {
        fail(); // Iterator test failed
    }

    // Test mutable iteration after relocation
    for val in &mut hv5 {
        *val = val.wrapping_add(1);
    }

    // Verify mutation worked
    {
        let guard = hv5.lock();
        for (i, &val) in guard.iter().enumerate() {
            let expected = ((5u32 << 16) | (i as u32)).wrapping_add(1);
            if val != expected {
                fail(); // Mutable iteration test failed
            }
        }
    }

    // All tests passed!
    // Long success beep
    sys_beep(30);
    delay(60);

    // Final verification beep pattern: 3 short beeps
    for _ in 0..3 {
        sys_beep(5);
        delay(15);
    }
}
