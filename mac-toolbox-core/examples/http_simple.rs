//! Simple HTTP download example using safe TcpStream API
//!
//! This example demonstrates the mac-toolbox-core networking API:
//! - TcpStream for TCP connections
//! - Automatic resource cleanup via RAII
//! - Type-safe error handling with OTResult

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_core::net::{Ipv4Addr, OTResult, OpenTransport, SocketAddrV4, TcpStream};
use mac_toolbox_core::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Initialize Open Transport
    let _ot = match OpenTransport::init() {
        Ok(ot) => ot,
        Err(_) => {
            sys_beep(60); // Long beep: OT init failed
            return;
        }
    };

    // Run download
    match download_simple() {
        Ok(()) => {
            // Two short beeps: success
            sys_beep(5);
            sys_beep(5);
        }
        Err(_) => {
            sys_beep(60); // Long beep: download failed
        }
    }

    // _ot drops here -> CloseOpenTransport called
}

fn download_simple() -> OTResult<()> {
    // Connect to server (10.0.2.2:8080 - host in SheepShaver/QEMU)
    let addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 8080);
    let stream = TcpStream::connect(addr)?;

    // Send HTTP request
    stream.send_all(b"GET / HTTP/1.0\r\nHost: localhost\r\n\r\n")?;

    // Receive response until EOF
    let mut buffer = [0u8; 256];
    loop {
        match stream.recv(&mut buffer) {
            Ok(0) => break, // EOF - connection closed
            Ok(_) => continue,
            Err(_) => break,
        }
    }

    // TcpStream drops here when function returns
    Ok(())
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
