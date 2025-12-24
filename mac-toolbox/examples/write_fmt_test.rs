//! write_fmt isolation test
//!
//! Tests calling write_fmt through the Write vtable directly
//! to isolate whether the issue is write_fmt vs the write! macro.
//!
//! Build with: cargo build --example write_fmt_test --release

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

/// Call write_fmt through vtable with a simple string (no formatting args)
#[inline(never)]
fn write_fmt_simple(writer: &mut dyn Write) {
    // This calls write_fmt through the vtable, but with NO arguments
    // The format string has no placeholders, so no Argument structs are created
    let _ = writer.write_fmt(format_args!("Hello"));
}

#[inline(never)]
fn get_writer(buf: &mut SimpleBuffer) -> &mut dyn Write {
    buf
}

#[mac_main]
fn main() {
    // Beep 1: Started
    sys_beep(10);
    delay(30);

    let mut buffer = SimpleBuffer::new();
    let writer = get_writer(&mut buffer);

    // Beep 2: About to call write_fmt
    sys_beep(10);
    delay(30);

    // Call write_fmt with NO arguments (just a literal string)
    write_fmt_simple(writer);

    // Beep 3: Survived write_fmt call
    sys_beep(10);
    delay(30);

    if buffer.len() > 0 {
        // Beep 4: Data was written
        sys_beep(20);
        delay(30);
    }

    // Final beep
    sys_beep(30);
    delay(30);
}
