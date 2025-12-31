//! Open Transport networking prelude.
//!
//! This module re-exports the most commonly used networking types for
//! TCP, UDP, and DNS using Open Transport.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox_core::prelude::net::*;
//!
//! let _ot = OpenTransport::init()?;
//! let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 80);
//! let stream = TcpStream::connect(addr)?;
//! ```

pub use crate::net::{
    // Initialization
    OpenTransport,
    // Error types
    OTError,
    OTResult,
    // Address types
    Ipv4Addr,
    SocketAddrV4,
    parse_ip,
    // TCP
    TcpListener,
    TcpStream,
    // UDP
    UdpSocket,
    // DNS
    DnsResolver,
    // Buffers
    RecvBuffer,
    SendBuffer,
};
