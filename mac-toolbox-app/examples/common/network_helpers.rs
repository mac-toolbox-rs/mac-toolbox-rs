//! Shared utilities for network examples using the app framework.
//!
//! This module provides common state management and formatting functions
//! for the OpenTransport networking examples.

#![allow(dead_code)]
#![forbid(unsafe_code)]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::net::SocketAddrV4;
use core::fmt::Write;

use mac_toolbox_core::strings::{pstr, Pstr255};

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
    pub fn draw_status(&self, ctx: &mut NetCtx, window: WindowId) {
        let mut windows = ctx.get::<WindowManager>();
        let port = windows.set_port(&window);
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

/// Format a socket address as a Pascal string.
///
/// Returns a string in the format "192.168.1.1:8080".
pub fn format_addr(addr: SocketAddrV4) -> Pstr255 {
    let [a, b, c, d] = addr.ip().octets();
    let mut text = Pstr255::new();
    let _ = write!(text, "{}.{}.{}.{}:{}", a, b, c, d, addr.port());
    text
}

/// Format a byte count as a Pascal string.
///
/// Returns a string like "Received 1234 bytes".
pub fn format_bytes(count: usize) -> Pstr255 {
    let mut text = Pstr255::new();
    let _ = write!(text, "Received {} byte{}", count, if count == 1 { "" } else { "s" });
    text
}
