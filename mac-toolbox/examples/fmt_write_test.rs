//! core::fmt::Write vtable test (simplified)
//!
//! This tests that the `core::fmt::Write` trait works correctly through
//! vtable indirect calls on Classic Mac OS.
//!
//! SIMPLIFIED VERSION: Calls write_str directly instead of using write! macro
//! to isolate whether the issue is the Write vtable itself or the formatting
//! machinery's nested vtables.
//!
//! Build with: cargo build --example fmt_write_test --release

#![no_std]
#![no_main]

use core::fmt::Write;
use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

/// A simple buffer that implements core::fmt::Write
struct SimpleBuffer {
    buf: [u8; 64],
    pos: usize,
}

impl SimpleBuffer {
    const fn new() -> Self {
        Self {
            buf: [0; 64],
            pos: 0,
        }
    }

    fn len(&self) -> usize {
        self.pos
    }
}

impl Write for SimpleBuffer {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for byte in s.bytes() {
            if self.pos < self.buf.len() {
                self.buf[self.pos] = byte;
                self.pos += 1;
            }
        }
        Ok(())
    }
}

/// Use trait object to force vtable usage
/// The #[inline(never)] prevents the compiler from devirtualizing the call
#[inline(never)]
fn write_to_buffer(writer: &mut dyn Write) {
    // Direct call to write_str through the Write vtable
    // This avoids the write! macro and its nested trait objects
    let _ = writer.write_str("Hello");
}

/// Get a writer as a trait object based on runtime condition
/// This prevents the optimizer from knowing the concrete type at compile time
#[inline(never)]
fn get_writer(buf: &mut SimpleBuffer) -> &mut dyn Write {
    buf
}

#[mac_main]
fn main() {
    // Beep 1: Program started
    sys_beep(10);
    delay(30);

    let mut buffer = SimpleBuffer::new();

    // Get the buffer as a trait object - this creates a fat pointer with vtable
    let writer = get_writer(&mut buffer);

    // Beep 2: About to call through vtable
    sys_beep(10);
    delay(30);

    // This call goes through the Write vtable (direct write_str call)
    // If vtable relocation is broken, this will crash
    write_to_buffer(writer);

    // Beep 3: Survived the vtable call!
    sys_beep(10);
    delay(30);

    // Verify something was written to the buffer
    if buffer.len() > 0 {
        // Beep 4: Success - data was actually written
        sys_beep(20);
        delay(30);
    }

    // Final long beep to indicate complete success
    sys_beep(30);
}
