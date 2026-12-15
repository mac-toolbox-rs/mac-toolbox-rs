//! Internal endpoint wrapper for Open Transport.
//!
//! This module provides the base `Endpoint` type that wraps an OT endpoint
//! reference and provides common operations used by both TCP and UDP.

#![allow(dead_code)]

use super::buffer::{BindRequest, BindResult};
use super::error::{OTError, OTResult};
use super::types::SocketAddrV4;
use crate::sys;

/// Internal wrapper for an Open Transport endpoint.
///
/// This type manages the lifecycle of an OT endpoint and provides
/// common operations. It is used internally by `TcpStream`, `TcpListener`,
/// and `UdpSocket`.
pub(crate) struct Endpoint {
    /// The OT endpoint reference.
    inner: sys::EndpointRef,
}

impl Endpoint {
    /// Open a new TCP endpoint.
    pub fn open_tcp() -> OTResult<Self> {
        let config = super::make_tcp_config()?;
        Self::open_with_config(config)
    }

    /// Open a new UDP endpoint.
    pub fn open_udp() -> OTResult<Self> {
        let config = super::make_udp_config()?;
        Self::open_with_config(config)
    }

    /// Open an endpoint with the given configuration.
    fn open_with_config(config: sys::OTConfigurationRef) -> OTResult<Self> {
        let mut err: i32 = 0;

        // Open endpoint in synchronous mode
        let ep = unsafe {
            sys::OTOpenEndpoint(
                config,
                0,                     // flags (0 = default)
                core::ptr::null_mut(), // info (we don't need it)
                &mut err,
            )
        };

        if ep.is_null() || err != 0 {
            return Err(if err != 0 {
                OTError::from_os_status(err)
            } else {
                OTError::OutOfMemory
            });
        }

        // Set synchronous and blocking mode for simplest operation
        unsafe {
            sys::OTSetSynchronous(ep);
            sys::OTSetBlocking(ep);
        }

        Ok(Self { inner: ep })
    }

    /// Get the raw endpoint reference.
    #[inline]
    pub fn as_ref(&self) -> sys::EndpointRef {
        self.inner
    }

    /// Bind the endpoint to an address.
    ///
    /// If `addr` is `None`, the OS will choose an available address/port.
    /// Returns the actual bound address.
    pub fn bind(&self, addr: Option<&mut SocketAddrV4>, qlen: u32) -> OTResult<SocketAddrV4> {
        let mut req = match addr {
            Some(a) => BindRequest::with_addr(a, qlen),
            None => BindRequest::any(qlen),
        };
        let mut result = BindResult::new();
        result.prepare();

        let status = unsafe { sys::OTBind(self.inner, req.as_mut_ptr(), result.as_mut_ptr()) };

        OTError::check_status(status)?;
        Ok(result.address())
    }

    /// Unbind the endpoint from its address.
    pub fn unbind(&self) -> OTResult<()> {
        let status = unsafe { sys::OTUnbind(self.inner) };
        OTError::check_status(status)
    }

    /// Get the current state of the endpoint.
    pub fn state(&self) -> i32 {
        unsafe { sys::OTGetEndpointState(self.inner) }
    }

    /// Check for pending events using OTLook.
    ///
    /// Returns the event code, or 0 if no events pending.
    pub fn look(&self) -> i32 {
        unsafe { sys::OTLook(self.inner) }
    }

    /// Get the number of data bytes available to read.
    pub fn count_data_bytes(&self) -> OTResult<usize> {
        let mut count: sys::OTByteCount = 0;
        let result = unsafe { sys::OTCountDataBytes(self.inner, &mut count) };
        OTError::check(result)?;
        Ok(count as usize)
    }

    /// Set the endpoint to synchronous mode.
    #[inline]
    pub fn set_synchronous(&self) {
        unsafe { sys::OTSetSynchronous(self.inner) };
    }

    /// Set the endpoint to asynchronous mode.
    #[inline]
    pub fn set_asynchronous(&self) {
        unsafe { sys::OTSetAsynchronous(self.inner) };
    }

    /// Set the endpoint to blocking mode.
    #[inline]
    pub fn set_blocking(&self) {
        unsafe { sys::OTSetBlocking(self.inner) };
    }

    /// Set the endpoint to non-blocking mode.
    #[inline]
    pub fn set_non_blocking(&self) {
        unsafe { sys::OTSetNonBlocking(self.inner) };
    }

    /// Check if the endpoint is in synchronous mode.
    #[inline]
    pub fn is_synchronous(&self) -> bool {
        unsafe { sys::OTIsSynchronous(self.inner) != 0 }
    }

    /// Check if the endpoint is in blocking mode.
    #[inline]
    pub fn is_blocking(&self) -> bool {
        unsafe { sys::OTIsBlocking(self.inner) != 0 }
    }

    /// Get the local protocol address.
    pub fn local_addr(&self) -> OTResult<SocketAddrV4> {
        let mut local_result = BindResult::new();
        local_result.prepare();

        let status = unsafe {
            sys::OTGetProtAddress(
                self.inner,
                local_result.as_mut_ptr(),
                core::ptr::null_mut(), // we don't need peer address
            )
        };

        OTError::check_status(status)?;
        Ok(local_result.address())
    }

    /// Get the peer (remote) protocol address.
    pub fn peer_addr(&self) -> OTResult<SocketAddrV4> {
        let mut peer_result = BindResult::new();
        peer_result.prepare();

        let status = unsafe {
            sys::OTGetProtAddress(
                self.inner,
                core::ptr::null_mut(), // we don't need local address
                peer_result.as_mut_ptr(),
            )
        };

        OTError::check_status(status)?;
        Ok(peer_result.address())
    }
}

impl Drop for Endpoint {
    fn drop(&mut self) {
        if !self.inner.is_null() {
            unsafe {
                // Just close the endpoint - caller is responsible for orderly shutdown
                // if needed (via TcpStream::shutdown)
                sys::OTCloseProvider(self.inner);
            }
        }
    }
}

// OT endpoint state constants (from XTI)
/// Endpoint is unbound
pub(crate) const T_UNBND: i32 = 1;
/// Endpoint is idle (bound but not connected)
pub(crate) const T_IDLE: i32 = 2;
/// Outgoing connection pending
pub(crate) const T_OUTCON: i32 = 3;
/// Incoming connection pending
pub(crate) const T_INCON: i32 = 4;
/// Data transfer state
pub(crate) const T_DATAXFER: i32 = 5;
/// Outgoing orderly release
pub(crate) const T_OUTREL: i32 = 6;
/// Incoming orderly release
pub(crate) const T_INREL: i32 = 7;

// OT event codes (from XTI)
/// Incoming connection indication
pub(crate) const T_LISTEN: i32 = 0x0001;
/// Connect confirmation
pub(crate) const T_CONNECT: i32 = 0x0002;
/// Normal data received
pub(crate) const T_DATA: i32 = 0x0004;
/// Expedited data received
pub(crate) const T_EXDATA: i32 = 0x0008;
/// Disconnect indication
pub(crate) const T_DISCONNECT: i32 = 0x0010;
/// Unit data indication (UDP)
pub(crate) const T_UDERR: i32 = 0x0040;
/// Orderly release indication
pub(crate) const T_ORDREL: i32 = 0x0080;
/// Connection aborted
pub(crate) const T_GODATA: i32 = 0x0100;
/// Flow control lifted
pub(crate) const T_GOEXDATA: i32 = 0x0200;
