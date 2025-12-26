//! VTable test
//!
//! This tests trait object (vtable) indirect calls on Classic Mac OS.
//!
//! Build with: cargo build --example vtable_test --release

#![no_std]
#![no_main]

use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

/// A simple trait to test vtable calls
#[allow(dead_code)]
trait Beeper {
    fn beep(&self, duration: i16);
    /// Intentionally unused - exists to test vtable layout with multiple methods
    fn get_count(&self) -> u32;
}

struct ShortBeeper;
struct LongBeeper;

impl Beeper for ShortBeeper {
    fn beep(&self, duration: i16) {
        sys_beep(duration);
        delay(30);
    }
    fn get_count(&self) -> u32 {
        1
    }
}

impl Beeper for LongBeeper {
    fn beep(&self, duration: i16) {
        sys_beep(duration * 2);
        delay(30);
        sys_beep(duration * 2);
        delay(30);
    }
    fn get_count(&self) -> u32 {
        2
    }
}

/// Call beep through a trait object (indirect call via vtable)
/// Use #[inline(never)] to prevent devirtualization
#[inline(never)]
fn call_beep(beeper: &dyn Beeper, duration: i16) {
    beeper.beep(duration);
}

/// Get the beeper based on runtime condition
/// This prevents the optimizer from knowing which type at compile time
#[inline(never)]
fn get_beeper(use_long: bool) -> &'static dyn Beeper {
    static SHORT: ShortBeeper = ShortBeeper;
    static LONG: LongBeeper = LongBeeper;
    if use_long {
        &LONG
    } else {
        &SHORT
    }
}

#[mac_main]
fn main() {
    // Get beeper based on "runtime" condition (constant here but optimizer can't see through get_beeper)
    let beeper = get_beeper(false);

    // Call through trait object - this uses vtable indirect call
    call_beep(beeper, 10);

    // Get the other beeper
    let beeper2 = get_beeper(true);
    call_beep(beeper2, 5);

    // One more beep to show we survived
    sys_beep(20);
    delay(30);
}
