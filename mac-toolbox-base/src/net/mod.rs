//! Open Transport and MacTCP networking for a program without std. (With the feature `std` this module is not there: such a program uses `std::net`, from any thread.)
//!
//! This module provides TCP/IP networking using Open Transport,
//! the modern networking API for Mac OS 8 and 9.
//!
//! # Overview
//!
//! Open Transport provides a STREAMS-based networking architecture
//! with support for TCP, UDP, and DNS. This module wraps the OT API
//! with safe, idiomatic Rust types.
//!
//! # Initialization
//!
//! Before using any networking functions, Open Transport must be
//! initialized. Use the [`OpenTransport`] guard to manage this:
//!
//! ```rust,ignore
//! use mac_toolbox_core::net::OpenTransport;
//!
//! fn main() {
//!     // Initialize Open Transport
//!     let _ot = OpenTransport::init().expect("Failed to initialize OT");
//!
//!     // Now you can use TcpStream, UdpSocket, etc.
//! }
//! ```
//!
//! # TCP Example
//!
//! ```rust,ignore
//! use mac_toolbox_core::net::{OpenTransport, TcpStream, SocketAddrV4, Ipv4Addr};
//!
//! let _ot = OpenTransport::init()?;
//!
//! // Connect to a server
//! let addr = SocketAddrV4::new(Ipv4Addr::new(192, 168, 1, 1), 80);
//! let stream = TcpStream::connect(addr)?;
//!
//! // Send data
//! stream.send(b"GET / HTTP/1.0\r\n\r\n")?;
//!
//! // Receive response
//! let mut buf = [0u8; 1024];
//! let n = stream.recv(&mut buf)?;
//! ```
//!
//! # UDP Example
//!
//! ```rust,ignore
//! use mac_toolbox_core::net::{OpenTransport, UdpSocket, SocketAddrV4, Ipv4Addr};
//!
//! let _ot = OpenTransport::init()?;
//!
//! // Bind to a local port
//! let socket = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 5000))?;
//!
//! // Send a datagram
//! let dest = SocketAddrV4::new(Ipv4Addr::new(192, 168, 1, 1), 5001);
//! socket.send_to(b"Hello!", dest)?;
//! ```

use crate::sys;

mod error;
pub use error::{OTError, OTResult};

mod types;
pub use types::{parse_ip, Ipv4Addr, SocketAddrV4};

mod buffer;
pub use buffer::{RecvBuffer, SendBuffer};

mod endpoint;

mod tcp;
pub use tcp::{TcpListener, TcpStream};

mod udp;
pub use udp::UdpSocket;

mod dns;
pub use dns::DnsResolver;

pub mod mactcp;

/// RAII guard for Open Transport initialization.
///
/// Open Transport must be initialized before any networking operations
/// can be performed. This guard initializes OT when created and
/// closes it when dropped.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_core::net::OpenTransport;
///
/// fn main() {
///     let _ot = OpenTransport::init().expect("Failed to init OT");
///     // Networking is now available
/// } // OT is automatically closed here
/// ```
///
/// # Thread Safety
///
/// Only one `OpenTransport` instance should exist at a time.
/// Creating multiple instances may lead to undefined behavior.
///
/// # Shutdown Ordering
///
/// **IMPORTANT**: On Classic Mac OS, OpenTransport must be shut down
/// before the application's event loop exits or windows are closed.
/// This is because OpenTransport integrates with the Mac OS event system
/// and notification manager.
///
/// Use [`shutdown()`](OpenTransport::shutdown) to explicitly close
/// OpenTransport before exiting. If not called explicitly, `Drop` will
/// close it automatically, but this may cause crashes if called during
/// event loop teardown.
///
/// # Example
///
/// ```rust,ignore
/// // In your quit handlers:
/// fn quit(&mut self) {
///     self.ot.take().map(|ot| ot.shutdown());  // Explicit shutdown
///     // Now safe to close windows and exit event loop
/// }
/// ```
pub struct OpenTransport {
    active: bool,
    _main_only: crate::main_thread::MainThreadOnly,
}

impl OpenTransport {
    /// Initialize Open Transport for application use.
    ///
    /// This must be called before using any other networking functions.
    /// Returns an error if Open Transport is not available or fails
    /// to initialize.
    ///
    /// # Errors
    ///
    /// - `OTError::NotInitialized` - OT not available on this system
    /// - `OTError::OutOfMemory` - Insufficient memory to initialize
    pub fn init() -> OTResult<Self> {
        crate::main_thread::assert_main("net::OpenTransport::init");
        // InitOpenTransport() is the base function exported by the library
        let status = unsafe { sys::InitOpenTransport() };

        if status != 0 {
            return Err(OTError::from_os_status(status));
        }

        // A program must close Open Transport before it ends, also when it
        // ends without dropping this value (a panic, exit_to_shell).
        unsafe { OT_OPEN = true };
        crate::processes::at_exit(close_at_exit);

        Ok(Self { active: true, _main_only: crate::main_thread::MainThreadOnly })
    }

    /// Explicitly shut down OpenTransport.
    ///
    /// This should be called before closing windows or exiting the event loop
    /// to ensure clean shutdown. After calling this method, the `OpenTransport`
    /// instance is consumed and cannot be used again.
    ///
    /// # Why This Matters
    ///
    /// OpenTransport on Classic Mac OS integrates with the event system and
    /// notification manager. Shutting it down during event loop teardown or
    /// after windows are closed can cause crashes. Always call `shutdown()`
    /// in your quit handlers before closing windows.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // In close handler:
    /// if let Some(ot) = self.ot.take() {
    ///     ot.shutdown();  // Clean shutdown before window closes
    /// }
    /// self.window.close();
    /// ```
    pub fn shutdown(mut self) {
        if self.active {
            close_at_exit();
            self.active = false;
        }
        // self is consumed, Drop won't run CloseOpenTransport again
    }

    /// Check if Open Transport is available on this system.
    ///
    /// This can be used to check for OT availability before
    /// attempting to initialize.
    pub fn is_available() -> bool {
        crate::main_thread::assert_main("net::OpenTransport::is_available");
        // Try to init and immediately close
        let status = unsafe { sys::InitOpenTransport() };

        if status == 0 {
            unsafe {
                sys::CloseOpenTransport();
            }
            true
        } else {
            false
        }
    }
}

impl Drop for OpenTransport {
    fn drop(&mut self) {
        if self.active {
            close_at_exit();
        }
    }
}

/// Give time to Open Transport and to other programs. Call it in a loop that
/// waits for the network without returning to the event loop.
pub fn idle() {
    crate::main_thread::assert_main("net::idle");
    let mut event: sys::EventRecord = unsafe { core::mem::zeroed() };
    unsafe {
        sys::OTIdle();
        sys::EventAvail(0, &mut event);
    }
}

/// Open Transport was started by [`OpenTransport::init`] and not closed yet.
static mut OT_OPEN: bool = false;

/// Close Open Transport if [`OpenTransport::init`] started it.
fn close_at_exit() {
    unsafe {
        if OT_OPEN {
            OT_OPEN = false;
            sys::CloseOpenTransport();
        }
    }
}

/// TCP/UDP endpoint configuration string for OT.
pub(crate) const TCP_CONFIG: &[u8] = b"tcp\0";
pub(crate) const UDP_CONFIG: &[u8] = b"udp\0";

/// Create an OT configuration for TCP.
pub(crate) fn make_tcp_config() -> OTResult<sys::OTConfigurationRef> {
    let config = unsafe { sys::OTCreateConfiguration(TCP_CONFIG.as_ptr() as *const i8) };
    if config.is_null() {
        Err(OTError::BadName)
    } else {
        Ok(config)
    }
}

/// Create an OT configuration for UDP.
pub(crate) fn make_udp_config() -> OTResult<sys::OTConfigurationRef> {
    let config = unsafe { sys::OTCreateConfiguration(UDP_CONFIG.as_ptr() as *const i8) };
    if config.is_null() {
        Err(OTError::BadName)
    } else {
        Ok(config)
    }
}
