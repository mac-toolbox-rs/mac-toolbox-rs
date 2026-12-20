//! DNS lookup example using Open Transport
//!
//! This demonstrates resolving hostnames to IP addresses using
//! Open Transport's Internet Services.
//!
//! Build with: cargo build --example dns_lookup --release

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_core::net::{DnsResolver, OpenTransport};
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

    // Create DNS resolver
    let resolver = match DnsResolver::new() {
        Ok(r) => r,
        Err(_) => {
            sys_beep(45); // Error creating resolver
            return;
        }
    };

    // Two beeps: resolver created
    sys_beep(5);
    delay(10);
    sys_beep(5);
    delay(15);

    // Resolve a hostname
    // Using example.com which should always resolve
    let addrs = match resolver.resolve("example.com") {
        Ok(a) => a,
        Err(_) => {
            sys_beep(30); // DNS lookup failed
            delay(30);
            sys_beep(30);
            return;
        }
    };

    // Three beeps: lookup successful
    sys_beep(5);
    delay(8);
    sys_beep(5);
    delay(8);
    sys_beep(5);
    delay(15);

    // Beep once for each address found (up to 5)
    {
        let count = addrs.len().min(5);
        for _ in 0..count {
            sys_beep(10);
            delay(15);
        }
    }

    // Try a reverse lookup on the first address
    {
        // A copy of the first address: the lookup allocates, so no lock is
        // held across it.
        if let Some(ip) = addrs.get(0) {
            match resolver.reverse_lookup(ip) {
                Ok(_hostname) => {
                    // Reverse lookup successful - pattern of beeps
                    sys_beep(3);
                    delay(5);
                    sys_beep(3);
                    delay(5);
                    sys_beep(3);
                    delay(5);
                    sys_beep(10);
                    delay(15);
                }
                Err(_) => {
                    // Reverse lookup failed (common - many IPs don't have PTR records)
                    sys_beep(20);
                    delay(15);
                }
            }
        }
    }

    // Test parsing a dotted-decimal IP address
    if let Some(ip) = resolver.parse_ip("192.168.1.1") {
        let octets = ip.octets();
        if octets[0] == 192 && octets[1] == 168 && octets[2] == 1 && octets[3] == 1 {
            sys_beep(5); // Parse successful
            delay(10);
        }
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
