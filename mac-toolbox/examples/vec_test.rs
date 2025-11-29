//! HVec test using the Mac OS Memory Manager
//!
//! This demonstrates heap allocation on Classic Mac OS using HVec,
//! which uses handle-based relocatable memory to reduce fragmentation.
//!
//! Build with: cargo build --example vec_test --release

#![no_std]
#![no_main]

use mac_toolbox::{beep, delay, hvec};
use mac_toolbox_macros::cfm_main;

#[cfm_main]
fn main() {
    // Test HVec allocation using hvec! macro
    if let Ok(hv) = hvec![1i32, 2, 3] {
        // Beep once per element to confirm it worked
        let guard = hv.lock();
        for _ in guard.iter() {
            beep(5);
            delay(30);
        }
    }
}
