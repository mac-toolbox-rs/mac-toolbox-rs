//! core::fmt::Write vtable test (with write! macro)
//!
//! Tests the full formatting machinery.
//!
//! Build with: cargo build --example fmt_write_full --release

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
    call_count: u8,
}

impl SimpleBuffer {
    const fn new() -> Self {
        Self {
            buf: [0; 64],
            pos: 0,
            call_count: 0,
        }
    }

    fn len(&self) -> usize {
        self.pos
    }
}

impl Write for SimpleBuffer {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.call_count += 1;

        // Very simple: just one short beep to show we entered
        // If this works, the vtable call succeeded
        sys_beep(2);
        delay(5);

        for byte in s.bytes() {
            if self.pos < self.buf.len() {
                self.buf[self.pos] = byte;
                self.pos += 1;
            }
        }

        // Another beep to show we finished
        sys_beep(2);
        delay(5);
        Ok(())
    }
}

/// Use trait object to force vtable usage
#[inline(never)]
fn write_to_buffer(writer: &mut dyn Write, value: u32) {
    // Full test with format argument - this exposes the bug
    let _ = write!(writer, "Value: {}", value);
}

#[inline(never)]
fn get_writer(buf: &mut SimpleBuffer) -> &mut dyn Write {
    buf
}

/// Simple test: call write_str directly through vtable (no formatting)
/// Uses core::hint::black_box to prevent inlining/devirtualization
#[inline(never)]
fn write_simple(writer: &mut dyn Write) {
    // Force the writer through black_box to prevent devirtualization
    let writer = core::hint::black_box(writer);
    // This just calls write_str directly - no Arguments struct
    let _ = writer.write_str("Hello");
}

#[mac_main]
fn main() {
    // Beep 1: Started
    sys_beep(10);
    delay(30);

    let mut buffer = SimpleBuffer::new();

    // Beep 2: Buffer created
    sys_beep(10);
    delay(30);

    // First test: simple vtable dispatch (no formatting)
    {
        let writer = get_writer(&mut buffer);
        // Beep 3: Got writer
        sys_beep(10);
        delay(30);

        write_simple(writer);

        // Beep 4: Simple write completed
        sys_beep(10);
        delay(30);
    }

    // Reset buffer
    buffer.pos = 0;

    // Beep 5: About to try formatted write
    sys_beep(15);
    delay(30);

    // Second test: formatted write (uses Arguments struct)
    {
        let writer = get_writer(&mut buffer);
        // Beep 6: Got writer for formatted
        sys_beep(15);
        delay(30);

        write_to_buffer(writer, 42);

        // Beep 7: Formatted write completed
        sys_beep(15);
        delay(30);
    }

    // Final beeps
    if buffer.len() > 0 {
        sys_beep(20);
        delay(30);
    }

    sys_beep(30);
    delay(30);
}
