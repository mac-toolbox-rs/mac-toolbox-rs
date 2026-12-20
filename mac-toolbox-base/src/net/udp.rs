//! UDP socket type.
//!
//! This module provides UDP datagram networking using Open Transport.

use crate::sys;
use super::endpoint::Endpoint;
use super::error::{OTError, OTResult};
use super::buffer::{UnitData, UnitDataRecv};
use super::types::SocketAddrV4;

/// A UDP socket for sending and receiving datagrams.
///
/// UDP is a connectionless protocol - each datagram is sent independently
/// and may arrive out of order or not at all. Use [`send_to`](UdpSocket::send_to)
/// to send datagrams to a specific address, and [`recv_from`](UdpSocket::recv_from)
/// to receive datagrams along with the sender's address.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_core::net::{OpenTransport, UdpSocket, SocketAddrV4, Ipv4Addr};
///
/// let _ot = OpenTransport::init()?;
///
/// // Bind to a local port
/// let local = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 5000);
/// let socket = UdpSocket::bind(local)?;
///
/// // Send a datagram
/// let dest = SocketAddrV4::new(Ipv4Addr::new(192, 168, 1, 1), 5001);
/// socket.send_to(b"Hello!", dest)?;
///
/// // Receive a datagram
/// let mut buf = [0u8; 1024];
/// let (n, sender) = socket.recv_from(&mut buf)?;
/// ```
pub struct UdpSocket {
    endpoint: Endpoint,
    local_addr: SocketAddrV4,
}

impl UdpSocket {
    /// Bind to a local address.
    ///
    /// This creates a UDP socket bound to the specified address.
    /// Use `Ipv4Addr::UNSPECIFIED` (0.0.0.0) to bind to all interfaces.
    /// Use port 0 to let the OS choose an available port.
    ///
    /// # Errors
    ///
    /// - `OTError::AddressInUse` - The address is already in use
    /// - `OTError::AccessDenied` - Permission denied (e.g., privileged port)
    pub fn bind(addr: SocketAddrV4) -> OTResult<Self> {
        crate::main_thread::assert_main("net::UdpSocket::bind");
        let endpoint = Endpoint::open_udp()?;

        // Bind to the specified address (qlen=0 for UDP)
        let mut bind_addr = addr;
        let local_addr = endpoint.bind(Some(&mut bind_addr), 0)?;

        Ok(Self {
            endpoint,
            local_addr,
        })
    }

    /// Create an unbound UDP socket.
    ///
    /// The socket will be bound to an ephemeral port when you first
    /// send data.
    pub fn new() -> OTResult<Self> {
        crate::main_thread::assert_main("net::UdpSocket::new");
        let endpoint = Endpoint::open_udp()?;

        // Bind to any address (let OS choose)
        let local_addr = endpoint.bind(None, 0)?;

        Ok(Self {
            endpoint,
            local_addr,
        })
    }

    /// Send a datagram to the specified address.
    ///
    /// Returns the number of bytes sent (should equal `data.len()` for UDP).
    ///
    /// # Errors
    ///
    /// - `OTError::NetworkUnreachable` - The network is unreachable
    /// - `OTError::HostUnreachable` - The destination host is unreachable
    pub fn send_to(&self, data: &[u8], addr: SocketAddrV4) -> OTResult<usize> {
        if data.is_empty() {
            return Ok(0);
        }

        let mut udata = UnitData::for_send(data, addr);

        let status = unsafe {
            sys::OTSndUData(
                self.endpoint.as_ref(),
                udata.as_mut_ptr(),
            )
        };

        // Check for unit data error from a previous send
        if status == -3158 {
            // kOTLookErr
            let event = self.endpoint.look();
            if event == super::endpoint::T_UDERR as i32 {
                // There was an error on a previous send - retrieve and return it
                let mut uderr: sys::TUDErr = unsafe { core::mem::zeroed() };
                unsafe { sys::OTRcvUDErr(self.endpoint.as_ref(), &mut uderr) };
                return Err(OTError::from_os_status(uderr.error));
            }
        }

        OTError::check_status(status)?;
        Ok(data.len())
    }

    /// Receive a datagram.
    ///
    /// Returns the number of bytes received and the sender's address.
    /// If the buffer is too small, the datagram is truncated.
    ///
    /// # Errors
    ///
    /// - `OTError::NoData` - No datagram available (non-blocking mode)
    pub fn recv_from(&self, buf: &mut [u8]) -> OTResult<(usize, SocketAddrV4)> {
        let mut udata = UnitDataRecv::with_capacity(buf.len());

        let mut flags: sys::OTFlags = 0;
        let status = unsafe {
            sys::OTRcvUData(
                self.endpoint.as_ref(),
                udata.as_mut_ptr(),
                &mut flags,
            )
        };

        // Check for unit data error
        if status == -3158 {
            // kOTLookErr
            let event = self.endpoint.look();
            if event == super::endpoint::T_UDERR as i32 {
                // There was an error on a previous send
                // Retrieve and discard it
                let mut uderr: sys::TUDErr = unsafe { core::mem::zeroed() };
                unsafe { sys::OTRcvUDErr(self.endpoint.as_ref(), &mut uderr) };
                // Return the error code
                return Err(OTError::from_os_status(uderr.error));
            }
        }

        OTError::check_status(status)?;

        // Copy received data to the user's buffer
        let len = udata.len().min(buf.len());
        buf[..len].copy_from_slice(&udata.as_slice()[..len]);

        Ok((len, udata.peer_addr()))
    }

    /// Get the local address this socket is bound to.
    #[inline]
    pub fn local_addr(&self) -> SocketAddrV4 {
        self.local_addr
    }

    /// Check if data is available to read.
    pub fn has_data(&self) -> bool {
        self.endpoint.count_data_bytes().map(|n| n > 0).unwrap_or(false)
    }

    /// Set the socket to non-blocking mode.
    pub fn set_non_blocking(&self, non_blocking: bool) {
        if non_blocking {
            self.endpoint.set_non_blocking();
        } else {
            self.endpoint.set_blocking();
        }
    }

    /// Enable or disable broadcast.
    ///
    /// When enabled, the socket can send datagrams to the broadcast address
    /// (255.255.255.255 or `Ipv4Addr::BROADCAST`).
    ///
    /// # Implementation Note
    ///
    /// On Classic Mac OS with OpenTransport, UDP broadcast support is typically
    /// enabled by default at the network layer. This method is provided for API
    /// compatibility with modern socket libraries, but currently does not perform
    /// any operation.
    ///
    /// Full implementation would require `OTOptionManagement` with `IP_BROADCAST`,
    /// but this adds significant complexity for minimal benefit since broadcasts
    /// generally work without explicit configuration.
    ///
    /// If you encounter issues with broadcast datagrams, verify that:
    /// - Your network configuration supports broadcast packets
    /// - The destination is actually a valid broadcast address
    /// - No firewall or network policy is blocking broadcast traffic
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox_core::net::{UdpSocket, SocketAddrV4, Ipv4Addr};
    ///
    /// let socket = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0))?;
    ///
    /// // Enable broadcast (no-op on Classic Mac OS, but included for API compat)
    /// socket.set_broadcast(true)?;
    ///
    /// // Send to broadcast address
    /// let broadcast_addr = SocketAddrV4::new(Ipv4Addr::BROADCAST, 5000);
    /// socket.send_to(b"Broadcast message", broadcast_addr)?;
    /// ```
    pub fn set_broadcast(&self, _broadcast: bool) -> OTResult<()> {
        // OpenTransport on Classic Mac OS typically allows broadcast datagrams
        // by default. Full implementation would require OTOptionManagement API
        // with IP_BROADCAST option, but this is complex and unnecessary for
        // most use cases.
        Ok(())
    }
}

impl Default for UdpSocket {
    fn default() -> Self {
        Self::new().expect("Failed to create UDP socket")
    }
}
