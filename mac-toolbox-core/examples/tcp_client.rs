//! TCP client example using Open Transport
//!
//! This demonstrates connecting to a TCP server and sending/receiving data.
//! To test, run a simple echo server on the host machine:
//!   nc -l 8080
//!
//! Build with: cargo build --example tcp_client --release

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_core::net::{Ipv4Addr, OpenTransport, SocketAddrV4, TcpStream};
use mac_toolbox_core::os::delay;
use mac_toolbox_core::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Initialize Open Transport
    let _ot = match OpenTransport::init() {
        Ok(ot) => ot,
        Err(_) => {
            sys_beep(60); // Error: long beep
            return;
        }
    };

    // Short beep: OT initialized successfully
    sys_beep(5);
    delay(15);

    // Connect to a server on the host machine
    // For SheepShaver, use the host's IP address (typically 10.0.2.2 or similar)
    // Adjust this address for your network configuration
    let server_addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 8080);

    let stream = match TcpStream::connect(server_addr) {
        Ok(s) => s,
        Err(_) => {
            sys_beep(30); // Connection failed
            delay(60);
            sys_beep(30);
            return;
        }
    };

    // Two beeps: connected!
    sys_beep(5);
    delay(10);
    sys_beep(5);
    delay(15);

    // Send a message
    let message = b"Hello from Classic Mac OS!\r\n";
    match stream.send(message) {
        Ok(_) => {
            sys_beep(5); // Send successful
            delay(15);
        }
        Err(_) => {
            sys_beep(45); // Send failed
            return;
        }
    }

    // Receive a response (if any)
    let mut buf = [0u8; 256];
    match stream.recv(&mut buf) {
        Ok(n) if n > 0 => {
            // Received data - beep once per byte (up to 5)
            let beeps = if n > 5 { 5 } else { n };
            for _ in 0..beeps {
                sys_beep(3);
                delay(8);
            }
        }
        Ok(_) => {
            // No data or connection closed
            sys_beep(10);
            delay(15);
        }
        Err(_) => {
            // Receive error (might be expected if no response)
            sys_beep(20);
            delay(15);
        }
    }

    // Graceful shutdown
    let _ = stream.shutdown();

    // Success - final long beep
    sys_beep(30);
    delay(60);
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
