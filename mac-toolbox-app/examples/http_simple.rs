//! HTTP client example using the app framework with button control
//!
//! This demonstrates downloading an HTTP response, parsing headers, and displaying
//! the result with visual feedback in a Mac OS 9 window.
//!
//! ## Test Server
//! Run the HTTP server on the host machine:
//!   cd test-servers
//!   uv run http_simple.py
//!
//! ## Building
//!   just build-app-example http_simple
//!   just release-app http_simple

#![no_std]
#![no_main]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::controls::ControlHandle;
use mac_toolbox_core::net::{Ipv4Addr, SocketAddrV4};
use mac_toolbox_core::quickdraw::Rect;
use mac_toolbox_core::strings::pstr;
use mac_toolbox_macros::mac_main;

const MAX_RESPONSE_LEN: usize = 2048;
const MAX_PREVIEW_LEN: usize = 200;

struct HttpApp {
    window: Option<WindowHandle>,
    download_button: Option<ControlHandle>,
    status_msg: &'static pstr,
    http_status: Option<&'static pstr>,
    content_length: Option<&'static pstr>,
    body_preview: Option<&'static pstr>,
}

impl HttpApp {
    fn redraw_window(&self, ctx: &mut NetCtx) {
        if let Some(ref window) = self.window {
            let bounds = ctx.screen_bounds().inset_by(50, 50).to_local();
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(&window.id());

            port.erase_rect(&bounds);
            port.text_size(12);
            port.move_to(10, 70);
            port.draw_string(self.status_msg);

            let mut y = 100;

            if let Some(status) = self.http_status {
                port.move_to(10, y);
                port.draw_string(p!("Status:"));
                y += 15;
                port.move_to(20, y);
                port.draw_string(status);
                y += 20;
            }

            if let Some(len) = self.content_length {
                port.move_to(10, y);
                port.draw_string(p!("Content-Length:"));
                y += 15;
                port.move_to(20, y);
                port.draw_string(len);
                y += 20;
            }

            // Draw body preview
            if let Some(preview) = self.body_preview {
                port.move_to(10, y);
                port.draw_string(p!("Body Preview:"));
                y += 15;
                port.move_to(20, y);
                port.draw_string(preview);
            }

            if let Some(ref button) = self.download_button {
                button.draw();
            }
        }
    }

    fn download_http(&mut self, ctx: &mut NetCtx) {
        self.status_msg = p!("Connecting to 10.0.2.2:8080...");

        // Connect to HTTP server (10.0.2.2:8080 - host address in SheepShaver)
        let server_addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 8080);

        let stream = match ctx.get::<OpenTransport>().tcp_connect(server_addr) {
            Ok(s) => {
                self.status_msg = p!("Connected! Sending GET request...");
                sys_beep(15);
                s
            }
            Err(_) => {
                self.status_msg = p!("ERROR: Connection failed");
                sys_beep(30);
                return;
            }
        };

        // Send HTTP GET request
        let request = b"GET / HTTP/1.0\r\n\r\n";

        match stream.send_all(request) {
            Ok(_) => {
                self.status_msg = p!("Request sent! Waiting for response...");
                sys_beep(20);
            }
            Err(_) => {
                self.status_msg = p!("ERROR: Send failed");
                sys_beep(45);
                return;
            }
        }

        // Set non-blocking mode and poll for data
        stream.set_non_blocking(true);

        // Simple polling loop (max ~5 seconds)
        let mut received = false;
        for _ in 0..200 {
            if stream.has_data() {
                received = true;
                break;
            }
            // Small delay between polls
            for _ in 0..20000 {
                core::hint::black_box(());
            }
        }

        if !received {
            self.status_msg = p!("ERROR: No data received");
            sys_beep(50);
            let _ = stream.shutdown();
            return;
        }

        // Receive response (accumulate all data)
        let mut response_buf = [0u8; MAX_RESPONSE_LEN];
        let mut total_received = 0;

        loop {
            match stream.recv(&mut response_buf[total_received..]) {
                Ok(n) if n > 0 => {
                    total_received += n;
                    if total_received >= MAX_RESPONSE_LEN {
                        break; // Buffer full
                    }
                    // Check if more data available
                    if !stream.has_data() {
                        // Small delay before checking again
                        for _ in 0..10000 {
                            core::hint::black_box(());
                        }
                        if !stream.has_data() {
                            break; // No more data
                        }
                    }
                }
                Ok(_) => break, // Connection closed
                Err(_) => {
                    // In non-blocking mode, NoData is expected
                    break;
                }
            }
        }

        // Graceful shutdown
        let _ = stream.shutdown();

        if total_received == 0 {
            self.status_msg = p!("ERROR: No data received");
            sys_beep(50);
            return;
        }

        // Parse HTTP response
        self.parse_http_response(&response_buf[..total_received]);
        self.status_msg = p!("Response received and parsed!");
        sys_beep(25);
    }

    fn parse_http_response(&mut self, data: &[u8]) {
        // Find header/body split (\r\n\r\n)
        let mut header_end = 0;
        for i in 0..data.len().saturating_sub(3) {
            if data[i] == b'\r'
                && data[i + 1] == b'\n'
                && data[i + 2] == b'\r'
                && data[i + 3] == b'\n'
            {
                header_end = i;
                break;
            }
        }

        if header_end == 0 {
            self.http_status = Some(p!("ERROR: Invalid HTTP response"));
            return;
        }

        let headers = &data[..header_end];
        let body_start = header_end + 4;
        let body = if body_start < data.len() {
            &data[body_start..]
        } else {
            &[]
        };

        // Parse status line (first line)
        let mut line_end = 0;
        for i in 0..headers.len().saturating_sub(1) {
            if headers[i] == b'\r' && headers[i + 1] == b'\n' {
                line_end = i;
                break;
            }
        }

        if line_end > 0 {
            self.http_status = Some(status_to_pstr(&headers[..line_end]));
        }

        // Parse Content-Length header
        let content_length_prefix = b"Content-Length:";
        if let Some(pos) = find_subsequence(headers, content_length_prefix) {
            let value_start = pos + content_length_prefix.len();
            // Skip whitespace
            let mut start = value_start;
            while start < headers.len() && (headers[start] == b' ' || headers[start] == b'\t') {
                start += 1;
            }
            // Find end of line
            let mut end = start;
            while end < headers.len() && headers[end] != b'\r' && headers[end] != b'\n' {
                end += 1;
            }
            if end > start {
                self.content_length = Some(content_length_to_pstr(&headers[start..end]));
            }
        }

        // Store body preview (with control chars replaced by spaces)
        if !body.is_empty() {
            let preview_len = body.len().min(MAX_PREVIEW_LEN);
            self.body_preview = Some(body_to_pstr(&body[..preview_len]));
        }
    }

    fn close_window(&mut self, ctx: &mut NetCtx) {
        // Clear button reference (controls auto-dispose with window)
        self.download_button = None;
        if let Some(window) = self.window.take() {
            ctx.get::<WindowManager>().close(window);
        }
    }
}

impl Application<NetworkManagers> for HttpApp {
    fn new() -> Self {
        Self {
            window: None,
            download_button: None,
            status_msg: p!("Click 'Download' to fetch HTTP"),
            http_status: None,
            content_length: None,
            body_preview: None,
        }
    }

    fn init(&mut self, ctx: &mut NetCtx) {
        // Create window
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let window = ctx.get::<WindowManager>().create(&bounds, p!("HTTP Client"), true);

        if let Some(ref window) = window {
            window.show();

            // Create "Download" button centered near top of window
            // Rect::new(top, left, bottom, right)
            let button_rect = Rect::new(20, 170, 40, 260);
            self.download_button = ctx.get::<WindowManager>().create_button(window, &button_rect, p!("Download"));

            // Initial draw
            let local_bounds = bounds.to_local();
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(&window.id());
            port.erase_rect(&local_bounds);
        }

        self.window = window;
    }

    fn update(&mut self, event: Event, ctx: &mut NetCtx) -> Command {
        match event {
            Event::Update(id) => {
                // Safety check: only update if window still exists
                if self.window.is_none() || self.window.as_ref().map(|w| w.id()) != Some(id) {
                    return Command::None;
                }

                let bounds = ctx.screen_bounds().inset_by(50, 50).to_local();
                let mut windows = ctx.get::<WindowManager>();
                let port = windows.set_port(&id);
                port.erase_rect(&bounds);

                // Draw status message
                port.text_size(12);
                port.move_to(10, 70);
                port.draw_string(self.status_msg);

                let mut y = 100;

                // Draw HTTP status
                if let Some(status) = self.http_status {
                    port.move_to(10, y);
                    port.draw_string(p!("Status:"));
                    y += 15;
                    port.move_to(20, y);
                    port.draw_string(status);
                    y += 20;
                }

                // Draw Content-Length
                if let Some(len) = self.content_length {
                    port.move_to(10, y);
                    port.draw_string(p!("Content-Length:"));
                    y += 15;
                    port.move_to(20, y);
                    port.draw_string(len);
                    y += 20;
                }

                // Draw body preview
                if let Some(preview) = self.body_preview {
                    port.move_to(10, y);
                    port.draw_string(p!("Body Preview:"));
                    y += 15;
                    port.move_to(20, y);
                    port.draw_string(preview);
                }

                // Redraw button
                if let Some(ref button) = self.download_button {
                    button.draw();
                }

                Command::None
            }

            Event::MouseDown(event) => {
                let part = event.find_window();

                // Check if button was clicked
                if let WindowPart::Content(id) = part {
                    if self.window.as_ref().map(|w| w.id()) == Some(id) {
                        // Convert global to local coordinates
                        let local_pt = event.location().to_local();

                        // Check if a control was hit using find_control
                        if let Some(hit) = ctx.get::<WindowManager>().find_control(&id, local_pt) {
                            // Track the control click
                            let final_part = hit.track(local_pt);

                            // Check if it was our button and tracking completed
                            if final_part != 0 && self.download_button.as_ref().map(|b| b.id()) == Some(hit.control) {
                                // Button was clicked - download HTTP response
                                self.download_http(ctx);

                                // Force immediate window redraw to show results
                                self.redraw_window(ctx);
                                return Command::None;
                            }
                        }
                    }
                }

                // Handle default window behavior (select, drag, close)
                if let DefaultBehaviorResult::CloseRequested(id) = part.default_behavior(&event, &ctx.drag_bounds()) {
                    // Check if this is our window
                    if self.window.as_ref().map(|w| w.id()) == Some(id) {
                        self.close_window(ctx);
                        return Command::Quit;
                    }
                }

                Command::None
            }

            Event::KeyDown(event) => {
                // Handle Cmd+Q to quit
                if event.modifiers().command() && (event.char_code() == b'q' || event.char_code() == b'Q') {
                    self.close_window(ctx);
                    return Command::Quit;
                }
                Command::None
            }

            _ => Command::None,
        }
    }
}

// Helper functions to convert bytes to MacRoman Pascal strings.
// Each field needs its own static buffer since they're all displayed simultaneously.

fn status_to_pstr(bytes: &[u8]) -> &'static pstr {
    static mut STATUS_BUF: [u8; 128] = [0; 128];
    unsafe {
        let len = bytes.len().min(127);
        STATUS_BUF[0] = len as u8;
        for i in 0..len {
            STATUS_BUF[i + 1] = bytes[i];
        }
        pstr::from_bytes_unchecked(&STATUS_BUF)
    }
}

fn content_length_to_pstr(bytes: &[u8]) -> &'static pstr {
    static mut LENGTH_BUF: [u8; 64] = [0; 64];
    unsafe {
        let len = bytes.len().min(63);
        LENGTH_BUF[0] = len as u8;
        for i in 0..len {
            LENGTH_BUF[i + 1] = bytes[i];
        }
        pstr::from_bytes_unchecked(&LENGTH_BUF)
    }
}

/// Convert body bytes to a Pascal string for display.
/// Replaces control characters (including \r and \n) with spaces
/// since DrawString renders them as boxes.
fn body_to_pstr(bytes: &[u8]) -> &'static pstr {
    static mut BODY_BUF: [u8; MAX_PREVIEW_LEN + 1] = [0; MAX_PREVIEW_LEN + 1];
    unsafe {
        let len = bytes.len().min(MAX_PREVIEW_LEN).min(255);
        BODY_BUF[0] = len as u8; // Pascal string length byte
        for i in 0..len {
            let b = bytes[i];
            // Replace control characters with spaces for clean display
            BODY_BUF[i + 1] = if b < 0x20 { b' ' } else { b };
        }
        pstr::from_bytes_unchecked(&BODY_BUF)
    }
}

// Helper function to find a subsequence in a byte slice
fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if needle.len() > haystack.len() {
        return None;
    }

    for i in 0..=(haystack.len() - needle.len()) {
        let mut found = true;
        for j in 0..needle.len() {
            if haystack[i + j] != needle[j] {
                found = false;
                break;
            }
        }
        if found {
            return Some(i);
        }
    }
    None
}

#[mac_main]
fn main() {
    AppBuilder::new().network().run::<HttpApp>();
}
