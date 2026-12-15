//! Network address types.
//!
//! This module provides Rust-friendly wrappers for Open Transport
//! address types, particularly IPv4 socket addresses.

use crate::sys;
use core::fmt;

/// IPv4 address represented as 4 bytes.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Ipv4Addr {
    octets: [u8; 4],
}

impl Ipv4Addr {
    /// Create a new IPv4 address from octets.
    #[inline]
    pub const fn new(a: u8, b: u8, c: u8, d: u8) -> Self {
        Self {
            octets: [a, b, c, d],
        }
    }

    /// Create from a 32-bit host value (network byte order).
    #[inline]
    pub const fn from_bits(bits: u32) -> Self {
        Self {
            octets: bits.to_be_bytes(),
        }
    }

    /// Get the address as a 32-bit value (network byte order).
    #[inline]
    pub const fn to_bits(self) -> u32 {
        u32::from_be_bytes(self.octets)
    }

    /// Get the octets of the address.
    #[inline]
    pub const fn octets(&self) -> [u8; 4] {
        self.octets
    }

    /// The unspecified address (0.0.0.0).
    pub const UNSPECIFIED: Self = Self::new(0, 0, 0, 0);

    /// The localhost address (127.0.0.1).
    pub const LOCALHOST: Self = Self::new(127, 0, 0, 1);

    /// The broadcast address (255.255.255.255).
    pub const BROADCAST: Self = Self::new(255, 255, 255, 255);
}

impl From<[u8; 4]> for Ipv4Addr {
    #[inline]
    fn from(octets: [u8; 4]) -> Self {
        Self { octets }
    }
}

impl From<Ipv4Addr> for [u8; 4] {
    #[inline]
    fn from(addr: Ipv4Addr) -> [u8; 4] {
        addr.octets
    }
}

impl From<u32> for Ipv4Addr {
    #[inline]
    fn from(bits: u32) -> Self {
        Self::from_bits(bits)
    }
}

impl From<Ipv4Addr> for u32 {
    #[inline]
    fn from(addr: Ipv4Addr) -> u32 {
        addr.to_bits()
    }
}

impl fmt::Debug for Ipv4Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c, d] = self.octets;
        write!(f, "{}.{}.{}.{}", a, b, c, d)
    }
}

impl fmt::Display for Ipv4Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c, d] = self.octets;
        write!(f, "{}.{}.{}.{}", a, b, c, d)
    }
}

/// IPv4 socket address (IP address + port).
///
/// This wraps the Open Transport `InetAddress` structure.
#[derive(Clone, Copy)]
pub struct SocketAddrV4 {
    pub(crate) inner: sys::InetAddress,
}

impl SocketAddrV4 {
    /// Create a new socket address from IP and port.
    ///
    /// This directly initializes the InetAddress structure without calling
    /// OTInitInetAddress, which allows us to avoid linking OpenTptInternetLib
    /// for basic TCP/UDP operations.
    pub fn new(ip: Ipv4Addr, port: u16) -> Self {
        // AF_INET = 2 for TCP/IP addresses
        Self::from_raw(ip.to_bits(), port)
    }

    /// Create from raw components.
    ///
    /// # Safety
    /// The caller must ensure values are in correct byte order.
    pub const fn from_raw(host: u32, port: u16) -> Self {
        Self {
            inner: sys::InetAddress {
                fAddressType: 2, // AF_INET
                fPort: port,
                fHost: host,
                fUnused: [0; 8],
            },
        }
    }

    /// Get the IP address.
    #[inline]
    pub fn ip(&self) -> Ipv4Addr {
        Ipv4Addr::from_bits(self.inner.fHost)
    }

    /// Set the IP address.
    #[inline]
    pub fn set_ip(&mut self, ip: Ipv4Addr) {
        self.inner.fHost = ip.to_bits();
    }

    /// Get the port number.
    #[inline]
    pub fn port(&self) -> u16 {
        self.inner.fPort
    }

    /// Set the port number.
    #[inline]
    pub fn set_port(&mut self, port: u16) {
        self.inner.fPort = port;
    }

    /// Get a pointer to the inner structure for FFI.
    #[inline]
    #[allow(dead_code)]
    pub(crate) fn as_ptr(&self) -> *const sys::InetAddress {
        &self.inner
    }

    /// Get a mutable pointer to the inner structure for FFI.
    #[inline]
    pub(crate) fn as_mut_ptr(&mut self) -> *mut sys::InetAddress {
        &mut self.inner
    }

    /// Get the size of the address structure.
    #[inline]
    pub(crate) const fn size() -> usize {
        core::mem::size_of::<sys::InetAddress>()
    }
}

impl Default for SocketAddrV4 {
    fn default() -> Self {
        Self::new(Ipv4Addr::UNSPECIFIED, 0)
    }
}

impl PartialEq for SocketAddrV4 {
    fn eq(&self, other: &Self) -> bool {
        self.inner.fHost == other.inner.fHost && self.inner.fPort == other.inner.fPort
    }
}

impl Eq for SocketAddrV4 {}

impl fmt::Debug for SocketAddrV4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.ip(), self.port())
    }
}

impl fmt::Display for SocketAddrV4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.ip(), self.port())
    }
}

/// Convert IP address string to host value.
///
/// Parses a dotted-decimal IP address string (e.g., "192.168.1.1")
/// and returns the 32-bit host value in network byte order.
pub fn parse_ip(s: &str) -> Option<Ipv4Addr> {
    let mut octets = [0u8; 4];
    let mut parts = s.split('.');

    for octet in &mut octets {
        let part = parts.next()?;
        *octet = parse_u8(part)?;
    }

    // Ensure no extra parts
    if parts.next().is_some() {
        return None;
    }

    Some(Ipv4Addr::new(octets[0], octets[1], octets[2], octets[3]))
}

/// Parse a u8 from a string slice.
fn parse_u8(s: &str) -> Option<u8> {
    if s.is_empty() || s.len() > 3 {
        return None;
    }

    let mut result: u16 = 0;
    for c in s.bytes() {
        if !c.is_ascii_digit() {
            return None;
        }
        result = result * 10 + (c - b'0') as u16;
        if result > 255 {
            return None;
        }
    }

    Some(result as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ipv4_addr() {
        let addr = Ipv4Addr::new(192, 168, 1, 1);
        assert_eq!(addr.octets(), [192, 168, 1, 1]);
    }

    #[test]
    fn test_parse_ip() {
        assert_eq!(
            parse_ip("192.168.1.1"),
            Some(Ipv4Addr::new(192, 168, 1, 1))
        );
        assert_eq!(parse_ip("0.0.0.0"), Some(Ipv4Addr::UNSPECIFIED));
        assert_eq!(parse_ip("127.0.0.1"), Some(Ipv4Addr::LOCALHOST));
        assert_eq!(parse_ip("invalid"), None);
        assert_eq!(parse_ip("256.0.0.0"), None);
    }
}
