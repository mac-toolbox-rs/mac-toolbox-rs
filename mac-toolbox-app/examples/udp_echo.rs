//! UDP echo client example using the app framework with button control
//!
//! This demonstrates sending a UDP datagram, polling for a response, and displaying
//! the result with visual feedback in a Mac OS 9 window.
//!
//! ## Test Server
//! Run the UDP echo server on the host machine:
//!   cd test-servers
//!   uv run udp_echo.py
//!
//! ## Building
//!   just build-app-example udp_echo
//!   just release-app udp_echo

#![no_std]
#![no_main]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::controls::ControlHandle;
use mac_toolbox_core::net::{Ipv4Addr, SocketAddrV4};
use mac_toolbox_core::quickdraw::Rect;
use mac_toolbox_core::strings::pstr;
use mac_toolbox_macros::mac_main;

const MAX_RESPONSE_LEN: usize = 256;

struct UdpEchoApp {
    window: Option<WindowHandle>,
    send_button: Option<ControlHandle>,
    status_msg: &'static pstr,
    bytes_sent: Option<usize>,
    bytes_received: Option<usize>,
    response_text: Option<&'static pstr>,
}

impl UdpEchoApp {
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

            if let Some(sent) = self.bytes_sent {
                port.move_to(10, y);
                port.draw_string(format_bytes(sent, p!("Sent")));
                y += 20;
            }

            if let Some(received) = self.bytes_received {
                port.move_to(10, y);
                port.draw_string(format_bytes(received, p!("Received")));
                y += 20;
            }

            if let Some(response) = self.response_text {
                port.move_to(10, y);
                port.draw_string(p!("Echo Data:"));
                y += 15;
                port.move_to(20, y);
                port.draw_string(response);
            }

            if let Some(ref button) = self.send_button {
                button.draw();
            }
        }
    }

    fn send_udp_echo(&mut self, ctx: &mut NetCtx) {
        self.status_msg = p!("Creating UDP socket...");

        // Create UDP socket (bind to any port)
        let local_addr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0);
        let socket = match ctx.get::<OpenTransport>().udp_bind(local_addr) {
            Ok(s) => {
                self.status_msg = p!("Socket created!");
                sys_beep(15);
                s
            }
            Err(_) => {
                self.status_msg = p!("ERROR: Failed to create socket");
                sys_beep(30);
                return;
            }
        };

        // Server address (10.0.2.2:9000 - host address in SheepShaver)
        let server_addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 9000);

        // Message to send
        let message = b"Hello from Classic Mac OS!";

        // Send datagram
        self.status_msg = p!("Sending datagram to 10.0.2.2:9000...");
        match socket.send_to(message, server_addr) {
            Ok(n) => {
                self.bytes_sent = Some(n);
                self.status_msg = p!("Sent! Polling for response...");
                sys_beep(20);
            }
            Err(_) => {
                self.status_msg = p!("ERROR: Send failed");
                sys_beep(45);
                return;
            }
        }

        // Set non-blocking mode and poll for response
        socket.set_non_blocking(true);

        // Simple polling loop (max ~5 seconds)
        let mut received = false;
        for _ in 0..200 {
            if socket.has_data() {
                received = true;
                break;
            }
            // Small delay between polls
            for _ in 0..20000 {
                core::hint::black_box(());
            }
        }

        if !received {
            self.status_msg = p!("ERROR: No response received");
            sys_beep(50);
            return;
        }

        // Receive response
        let mut buf = [0u8; MAX_RESPONSE_LEN];
        match socket.recv_from(&mut buf) {
            Ok((n, from)) => {
                self.bytes_received = Some(n);

                // Check if data matches what we sent
                let matches = n == message.len() && &buf[..n] == message;

                if matches {
                    self.status_msg = p!("Success! Data matches!");
                    sys_beep(25);
                } else {
                    self.status_msg = p!("WARNING: Data mismatch!");
                    sys_beep(40);
                }

                // Store response text and sender address
                self.response_text = Some(bytes_to_pstr(&buf[..n]));

                // Verify sender (should be server)
                if from != server_addr {
                    self.status_msg = p!("WARNING: Unexpected sender!");
                }
            }
            Err(_) => {
                self.status_msg = p!("ERROR: Receive failed");
                sys_beep(50);
            }
        }
    }

    fn close_window(&mut self, ctx: &mut NetCtx) {
        // Clear button reference (controls auto-dispose with window)
        self.send_button = None;
        if let Some(window) = self.window.take() {
            ctx.get::<WindowManager>().close(window);
        }
    }
}

impl Application<NetworkManagers> for UdpEchoApp {
    fn new() -> Self {
        Self {
            window: None,
            send_button: None,
            status_msg: p!("Click 'Send UDP' to test echo"),
            bytes_sent: None,
            bytes_received: None,
            response_text: None,
        }
    }

    fn init(&mut self, ctx: &mut NetCtx) {
        // Create window
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let window = ctx.get::<WindowManager>().create(&bounds, p!("UDP Echo Test"), true);

        if let Some(ref window) = window {
            window.show();

            // Create "Send UDP" button centered near top of window
            // Rect::new(top, left, bottom, right)
            let button_rect = Rect::new(20, 165, 40, 265);
            self.send_button = ctx.get::<WindowManager>().create_button(window, &button_rect, p!("Send UDP"));

            // Initial draw
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(&window.id());
            port.erase_rect(&bounds.to_local());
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

                // Draw bytes sent
                if let Some(sent) = self.bytes_sent {
                    port.move_to(10, y);
                    port.draw_string(format_bytes(sent, p!("Sent")));
                    y += 20;
                }

                // Draw bytes received
                if let Some(received) = self.bytes_received {
                    port.move_to(10, y);
                    port.draw_string(format_bytes(received, p!("Received")));
                    y += 20;
                }

                // Draw echo data
                if let Some(response) = self.response_text {
                    port.move_to(10, y);
                    port.draw_string(p!("Echo Data:"));
                    y += 15;
                    port.move_to(20, y);
                    port.draw_string(response);
                }

                // Redraw button
                if let Some(ref button) = self.send_button {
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
                            if final_part != 0 && self.send_button.as_ref().map(|b| b.id()) == Some(hit.control) {
                                // Button was clicked - send UDP echo request
                                self.send_udp_echo(ctx);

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

// Helper function to convert bytes to a MacRoman Pascal string
fn bytes_to_pstr(bytes: &[u8]) -> &'static pstr {
    static mut RESPONSE_BUF: [u8; MAX_RESPONSE_LEN + 1] = [0; MAX_RESPONSE_LEN + 1];

    unsafe {
        let len = bytes.len().min(MAX_RESPONSE_LEN).min(255);

        // Set length byte
        RESPONSE_BUF[0] = len as u8;

        // Copy data (already MacRoman from UDP echo)
        for i in 0..len {
            RESPONSE_BUF[i + 1] = bytes[i];
        }

        pstr::from_bytes_unchecked(&RESPONSE_BUF)
    }
}

// Helper function to format byte count with label
fn format_bytes(count: usize, label: &pstr) -> &'static pstr {
    static mut BYTES_BUF: [u8; 100] = [0; 100];

    unsafe {
        let mut pos = 1; // Start after length byte

        // Copy label
        let label_bytes = label.as_bytes();
        for &b in label_bytes {
            BYTES_BUF[pos] = b;
            pos += 1;
        }

        // Add ": "
        BYTES_BUF[pos] = b':';
        pos += 1;
        BYTES_BUF[pos] = b' ';
        pos += 1;

        // Format count (assume it fits in u16 for simplicity)
        let len = format_u16(count as u16, &mut BYTES_BUF[pos..]);
        pos += len;

        // Add " bytes"
        for &b in b" bytes" {
            BYTES_BUF[pos] = b;
            pos += 1;
        }

        // Set length
        BYTES_BUF[0] = (pos - 1) as u8;

        pstr::from_bytes_unchecked(&BYTES_BUF)
    }
}

// Helper to format a u16 into a buffer, returns the number of bytes written
fn format_u16(mut n: u16, buf: &mut [u8]) -> usize {
    if n == 0 {
        buf[0] = b'0';
        return 1;
    }

    let mut digits = [0u8; 5]; // u16 max is 65535 (5 digits)
    let mut count = 0;

    while n > 0 {
        digits[count] = b'0' + (n % 10) as u8;
        n /= 10;
        count += 1;
    }

    // Reverse into buffer
    for i in 0..count {
        buf[i] = digits[count - 1 - i];
    }
    count
}

#[mac_main]
fn main() {
    AppBuilder::new().network().run::<UdpEchoApp>();
}
