//! UDP echo example using Open Transport
//!
//! This demonstrates sending and receiving UDP datagrams.
//! To test, run a UDP echo server on the host machine:
//!   nc -u -l 9000
//!
//! Build with: cargo build --example udp_echo --release

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_core::net::{Ipv4Addr, OpenTransport, SocketAddrV4, UdpSocket};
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

    // Short beep: OT initialized
    sys_beep(5);
    delay(15);

    // Create and bind a UDP socket to any available port
    let socket = match UdpSocket::new() {
        Ok(s) => s,
        Err(_) => {
            sys_beep(45); // Failed to create socket
            return;
        }
    };

    // Two beeps: socket created
    sys_beep(5);
    delay(10);
    sys_beep(5);
    delay(15);

    // Destination address (host machine)
    // Adjust for your network configuration
    let dest = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 9000);

    // Send a datagram
    let message = b"Hello UDP from Mac OS!";
    match socket.send_to(message, dest) {
        Ok(n) => {
            // Beep proportional to bytes sent
            let beeps = (n / 5).min(5).max(1);
            for _ in 0..beeps {
                sys_beep(3);
                delay(5);
            }
            delay(10);
        }
        Err(_) => {
            sys_beep(30); // Send failed
            delay(30);
            sys_beep(30);
            return;
        }
    }

    // Try to receive a response (with timeout via non-blocking)
    socket.set_non_blocking(true);

    // Poll for data a few times
    let mut received = false;
    for _ in 0..20 {
        if socket.has_data() {
            let mut buf = [0u8; 256];
            match socket.recv_from(&mut buf) {
                Ok((n, _sender)) if n > 0 => {
                    // Received data!
                    received = true;
                    // Three quick beeps for success
                    sys_beep(5);
                    delay(8);
                    sys_beep(5);
                    delay(8);
                    sys_beep(5);
                    delay(15);
                    break;
                }
                _ => {}
            }
        }
        delay(5); // Wait ~83ms per iteration
    }

    if !received {
        // No response received (expected if no echo server running)
        sys_beep(15);
        delay(15);
    }

    // Test broadcast address constant
    let broadcast = Ipv4Addr::BROADCAST;
    if broadcast.octets() == [255, 255, 255, 255] {
        sys_beep(5); // Constant is correct
        delay(10);
    }

    // Test localhost constant
    let localhost = Ipv4Addr::LOCALHOST;
    if localhost.octets() == [127, 0, 0, 1] {
        sys_beep(5); // Constant is correct
        delay(10);
    }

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
