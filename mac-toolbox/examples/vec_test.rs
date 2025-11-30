//! HVec test using the Mac OS Memory Manager
//!
//! This demonstrates heap allocation on Classic Mac OS using HVec,
//! which uses handle-based relocatable memory to reduce fragmentation.
//!
//! Build with: cargo build --example vec_test --release

#![no_std]
#![no_main]

use mac_toolbox::hvec;
use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Test HVec allocation using hvec! macro
    let mut v = hvec![1u32, 2, 3];
    // Beep once per element to confirm it worked
    for i in &v {
        sys_beep(5);
        delay(30 * i);
    }

    v.push(3);

    {
        let mut guard = v.lock_mut();
        let slice = &mut *guard;
        slice[0] = 42;
        guard.push(123);
    }
}
