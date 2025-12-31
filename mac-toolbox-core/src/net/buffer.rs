//! Safe buffer wrappers for Open Transport data transfer.
//!
//! This module provides safe wrappers around OT's `TNetbuf` structure,
//! which is used for passing data buffers to OT functions.

use crate::sys;
use core::marker::PhantomData;

/// A buffer for sending data (borrows existing data).
///
/// This wraps a slice of data for sending through Open Transport.
/// The buffer holds a reference to the data, ensuring it remains
/// valid for the lifetime of the send operation.
pub struct SendBuffer<'a> {
    netbuf: sys::TNetbuf,
    _marker: PhantomData<&'a [u8]>,
}

impl<'a> SendBuffer<'a> {
    /// Create a send buffer from a byte slice.
    pub fn from_slice(data: &'a [u8]) -> Self {
        Self {
            netbuf: sys::TNetbuf {
                maxlen: data.len() as sys::OTByteCount,
                len: data.len() as sys::OTByteCount,
                buf: data.as_ptr() as *mut u8,
            },
            _marker: PhantomData,
        }
    }

    /// Get the length of data in the buffer.
    #[inline]
    pub fn len(&self) -> usize {
        self.netbuf.len as usize
    }

    /// Check if the buffer is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.netbuf.len == 0
    }

    /// Get a pointer to the TNetbuf for FFI.
    #[inline]
    #[allow(dead_code)]
    pub(crate) fn as_ptr(&self) -> *const sys::TNetbuf {
        &self.netbuf
    }
}

/// A buffer for receiving data (owns the storage).
///
/// This allocates storage for receiving data from Open Transport.
/// After a receive operation, the actual received length is set
/// in the `len` field.
pub struct RecvBuffer {
    /// Storage for received data
    data: [u8; Self::MAX_SIZE],
    /// The TNetbuf structure pointing to our data
    netbuf: sys::TNetbuf,
    /// Actual size of allocated buffer
    capacity: usize,
}

impl RecvBuffer {
    /// Maximum buffer size (8KB is reasonable for most uses).
    pub const MAX_SIZE: usize = 8192;

    /// Create a new receive buffer with default capacity.
    pub fn new() -> Self {
        Self::with_capacity(Self::MAX_SIZE)
    }

    /// Create a receive buffer with specified capacity.
    ///
    /// Capacity is clamped to MAX_SIZE.
    pub fn with_capacity(capacity: usize) -> Self {
        let capacity = capacity.min(Self::MAX_SIZE);
        let mut data = [0u8; Self::MAX_SIZE];

        Self {
            netbuf: sys::TNetbuf {
                maxlen: capacity as sys::OTByteCount,
                len: 0,
                buf: data.as_mut_ptr(),
            },
            data,
            capacity,
        }
    }

    /// Get the received data as a slice.
    ///
    /// The length of the slice is the amount of data received
    /// in the last receive operation.
    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        &self.data[..self.netbuf.len as usize]
    }

    /// Get the amount of data received.
    #[inline]
    pub fn len(&self) -> usize {
        self.netbuf.len as usize
    }

    /// Check if no data was received.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.netbuf.len == 0
    }

    /// Get the buffer capacity.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Clear the buffer (reset length to 0).
    #[inline]
    pub fn clear(&mut self) {
        self.netbuf.len = 0;
    }

    /// Prepare the buffer for receiving.
    ///
    /// This resets the length and updates the buffer pointer.
    #[allow(dead_code)]
    pub(crate) fn prepare(&mut self) {
        self.netbuf.len = 0;
        self.netbuf.buf = self.data.as_mut_ptr();
    }

    /// Get a mutable pointer to the TNetbuf for FFI.
    #[inline]
    #[allow(dead_code)]
    pub(crate) fn as_mut_ptr(&mut self) -> *mut sys::TNetbuf {
        // Ensure the buffer pointer is current
        self.netbuf.buf = self.data.as_mut_ptr();
        &mut self.netbuf
    }
}

impl Default for RecvBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper for building TBind structures.
pub(crate) struct BindRequest {
    pub(crate) bind: sys::TBind,
}

impl BindRequest {
    /// Create a bind request for a specific address.
    pub fn with_addr(addr: &mut super::types::SocketAddrV4, qlen: u32) -> Self {
        Self {
            bind: sys::TBind {
                addr: sys::TNetbuf {
                    maxlen: super::types::SocketAddrV4::size() as sys::OTByteCount,
                    len: super::types::SocketAddrV4::size() as sys::OTByteCount,
                    buf: addr.as_mut_ptr() as *mut u8,
                },
                qlen,
            },
        }
    }

    /// Create a bind request for any address (let OS choose).
    pub fn any(qlen: u32) -> Self {
        Self {
            bind: sys::TBind {
                addr: sys::TNetbuf {
                    maxlen: 0,
                    len: 0,
                    buf: core::ptr::null_mut(),
                },
                qlen,
            },
        }
    }

    /// Get a mutable pointer for FFI.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut sys::TBind {
        &mut self.bind
    }
}

/// Helper for building TBind result structures.
pub(crate) struct BindResult {
    pub(crate) bind: sys::TBind,
    pub(crate) addr: super::types::SocketAddrV4,
}

impl BindResult {
    /// Create a new bind result buffer.
    pub fn new() -> Self {
        let mut addr = super::types::SocketAddrV4::default();
        Self {
            bind: sys::TBind {
                addr: sys::TNetbuf {
                    maxlen: super::types::SocketAddrV4::size() as sys::OTByteCount,
                    len: 0,
                    buf: addr.as_mut_ptr() as *mut u8,
                },
                qlen: 0,
            },
            addr,
        }
    }

    /// Prepare for receiving bind result.
    pub fn prepare(&mut self) {
        self.bind.addr.len = 0;
        self.bind.addr.buf = self.addr.as_mut_ptr() as *mut u8;
    }

    /// Get a mutable pointer for FFI.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut sys::TBind {
        self.bind.addr.buf = self.addr.as_mut_ptr() as *mut u8;
        &mut self.bind
    }

    /// Get the bound address.
    pub fn address(&self) -> super::types::SocketAddrV4 {
        self.addr
    }
}

/// Helper for building TCall structures (connection requests).
pub(crate) struct CallRequest {
    pub(crate) call: sys::TCall,
    pub(crate) addr: super::types::SocketAddrV4,
}

impl CallRequest {
    /// Create a call request to connect to an address.
    pub fn to_addr(addr: super::types::SocketAddrV4) -> Self {
        let mut result = Self {
            call: unsafe { core::mem::zeroed() },
            addr,
        };
        result.call.addr = sys::TNetbuf {
            maxlen: super::types::SocketAddrV4::size() as sys::OTByteCount,
            len: super::types::SocketAddrV4::size() as sys::OTByteCount,
            buf: result.addr.as_mut_ptr() as *mut u8,
        };
        result
    }

    /// Create an empty call for receiving connection info.
    pub fn empty() -> Self {
        Self {
            call: unsafe { core::mem::zeroed() },
            addr: super::types::SocketAddrV4::default(),
        }
    }

    /// Prepare for receiving a call.
    pub fn prepare_for_recv(&mut self) {
        self.call.addr.maxlen = super::types::SocketAddrV4::size() as sys::OTByteCount;
        self.call.addr.len = 0;
        self.call.addr.buf = self.addr.as_mut_ptr() as *mut u8;
    }

    /// Get a mutable pointer for FFI.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut sys::TCall {
        self.call.addr.buf = self.addr.as_mut_ptr() as *mut u8;
        &mut self.call
    }

    /// Get the peer address from a received call.
    pub fn peer_addr(&self) -> super::types::SocketAddrV4 {
        self.addr
    }
}

/// Helper for building TUnitData structures (UDP datagrams).
pub(crate) struct UnitData<'a> {
    pub(crate) udata: sys::TUnitData,
    pub(crate) addr: super::types::SocketAddrV4,
    _marker: PhantomData<&'a [u8]>,
}

impl<'a> UnitData<'a> {
    /// Create a unit data structure for sending.
    pub fn for_send(data: &'a [u8], addr: super::types::SocketAddrV4) -> Self {
        let mut result = Self {
            udata: unsafe { core::mem::zeroed() },
            addr,
            _marker: PhantomData,
        };
        result.udata.addr = sys::TNetbuf {
            maxlen: super::types::SocketAddrV4::size() as sys::OTByteCount,
            len: super::types::SocketAddrV4::size() as sys::OTByteCount,
            buf: result.addr.as_mut_ptr() as *mut u8,
        };
        result.udata.udata = sys::TNetbuf {
            maxlen: data.len() as sys::OTByteCount,
            len: data.len() as sys::OTByteCount,
            buf: data.as_ptr() as *mut u8,
        };
        result
    }

    /// Get a mutable pointer for FFI.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut sys::TUnitData {
        self.udata.addr.buf = self.addr.as_mut_ptr() as *mut u8;
        &mut self.udata
    }
}

/// Helper for receiving UDP datagrams.
pub(crate) struct UnitDataRecv {
    pub(crate) udata: sys::TUnitData,
    pub(crate) addr: super::types::SocketAddrV4,
    pub(crate) data: [u8; RecvBuffer::MAX_SIZE],
    capacity: usize,
}

impl UnitDataRecv {
    /// Create a unit data receive buffer.
    pub fn new() -> Self {
        Self::with_capacity(RecvBuffer::MAX_SIZE)
    }

    /// Create with specified capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        let capacity = capacity.min(RecvBuffer::MAX_SIZE);
        let mut result = Self {
            udata: unsafe { core::mem::zeroed() },
            addr: super::types::SocketAddrV4::default(),
            data: [0u8; RecvBuffer::MAX_SIZE],
            capacity,
        };
        result.prepare();
        result
    }

    /// Prepare for receiving.
    pub fn prepare(&mut self) {
        self.udata.addr = sys::TNetbuf {
            maxlen: super::types::SocketAddrV4::size() as sys::OTByteCount,
            len: 0,
            buf: self.addr.as_mut_ptr() as *mut u8,
        };
        self.udata.udata = sys::TNetbuf {
            maxlen: self.capacity as sys::OTByteCount,
            len: 0,
            buf: self.data.as_mut_ptr(),
        };
    }

    /// Get a mutable pointer for FFI.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut sys::TUnitData {
        self.udata.addr.buf = self.addr.as_mut_ptr() as *mut u8;
        self.udata.udata.buf = self.data.as_mut_ptr();
        &mut self.udata
    }

    /// Get the received data.
    pub fn as_slice(&self) -> &[u8] {
        &self.data[..self.udata.udata.len as usize]
    }

    /// Get the received data length.
    pub fn len(&self) -> usize {
        self.udata.udata.len as usize
    }

    /// Get the sender's address.
    pub fn peer_addr(&self) -> super::types::SocketAddrV4 {
        self.addr
    }
}

impl Default for UnitDataRecv {
    fn default() -> Self {
        Self::new()
    }
}
