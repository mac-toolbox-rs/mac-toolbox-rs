//! Network subsystem - TCP, UDP, DNS networking.
//!
//! Access via `ctx.get::<OpenTransport>()`.

use crate::manager::{AppContextBase, HasSubsystem, OpenTransport};
use mac_toolbox_core::net::{DnsResolver, Ipv4Addr, OTResult, SocketAddrV4, TcpListener, TcpStream, UdpSocket};

/// Network subsystem for TCP, UDP, and DNS operations.
///
/// Access via `ctx.get::<OpenTransport>()`.
///
/// # Example
///
/// ```rust,ignore
/// // Create a TCP connection
/// let stream = ctx.get::<OpenTransport>().tcp_connect(addr)?;
///
/// // Create a UDP socket
/// let socket = ctx.get::<OpenTransport>().udp_bind(addr)?;
///
/// // Resolve a hostname
/// let ip = ctx.get::<OpenTransport>().dns_lookup("example.com")?;
/// ```
pub struct Network<'a> {
    _ctx: &'a AppContextBase,
}

impl<'a> Network<'a> {
    pub(crate) fn new(ctx: &'a mut AppContextBase) -> Self {
        Self { _ctx: ctx }
    }

    /// Create a TCP connection to a remote address.
    #[inline]
    pub fn tcp_connect(&self, addr: SocketAddrV4) -> OTResult<TcpStream> {
        TcpStream::connect(addr)
    }

    /// Create a TCP listener bound to a local address.
    #[inline]
    pub fn tcp_listen(&self, addr: SocketAddrV4) -> OTResult<TcpListener> {
        TcpListener::bind(addr)
    }

    /// Create a UDP socket bound to a local address.
    #[inline]
    pub fn udp_bind(&self, addr: SocketAddrV4) -> OTResult<UdpSocket> {
        UdpSocket::bind(addr)
    }

    /// Resolve a hostname to an IP address using DNS.
    #[inline]
    pub fn dns_lookup(&self, hostname: &str) -> OTResult<Ipv4Addr> {
        DnsResolver::new()?.resolve_one(hostname)
    }
}

impl HasSubsystem for OpenTransport {
    type Subsystem<'a> = Network<'a>;

    fn subsystem(ctx: &mut AppContextBase) -> Network<'_> {
        Network::new(ctx)
    }
}
