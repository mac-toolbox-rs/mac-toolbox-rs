//! Shared utilities for network examples using the app framework.
//!
//! This module provides common state management and formatting functions
//! for the OpenTransport networking examples.

#![allow(dead_code)]

use core::fmt::Write;
use mac_toolbox_app::EventContext;
use mac_toolbox_core::net::SocketAddrV4;
use mac_toolbox_core::strings::pstr;
use mac_toolbox_core::windows::{WindowHandle, WindowId};

const MAX_STATUS_LINES: usize = 20;

/// Application state for network examples with status line display.
///
/// Stores a scrolling list of status messages that can be displayed in a window.
pub struct NetworkApp {
    pub window: Option<WindowHandle>,
    status_lines: [Option<&'static pstr>; MAX_STATUS_LINES],
    line_count: usize,
}

impl NetworkApp {
    /// Create a new network application state.
    pub fn new() -> Self {
        Self {
            window: None,
            status_lines: [None; MAX_STATUS_LINES],
            line_count: 0,
        }
    }

    /// Add a status line to the display.
    ///
    /// If the maximum number of lines is reached, earlier lines are kept
    /// and newer lines are not added. For scrolling behavior, use a
    /// ring buffer approach in the specific example.
    pub fn add_status(&mut self, line: &'static pstr) {
        if self.line_count < MAX_STATUS_LINES {
            self.status_lines[self.line_count] = Some(line);
            self.line_count += 1;
        }
    }

    /// Draw all status lines in the window.
    ///
    /// Renders text starting at position (10, 20) with 15px line spacing.
    pub fn draw_status(&self, ctx: &mut EventContext, window: WindowId) {
        let port = ctx.set_port(&window);
        port.text_size(12);

        for (i, line_opt) in self.status_lines.iter().enumerate() {
            if let Some(line) = line_opt {
                let y = 20 + (i as i16 * 15);
                port.move_to(10, y);
                port.draw_string(line);
            }
        }
    }

    /// Clear all status lines.
    pub fn clear_status(&mut self) {
        self.status_lines = [None; MAX_STATUS_LINES];
        self.line_count = 0;
    }
}

impl Default for NetworkApp {
    fn default() -> Self {
        Self::new()
    }
}

// Helper to convert u8 to ASCII digit
fn digit_to_ascii(d: u8) -> u8 {
    b'0' + d
}

// Helper to format a number into a buffer, returns the number of bytes written
fn format_u16(mut n: u16, buf: &mut [u8]) -> usize {
    if n == 0 {
        buf[0] = b'0';
        return 1;
    }

    let mut digits = [0u8; 5]; // u16 max is 65535 (5 digits)
    let mut count = 0;

    while n > 0 {
        digits[count] = digit_to_ascii((n % 10) as u8);
        n /= 10;
        count += 1;
    }

    // Reverse into buffer
    for i in 0..count {
        buf[i] = digits[count - 1 - i];
    }
    count
}

/// Format a socket address as a Pascal string.
///
/// Returns a string in the format "192.168.1.1:8080".
pub fn format_addr(addr: SocketAddrV4) -> &'static pstr {
    static mut ADDR_BUF: [u8; 256] = [0; 256];

    unsafe {
        let octets = addr.ip().octets();
        let port = addr.port();

        let mut pos = 1; // Start after length byte

        // Format each octet
        for (i, &octet) in octets.iter().enumerate() {
            let len = format_u16(octet as u16, &mut ADDR_BUF[pos..]);
            pos += len;
            if i < 3 {
                ADDR_BUF[pos] = b'.';
                pos += 1;
            }
        }

        // Add colon
        ADDR_BUF[pos] = b':';
        pos += 1;

        // Format port
        let len = format_u16(port, &mut ADDR_BUF[pos..]);
        pos += len;

        // Set length
        ADDR_BUF[0] = (pos - 1) as u8;

        pstr::from_bytes_unchecked(&ADDR_BUF)
    }
}

/// Format a byte count as a Pascal string.
///
/// Returns a string like "Received 1234 bytes".
pub fn format_bytes(count: usize) -> &'static pstr {
    static mut BYTES_BUF: [u8; 256] = [0; 256];

    unsafe {
        let msg = b"Received ";
        let mut pos = 1;

        // Copy "Received "
        for &b in msg {
            BYTES_BUF[pos] = b;
            pos += 1;
        }

        // Format count (assume it fits in u16 for simplicity)
        let len = format_u16(count as u16, &mut BYTES_BUF[pos..]);
        pos += len;

        // Add " byte" or " bytes"
        if count == 1 {
            for &b in b" byte" {
                BYTES_BUF[pos] = b;
                pos += 1;
            }
        } else {
            for &b in b" bytes" {
                BYTES_BUF[pos] = b;
                pos += 1;
            }
        }

        BYTES_BUF[0] = (pos - 1) as u8;

        pstr::from_bytes_unchecked(&BYTES_BUF)
    }
}
