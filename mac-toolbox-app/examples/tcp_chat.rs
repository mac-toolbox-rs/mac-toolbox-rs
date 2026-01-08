//! TCP chat example using the app framework with bidirectional communication
//!
//! This demonstrates connecting to a TCP REPL server, sending commands via keyboard,
//! and receiving responses in real-time with visual feedback in a Mac OS 9 window.
//!
//! ## Test Server
//! Run the TCP REPL server on the host machine:
//!   cd test-servers
//!   uv run tcp_repl.py
//!
//! ## Building
//!   just build-app-example tcp_chat
//!   just release-app tcp_chat
//!
//! ## Usage
//! - Type text and press Enter to send
//! - Backspace to delete last character
//! - Cmd+Q to quit

#![no_std]
#![no_main]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::net::{Ipv4Addr, SocketAddrV4, TcpStream};
use mac_toolbox_core::strings::pstr;
use mac_toolbox_macros::mac_main;

const MAX_MESSAGES: usize = 12;
const MAX_MESSAGE_LEN: usize = 60;
const MAX_INPUT_LEN: usize = 50;
const RECV_BUF_SIZE: usize = 1024;

struct TcpChatApp {
    window: Option<WindowHandle>,
    stream: Option<TcpStream>,
    messages: [Option<&'static pstr>; MAX_MESSAGES],
    message_count: usize,
    input_buffer: [u8; MAX_INPUT_LEN],
    input_len: usize,
    recv_buffer: [u8; RECV_BUF_SIZE],
    recv_len: usize,
    status_msg: &'static pstr,
}

impl TcpChatApp {
    fn add_message(&mut self, msg: &'static pstr) {
        // Scroll messages if full
        if self.message_count >= MAX_MESSAGES {
            for i in 0..(MAX_MESSAGES - 1) {
                self.messages[i] = self.messages[i + 1];
            }
            self.messages[MAX_MESSAGES - 1] = Some(msg);
        } else {
            self.messages[self.message_count] = Some(msg);
            self.message_count += 1;
        }
    }

    fn send_input(&mut self) {
        if self.input_len == 0 {
            return;
        }

        if let Some(ref stream) = self.stream {
            // Add newline to input
            let mut send_buf = [0u8; MAX_INPUT_LEN + 1];
            for i in 0..self.input_len {
                send_buf[i] = self.input_buffer[i];
            }
            send_buf[self.input_len] = b'\n';

            // Send the line
            match stream.send_all(&send_buf[..self.input_len + 1]) {
                Ok(_) => {
                    // Show what we sent
                    let msg = bytes_to_pstr(&self.input_buffer[..self.input_len], p!("You: "));
                    self.add_message(msg);

                    // Clear input buffer
                    self.input_len = 0;
                }
                Err(_) => {
                    self.status_msg = p!("ERROR: Send failed");
                    sys_beep(50);
                }
            }
        }
    }

    fn process_received_line(&mut self, line: &[u8]) {
        if line.is_empty() {
            return;
        }

        // Display as "Server: <text>"
        let msg = bytes_to_pstr(line, p!("Server: "));
        self.add_message(msg);
    }

    fn poll_for_data(&mut self) {
        if let Some(ref stream) = self.stream {
            // Check if data available
            if !stream.has_data() {
                return;
            }

            // Receive into buffer
            let mut temp_buf = [0u8; 256];
            match stream.recv(&mut temp_buf) {
                Ok(n) if n > 0 => {
                    // Append to receive buffer
                    for i in 0..n {
                        if self.recv_len < RECV_BUF_SIZE {
                            self.recv_buffer[self.recv_len] = temp_buf[i];
                            self.recv_len += 1;
                        }
                    }

                    // Process complete lines (split on \n)
                    loop {
                        let mut line_end = None;
                        for i in 0..self.recv_len {
                            if self.recv_buffer[i] == b'\n' {
                                line_end = Some(i);
                                break;
                            }
                        }

                        if let Some(end) = line_end {
                            // Extract line (without \n)
                            let mut line = [0u8; MAX_MESSAGE_LEN];
                            let mut line_len = 0;
                            for i in 0..end {
                                if line_len < MAX_MESSAGE_LEN {
                                    // Strip \r if present
                                    if self.recv_buffer[i] != b'\r' {
                                        line[line_len] = self.recv_buffer[i];
                                        line_len += 1;
                                    }
                                }
                            }

                            // Process the line
                            self.process_received_line(&line[..line_len]);

                            // Remove line from buffer (including \n)
                            let remaining = self.recv_len - (end + 1);
                            for i in 0..remaining {
                                self.recv_buffer[i] = self.recv_buffer[end + 1 + i];
                            }
                            self.recv_len = remaining;
                        } else {
                            break; // No complete line
                        }
                    }
                }
                Ok(_) => {
                    // Connection closed
                    self.status_msg = p!("Connection closed by server");
                    self.stream = None;
                }
                Err(_) => {
                    // Error (in non-blocking mode, NoData is expected)
                }
            }
        }
    }

    fn close_window(&mut self, ctx: &mut NetCtx) {
        if let Some(window) = self.window.take() {
            ctx.get::<WindowManager>().close(window);
        }
    }
}

impl Application<NetworkManagers> for TcpChatApp {
    fn new() -> Self {
        Self {
            window: None,
            stream: None,
            messages: [None; MAX_MESSAGES],
            message_count: 0,
            input_buffer: [0; MAX_INPUT_LEN],
            input_len: 0,
            recv_buffer: [0; RECV_BUF_SIZE],
            recv_len: 0,
            status_msg: p!("Connecting..."),
        }
    }

    fn init(&mut self, ctx: &mut NetCtx) {
        // Create window
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let window = ctx.get::<WindowManager>().create(&bounds, p!("TCP Chat"), true);

        if let Some(ref window) = window {
            window.show();

            // Initial draw
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(&window.id());
            port.erase_rect(&bounds.to_local());
        }

        self.window = window;

        // Connect to server (10.0.2.2:8081 - host address in SheepShaver)
        let server_addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 8081);

        match ctx.get::<OpenTransport>().tcp_connect(server_addr) {
            Ok(stream) => {
                sys_beep(20);

                // Set non-blocking for idle polling
                stream.set_non_blocking(true);
                self.stream = Some(stream);
                self.status_msg = p!("Connected! Type and press Enter to send.");
            }
            Err(_) => {
                sys_beep(30);
                self.status_msg = p!("ERROR: Connection failed");
            }
        };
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

                port.text_size(12);

                // Draw status message at top
                port.move_to(10, 20);
                port.draw_string(self.status_msg);

                // Draw message history
                let mut y = 50;
                for msg_opt in &self.messages {
                    if let Some(msg) = msg_opt {
                        port.move_to(10, y);
                        port.draw_string(msg);
                        y += 15;
                    }
                }

                // Draw input prompt and current input
                let y = bounds.bottom() - 30;
                port.move_to(10, y);
                port.draw_string(p!("> "));

                // Draw input buffer as Pascal string
                let input_str = make_pstr_from_slice(&self.input_buffer[..self.input_len]);
                port.draw_string(input_str);

                // Draw cursor (simple underscore)
                port.draw_string(p!("_"));

                Command::None
            }

            Event::KeyDown(event) => {
                let char_code = event.char_code();

                // Handle Cmd+Q to quit
                if event.modifiers().command() && (char_code == b'q' || char_code == b'Q') {
                    self.close_window(ctx);
                    return Command::Quit;
                }

                match char_code {
                    b'\r' => {
                        // Enter - send input
                        self.send_input();
                    }
                    0x08 | 0x7F => {
                        // Backspace or Delete - remove last character
                        if self.input_len > 0 {
                            self.input_len -= 1;
                        }
                    }
                    c if c >= 0x20 && c < 0x7F => {
                        // Printable ASCII - add to input buffer
                        if self.input_len < MAX_INPUT_LEN {
                            self.input_buffer[self.input_len] = c;
                            self.input_len += 1;
                        }
                    }
                    _ => {
                        // Ignore other keys
                    }
                }

                // Window updates happen automatically via the event loop
                Command::None
            }

            Event::MouseDown(event) => {
                let part = event.find_window();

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

            _ => Command::None,
        }
    }

    fn idle(&mut self, _ctx: &mut NetCtx) {
        // Poll for incoming data
        self.poll_for_data();

        // Note: Window updates happen automatically via the event loop
    }
}

// Helper to create Pascal string from slice with prefix
fn bytes_to_pstr(bytes: &[u8], prefix: &pstr) -> &'static pstr {
    static mut MESSAGE_BUF: [u8; MAX_MESSAGE_LEN + 20] = [0; MAX_MESSAGE_LEN + 20];

    unsafe {
        let mut pos = 1; // Start after length byte

        // Copy prefix
        let prefix_bytes = prefix.as_bytes();
        for &b in prefix_bytes {
            MESSAGE_BUF[pos] = b;
            pos += 1;
        }

        // Copy message bytes
        let msg_len = bytes.len().min(MAX_MESSAGE_LEN);
        for i in 0..msg_len {
            MESSAGE_BUF[pos] = bytes[i];
            pos += 1;
        }

        // Set length
        MESSAGE_BUF[0] = (pos - 1) as u8;

        pstr::from_bytes_unchecked(&MESSAGE_BUF)
    }
}

// Helper to create Pascal string from slice (no prefix)
fn make_pstr_from_slice(bytes: &[u8]) -> &'static pstr {
    static mut INPUT_BUF: [u8; MAX_INPUT_LEN + 1] = [0; MAX_INPUT_LEN + 1];

    unsafe {
        let len = bytes.len().min(MAX_INPUT_LEN).min(255);

        // Set length byte
        INPUT_BUF[0] = len as u8;

        // Copy data
        for i in 0..len {
            INPUT_BUF[i + 1] = bytes[i];
        }

        pstr::from_bytes_unchecked(&INPUT_BUF)
    }
}

#[mac_main]
fn main() {
    AppBuilder::new().network().run::<TcpChatApp>();
}
