//! Binary format helpers for big-endian serialization.

use std::io::{self, Write};

/// Extension trait for writing big-endian values.
pub trait WriteBigEndian: Write {
    fn write_u8(&mut self, v: u8) -> io::Result<()> {
        self.write_all(&[v])
    }

    fn write_i16(&mut self, v: i16) -> io::Result<()> {
        self.write_all(&v.to_be_bytes())
    }

    fn write_u16(&mut self, v: u16) -> io::Result<()> {
        self.write_all(&v.to_be_bytes())
    }

    fn write_u24(&mut self, v: u32) -> io::Result<()> {
        let bytes = v.to_be_bytes();
        self.write_all(&bytes[1..4]) // Write only the lower 24 bits
    }

    fn write_i32(&mut self, v: i32) -> io::Result<()> {
        self.write_all(&v.to_be_bytes())
    }

    fn write_u32(&mut self, v: u32) -> io::Result<()> {
        self.write_all(&v.to_be_bytes())
    }

    fn write_zeroes(&mut self, count: usize) -> io::Result<()> {
        for _ in 0..count {
            self.write_all(&[0])?;
        }
        Ok(())
    }

    /// Write a Pascal string (length byte followed by string bytes).
    fn write_pstring(&mut self, s: &str) -> io::Result<()> {
        let bytes = s.as_bytes();
        if bytes.len() > 255 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Pascal string too long (max 255 bytes)",
            ));
        }
        self.write_u8(bytes.len() as u8)?;
        self.write_all(bytes)
    }
}

impl<W: Write> WriteBigEndian for W {}
