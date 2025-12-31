//! DNS resolver using Open Transport Internet Services.
//!
//! This module provides hostname resolution and reverse DNS lookups
//! using the Open Transport DNS API.

use super::error::{OTError, OTResult};
use super::types::Ipv4Addr;
use crate::collections::{HVec, StringHandle};
use crate::sys;

// Manual extern declaration for OTOpenInternetServicesPriv.
// The Classic Mac OS headers declare OTOpenInternetServices, but the
// OpenTptInternetLib library exports OTOpenInternetServicesPriv instead.
// This is Apple's internal naming convention - the public API macros in
// the headers call the Priv version internally.
extern "C" {
    fn OTOpenInternetServicesPriv(
        cfig: sys::OTConfigurationRef,
        oflag: sys::OTOpenFlags,
        err: *mut sys::OSStatus,
    ) -> sys::InetSvcRef;
}

/// The default path for Internet Services.
/// This is "tcp" which opens the TCP/IP provider.
const INET_SERVICES_PATH: &[u8] = b"tcp\0";

/// DNS resolver for hostname lookups.
///
/// The `DnsResolver` uses Open Transport's Internet Services to perform
/// DNS queries. It can resolve hostnames to IP addresses and perform
/// reverse lookups.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_core::net::{OpenTransport, DnsResolver};
///
/// let _ot = OpenTransport::init()?;
/// let resolver = DnsResolver::new()?;
///
/// // Resolve a hostname
/// let addrs = resolver.resolve("www.example.com")?;
/// let guard = addrs.lock();
/// for addr in guard.iter() {
///     // Use the address...
/// }
/// ```
pub struct DnsResolver {
    svc: sys::InetSvcRef,
}

impl DnsResolver {
    /// Create a new DNS resolver.
    ///
    /// This opens a connection to the Internet Services provider.
    ///
    /// # Errors
    ///
    /// - `OTError::NotInitialized` - Open Transport not initialized
    /// - `OTError::OutOfMemory` - Insufficient memory
    pub fn new() -> OTResult<Self> {
        // Create a configuration for TCP/IP services
        let config = unsafe {
            sys::OTCreateConfiguration(INET_SERVICES_PATH.as_ptr() as *const i8)
        };

        if config.is_null() {
            return Err(OTError::BadName);
        }

        let mut err: sys::OSStatus = 0;

        // Use OTOpenInternetServicesPriv - the actual symbol exported by the library
        let svc = unsafe {
            OTOpenInternetServicesPriv(
                config,
                0, // flags
                &mut err,
            )
        };

        if svc.is_null() || err != 0 {
            return Err(if err != 0 {
                OTError::from_os_status(err)
            } else {
                OTError::OutOfMemory
            });
        }

        Ok(Self { svc })
    }

    /// Resolve a hostname to IP addresses.
    ///
    /// Returns a handle-based vector of IPv4 addresses for the given hostname.
    /// The list may contain multiple addresses if the hostname has
    /// multiple A records.
    ///
    /// # Errors
    ///
    /// - `OTError::BadName` - The hostname is invalid
    /// - `OTError::HostUnreachable` - DNS lookup failed
    pub fn resolve(&self, hostname: &str) -> OTResult<HVec<Ipv4Addr>> {
        // Prepare the hostname as a null-terminated string
        let mut name_buf = [0u8; 256];
        let name_len = hostname.len().min(254);
        name_buf[..name_len].copy_from_slice(&hostname.as_bytes()[..name_len]);
        name_buf[name_len] = 0;

        // Prepare the result buffer
        let mut host_info: sys::InetHostInfo = unsafe { core::mem::zeroed() };

        let status = unsafe {
            sys::OTInetStringToAddress(self.svc, name_buf.as_ptr() as *mut i8, &mut host_info)
        };

        OTError::check_status(status)?;

        // Extract addresses from the result into an HVec
        let mut addrs = HVec::new();
        for i in 0..10 {
            // InetHostInfo has up to 10 addresses
            let addr = host_info.addrs[i];
            if addr == 0 {
                break;
            }
            addrs.push(Ipv4Addr::from_bits(addr));
        }

        if addrs.is_empty() {
            return Err(OTError::HostUnreachable);
        }

        Ok(addrs)
    }

    /// Resolve a hostname to a single IP address.
    ///
    /// Returns the first address found for the hostname.
    /// Use [`resolve`](DnsResolver::resolve) if you need all addresses.
    pub fn resolve_one(&self, hostname: &str) -> OTResult<Ipv4Addr> {
        let addrs = self.resolve(hostname)?;
        let guard = addrs.lock();
        guard.first().copied().ok_or(OTError::HostUnreachable)
    }

    /// Perform a reverse DNS lookup.
    ///
    /// Returns the hostname associated with the given IP address
    /// as a handle-based string.
    ///
    /// # Errors
    ///
    /// - `OTError::BadAddress` - The address has no PTR record
    pub fn reverse_lookup(&self, ip: Ipv4Addr) -> OTResult<StringHandle> {
        let mut name_buf = [0u8; 256];

        let status = unsafe {
            sys::OTInetAddressToName(self.svc, ip.to_bits(), name_buf.as_mut_ptr() as *mut i8)
        };

        OTError::check_status(status)?;

        // Find the null terminator
        let len = name_buf.iter().position(|&c| c == 0).unwrap_or(0);

        // Create a StringHandle from the bytes
        // StringHandle stores MacRoman strings, but DNS names are ASCII which is compatible
        StringHandle::try_from_macroman(&name_buf[..len]).map_err(|_| OTError::OutOfMemory)
    }

    /// Parse an IP address string.
    ///
    /// Converts a dotted-decimal IP address string (e.g., "192.168.1.1")
    /// to an `Ipv4Addr`. This is a local operation and does not use DNS.
    pub fn parse_ip(&self, s: &str) -> Option<Ipv4Addr> {
        super::types::parse_ip(s)
    }

    /// Format an IP address as a fixed-size buffer.
    ///
    /// Writes the dotted-decimal representation of the IP address
    /// into the provided buffer and returns the number of bytes written.
    /// The buffer should be at least 15 bytes (for "255.255.255.255").
    ///
    /// This is a local operation and does not use DNS.
    pub fn format_ip(&self, ip: Ipv4Addr, buf: &mut [u8]) -> usize {
        let [a, b, c, d] = ip.octets();
        let mut pos = 0;

        pos += write_u8(a, &mut buf[pos..]);
        buf[pos] = b'.';
        pos += 1;
        pos += write_u8(b, &mut buf[pos..]);
        buf[pos] = b'.';
        pos += 1;
        pos += write_u8(c, &mut buf[pos..]);
        buf[pos] = b'.';
        pos += 1;
        pos += write_u8(d, &mut buf[pos..]);

        pos
    }
}

/// Write a u8 as decimal digits to a buffer. Returns bytes written.
fn write_u8(val: u8, buf: &mut [u8]) -> usize {
    if val >= 100 {
        buf[0] = b'0' + val / 100;
        buf[1] = b'0' + (val / 10) % 10;
        buf[2] = b'0' + val % 10;
        3
    } else if val >= 10 {
        buf[0] = b'0' + val / 10;
        buf[1] = b'0' + val % 10;
        2
    } else {
        buf[0] = b'0' + val;
        1
    }
}

impl Drop for DnsResolver {
    fn drop(&mut self) {
        if !self.svc.is_null() {
            unsafe {
                sys::OTCloseProvider(self.svc);
            }
        }
    }
}
