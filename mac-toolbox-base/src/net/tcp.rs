//! TCP stream and listener types.
//!
//! This module provides TCP networking types for Open Transport:
//! - [`TcpStream`]: A connected TCP socket for bidirectional communication
//! - [`TcpListener`]: A TCP socket listening for incoming connections

use super::endpoint::{Endpoint, T_LISTEN, T_DISCONNECT, T_ORDREL};
use super::error::{OTError, OTResult};
use super::buffer::CallRequest;
use super::types::SocketAddrV4;

/// A TCP stream connected to a remote host.
///
/// A `TcpStream` represents a bidirectional TCP connection. Data can be
/// sent and received using the [`send`](TcpStream::send) and
/// [`recv`](TcpStream::recv) methods.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_core::net::{OpenTransport, TcpStream, SocketAddrV4, Ipv4Addr};
///
/// let _ot = OpenTransport::init()?;
///
/// // Connect to a server
/// let addr = SocketAddrV4::new(Ipv4Addr::new(192, 168, 1, 1), 80);
/// let stream = TcpStream::connect(addr)?;
///
/// // Send an HTTP request
/// stream.send(b"GET / HTTP/1.0\r\n\r\n")?;
///
/// // Receive the response
/// let mut buf = [0u8; 4096];
/// let n = stream.recv(&mut buf)?;
/// ```
pub struct TcpStream {
    endpoint: Endpoint,
    peer_addr: SocketAddrV4,
}

impl TcpStream {
    /// Connect to a remote address.
    ///
    /// This creates a new TCP connection to the specified address.
    /// The connection is established synchronously before returning.
    ///
    /// # Errors
    ///
    /// - `OTError::ConnectionRefused` - The remote host refused the connection
    /// - `OTError::HostUnreachable` - The remote host is unreachable
    /// - `OTError::TimedOut` - The connection attempt timed out
    pub fn connect(addr: SocketAddrV4) -> OTResult<Self> {
        crate::main_thread::assert_main("net::TcpStream::connect");
        let endpoint = Endpoint::open_tcp()?;

        // Bind to any local address
        endpoint.bind(None, 0)?;

        // Set up the connection request
        let mut call = CallRequest::to_addr(addr);

        // Connect to the remote host
        let status = unsafe {
            crate::sys::OTConnect(
                endpoint.as_ref(),
                call.as_mut_ptr(),
                core::ptr::null_mut(), // we don't need the returned call info
            )
        };

        // Handle TLOOK - there might be a pending event
        if status == -3158 {
            // kOTLookErr = -3158
            let event = endpoint.look();
            if event == T_DISCONNECT {
                // Connection was refused
                return Err(OTError::ConnectionRefused);
            }
        }

        OTError::check_status(status)?;

        Ok(Self {
            endpoint,
            peer_addr: addr,
        })
    }

    /// Create a TcpStream from an already-connected endpoint.
    ///
    /// Used internally by TcpListener::accept.
    pub(crate) fn from_endpoint(endpoint: Endpoint, peer_addr: SocketAddrV4) -> Self {
        Self { endpoint, peer_addr }
    }

    /// Send data over the connection.
    ///
    /// Returns the number of bytes sent. This may be less than the
    /// buffer length if the send buffer is full.
    ///
    /// # Errors
    ///
    /// - `OTError::ConnectionReset` - The connection was reset by the peer
    /// - `OTError::FlowControl` - The send buffer is full (non-blocking mode)
    pub fn send(&self, data: &[u8]) -> OTResult<usize> {
        if data.is_empty() {
            return Ok(0);
        }

        let result = unsafe {
            crate::sys::OTSnd(
                self.endpoint.as_ref(),
                data.as_ptr() as *mut core::ffi::c_void,
                data.len() as crate::sys::OTByteCount,
                0, // flags (0 = normal data)
            )
        };

        // Check for events that require attention
        if result == -3158 {
            // kOTLookErr
            let event = self.endpoint.look();
            if event == T_DISCONNECT {
                return Err(OTError::ConnectionReset);
            }
            if event == T_ORDREL {
                return Err(OTError::ConnectionClosing);
            }
        }

        OTError::check(result).map(|n| n as usize)
    }

    /// Send all data over the connection.
    ///
    /// This repeatedly calls send until all data has been sent.
    ///
    /// # Errors
    ///
    /// Same as [`send`](TcpStream::send).
    pub fn send_all(&self, mut data: &[u8]) -> OTResult<()> {
        while !data.is_empty() {
            let n = self.send(data)?;
            data = &data[n..];
        }
        Ok(())
    }

    /// Receive data from the connection.
    ///
    /// Returns the number of bytes received: what has arrived, up to the
    /// size of `buf`. A blocking stream (the default) waits until there is
    /// something, giving time to other programs meanwhile. Returns 0 if the
    /// peer has closed the connection, and also when a non-blocking stream
    /// has nothing to read.
    ///
    /// # Errors
    ///
    /// - `OTError::ConnectionReset` - The connection was reset by the peer
    /// - `OTError::NoData` - No data available (non-blocking mode)
    pub fn recv(&self, buf: &mut [u8]) -> OTResult<usize> {
        if buf.is_empty() {
            return Ok(0);
        }

        // A blocking OTRcv does not return until the whole buffer is full
        // or the connection ends, however much has arrived. To return what
        // there is, as the name promises, a blocking stream asks without
        // blocking and waits here until something comes.
        let blocking = self.endpoint.is_blocking();
        if blocking {
            self.endpoint.set_non_blocking();
        }
        let mut flags: crate::sys::OTFlags = 0;
        let result = loop {
            let result = unsafe {
                crate::sys::OTRcv(
                    self.endpoint.as_ref(),
                    buf.as_mut_ptr() as *mut core::ffi::c_void,
                    buf.len() as crate::sys::OTByteCount,
                    &mut flags,
                )
            };
            if blocking && result == -3162 {
                // kOTNoDataErr
                super::idle();
                continue;
            }
            break result;
        };
        if blocking {
            self.endpoint.set_blocking();
        }

        // Check for events that require attention
        if result == -3158 {
            // kOTLookErr
            let event = self.endpoint.look();
            if event == T_DISCONNECT {
                return Err(OTError::ConnectionReset);
            }
            if event == T_ORDREL {
                // Orderly disconnect - receive the peer's FIN and send our own
                unsafe {
                    crate::sys::OTRcvOrderlyDisconnect(self.endpoint.as_ref());
                    // Complete the TCP half-close by sending our FIN
                    crate::sys::OTSndOrderlyDisconnect(self.endpoint.as_ref());
                }
                return Ok(0);
            }
        }

        // NoData error means no data available - return 0
        if result == -3162 {
            // kOTNoDataErr
            return Ok(0);
        }

        OTError::check(result).map(|n| n as usize)
    }

    /// Initiate an orderly shutdown of the connection.
    ///
    /// This sends a FIN to the peer, indicating no more data will be sent.
    /// The connection can still receive data until the peer also shuts down.
    pub fn shutdown(&self) -> OTResult<()> {
        let status = unsafe { crate::sys::OTSndOrderlyDisconnect(self.endpoint.as_ref()) };
        OTError::check_status(status)
    }

    /// Forcibly close the connection.
    ///
    /// This sends a RST to the peer and immediately closes the connection.
    /// Any pending data may be lost.
    pub fn abort(&self) -> OTResult<()> {
        let status = unsafe {
            crate::sys::OTSndDisconnect(
                self.endpoint.as_ref(),
                core::ptr::null_mut(), // no call to reject
            )
        };
        OTError::check_status(status)
    }

    /// Get the address of the remote peer.
    #[inline]
    pub fn peer_addr(&self) -> SocketAddrV4 {
        self.peer_addr
    }

    /// Get the local address.
    pub fn local_addr(&self) -> OTResult<SocketAddrV4> {
        self.endpoint.local_addr()
    }

    /// Check if data is available to read.
    pub fn has_data(&self) -> bool {
        self.endpoint.count_data_bytes().map(|n| n > 0).unwrap_or(false)
    }

    /// Get the number of bytes available to read.
    pub fn available(&self) -> OTResult<usize> {
        self.endpoint.count_data_bytes()
    }

    /// Set the connection to non-blocking mode.
    pub fn set_non_blocking(&self, non_blocking: bool) {
        if non_blocking {
            self.endpoint.set_non_blocking();
        } else {
            self.endpoint.set_blocking();
        }
    }
}

/// A TCP listener bound to a local address.
///
/// A `TcpListener` listens for incoming TCP connections on a specific
/// address and port. Use [`accept`](TcpListener::accept) to wait for
/// and accept incoming connections.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_core::net::{OpenTransport, TcpListener, TcpStream, SocketAddrV4, Ipv4Addr};
///
/// let _ot = OpenTransport::init()?;
///
/// // Listen on port 8080
/// let addr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 8080);
/// let listener = TcpListener::bind(addr)?;
///
/// // Accept connections
/// loop {
///     let (stream, peer_addr) = listener.accept()?;
///     // Handle the connection...
/// }
/// ```
pub struct TcpListener {
    endpoint: Endpoint,
    local_addr: SocketAddrV4,
}

impl TcpListener {
    /// Bind to a local address and start listening.
    ///
    /// The `qlen` parameter specifies the maximum number of pending
    /// connections in the listen queue. A reasonable default is 5.
    ///
    /// # Errors
    ///
    /// - `OTError::AddressInUse` - The address is already in use
    /// - `OTError::AccessDenied` - Permission denied (e.g., privileged port)
    pub fn bind(addr: SocketAddrV4) -> OTResult<Self> {
        Self::bind_with_backlog(addr, 5)
    }

    /// Bind with a specific backlog (queue length).
    pub fn bind_with_backlog(addr: SocketAddrV4, qlen: u32) -> OTResult<Self> {
        crate::main_thread::assert_main("net::TcpListener::bind");
        let endpoint = Endpoint::open_tcp()?;

        // Bind to the specified address with listen queue
        let mut bind_addr = addr;
        let local_addr = endpoint.bind(Some(&mut bind_addr), qlen)?;

        Ok(Self {
            endpoint,
            local_addr,
        })
    }

    /// Accept an incoming connection.
    ///
    /// This blocks until a connection is available (in blocking mode).
    /// Returns the connected stream and the peer's address.
    ///
    /// # Errors
    ///
    /// - `OTError::NoData` - No connection pending (non-blocking mode)
    pub fn accept(&self) -> OTResult<(TcpStream, SocketAddrV4)> {
        // Wait for a connection indication
        let mut call = CallRequest::empty();
        call.prepare_for_recv();

        let status = unsafe {
            crate::sys::OTListen(
                self.endpoint.as_ref(),
                call.as_mut_ptr(),
            )
        };

        OTError::check_status(status)?;

        // Create a new endpoint for the accepted connection
        let accepted = Endpoint::open_tcp()?;
        accepted.bind(None, 0)?;

        // Accept the connection on the new endpoint
        let accept_status = unsafe {
            crate::sys::OTAccept(
                self.endpoint.as_ref(),
                accepted.as_ref(),
                call.as_mut_ptr(),
            )
        };

        // Handle potential events
        if accept_status == -3158 {
            // kOTLookErr
            let event = self.endpoint.look();
            if event == T_DISCONNECT {
                // The client disconnected before we could accept
                return Err(OTError::ConnectionReset);
            }
            if event == T_LISTEN {
                // Another connection arrived - retry the accept
                // For now, just return an error
                return Err(OTError::LookRequired);
            }
        }

        OTError::check_status(accept_status)?;

        let peer_addr = call.peer_addr();
        Ok((TcpStream::from_endpoint(accepted, peer_addr), peer_addr))
    }

    /// Get the local address this listener is bound to.
    #[inline]
    pub fn local_addr(&self) -> SocketAddrV4 {
        self.local_addr
    }

    /// Set the listener to non-blocking mode.
    pub fn set_non_blocking(&self, non_blocking: bool) {
        if non_blocking {
            self.endpoint.set_non_blocking();
        } else {
            self.endpoint.set_blocking();
        }
    }

    /// Check if there's a pending connection.
    pub fn has_pending(&self) -> bool {
        let event = self.endpoint.look();
        event == T_LISTEN
    }
}
