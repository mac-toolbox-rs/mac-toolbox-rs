//! TCP client example using the app framework with button control
//!
//! This demonstrates connecting to a TCP server, sending data, and receiving a response,
//! with a button to trigger the request and visual feedback in a Mac OS 9 window.
//!
//! ## Test Server
//! Run the TCP echo server on the host machine:
//!   cd test-servers
//!   uv run tcp_echo.py
//!
//! ## Building
//!   just build-app-example tcp_client
//!   just release-app tcp_client

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::controls::ControlHandle;
use mac_toolbox_core::net::{Ipv4Addr, SocketAddrV4};
use mac_toolbox_core::quickdraw::Rect;
use mac_toolbox_core::strings::{pstr, Pstr255};
use mac_toolbox_macros::mac_main;

const MAX_RESPONSE_LEN: usize = 200;

struct TcpClientApp {
    window: Option<WindowHandle>,
    send_button: Option<ControlHandle>,
    response_text: Option<Pstr255>,
    status_msg: &'static pstr,
}

impl TcpClientApp {
    fn redraw_window(&self, ctx: &mut NetCtx) {
        if let Some(ref window) = self.window {
            let bounds = ctx.screen_bounds().inset_by(50, 50).to_local();
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(&window.id());

            port.erase_rect(&bounds);
            port.text_size(12);
            port.move_to(10, 70);
            port.draw_string(self.status_msg);

            if let Some(ref response) = self.response_text {
                port.move_to(10, 100);
                port.draw_string(p!("Response (MacRoman):"));
                port.move_to(10, 120);
                port.draw_string(response);
            }

            if let Some(ref button) = self.send_button {
                button.draw();
            }
        }
    }

    fn send_tcp_request(&mut self, ctx: &mut NetCtx) {
        self.status_msg = p!("Connecting to 10.0.2.2:8080...");

        // Connect to server (10.0.2.2:8080 - host address in SheepShaver)
        let server_addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 8080);

        let stream = match ctx.get::<OpenTransport>().tcp_connect(server_addr) {
            Ok(s) => {
                self.status_msg = p!("Connected! Sending message...");
                sys_beep(15);
                s
            }
            Err(_) => {
                self.status_msg = p!("ERROR: Connection failed");
                sys_beep(30);
                return;
            }
        };

        // Send a message
        let message = b"Hello from Classic Mac OS!\r\n";

        match stream.send_all(message) {
            Ok(_) => {
                self.status_msg = p!("Sent! Waiting for response...");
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

        // Simple polling loop (max ~5 seconds with longer delays)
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

        // Receive response
        let mut buf = [0u8; 256];
        match stream.recv(&mut buf) {
            Ok(n) if n > 0 => {
                // Convert received bytes to MacRoman Pascal string
                self.response_text = Some(bytes_to_pstr(&buf[..n]));
                self.status_msg = p!("Response received!");
                sys_beep(25);
            }
            Ok(_) => {
                self.status_msg = p!("Connection closed by server");
                sys_beep(40);
            }
            Err(_) => {
                self.status_msg = p!("ERROR: Receive failed");
                sys_beep(50);
            }
        }

        // Graceful shutdown
        let _ = stream.shutdown();
        sys_beep(5);
    }

    fn close_window(&mut self, ctx: &mut NetCtx) {
        // Clear button reference (controls auto-dispose with window)
        self.send_button = None;
        if let Some(window) = self.window.take() {
            ctx.get::<WindowManager>().close(window);
        }
    }
}

impl Application<NetworkManagers> for TcpClientApp {
    fn new() -> Self {
        Self {
            window: None,
            send_button: None,
            response_text: None,
            status_msg: p!("Click 'Send Request' to test TCP"),
        }
    }

    fn init(&mut self, ctx: &mut NetCtx) {
        // Create window
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let window = ctx.get::<WindowManager>().create(&bounds, p!("TCP Client"), true);

        if let Some(ref window) = window {
            window.show();

            // Create "Send Request" button centered near top of window
            // Rect::new(top, left, bottom, right)
            let button_rect = Rect::new(20, 150, 40, 270);
            self.send_button = ctx.get::<WindowManager>().create_button(window, &button_rect, p!("Send Request"));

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

                // Draw response text if available
                if let Some(ref response) = self.response_text {
                    port.move_to(10, 100);
                    port.draw_string(p!("Response (MacRoman):"));

                    // Draw response text with word wrapping
                    let y = 120;
                    port.move_to(10, y);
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
                                // Button was clicked - send TCP request
                                self.send_tcp_request(ctx);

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

/// What came back, as a Pascal string to draw (the bytes are MacRoman
/// already, since the echo is what was sent).
fn bytes_to_pstr(bytes: &[u8]) -> Pstr255 {
    Pstr255::from_content(&bytes[..bytes.len().min(MAX_RESPONSE_LEN)])
}

#[mac_main]
fn main() {
    AppBuilder::new().network().run::<TcpClientApp>();
}

// A program without std, to show the framework's own networking
// (`mac_toolbox_core::net`, Open Transport and MacTCP), which only such a
// program has. With the feature `std` a program uses `std::net` instead
// (mac-toolbox's examples/net_window.rs, mac-toolbox-app's examples/std_demo.rs).
#[cfg(feature = "std")]
compile_error!(
    "this example shows mac_toolbox_core::net, which exists only without the feature `std`; \
     a program with std uses std::net (see mac-toolbox's examples/net_window.rs)"
);
