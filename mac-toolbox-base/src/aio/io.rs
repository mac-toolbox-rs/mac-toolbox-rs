//! Errors and buffers of the I/O sources.

use crate::sys;

/// What went wrong, in the terms `std::io::ErrorKind` uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    NotFound,
    PermissionDenied,
    AlreadyExists,
    ConnectionRefused,
    ConnectionReset,
    NotConnected,
    TimedOut,
    NetworkDown,
    WouldBlock,
    UnexpectedEof,
    /// The call was aborted (`abortErr`, a `KillIO`, a released stream).
    Interrupted,
    OutOfMemory,
    /// The disk is full (`dskFulErr`).
    StorageFull,
    /// In use by someone else: a serial port already open, a file open
    /// for writing elsewhere (`portInUse`, `fBsyErr`, `opWrErr`).
    ResourceBusy,
    /// A path named a file where a folder was wanted.
    NotADirectory,
    InvalidInput,
    Unsupported,
    Other,
}

/// An error of an asynchronous call: its kind and the system's own number
/// (an `OSErr`, a MacTCP result or an Open Transport `OTResult`), if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Error {
    kind: ErrorKind,
    code: i32,
}

/// The result of an asynchronous call.
pub type Result<T> = core::result::Result<T, Error>;

impl Error {
    /// An error of this kind with no system number.
    pub const fn new(kind: ErrorKind) -> Error {
        Error { kind, code: 0 }
    }

    /// An error of this kind with the system's number that caused it.
    pub(crate) fn from_kind_os(kind: ErrorKind, code: i32) -> Error {
        Error { kind, code }
    }

    /// The error a system result code stands for.
    pub fn from_os(code: i32) -> Error {
        Error { kind: kind_of(code), code }
    }

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// The system's number (`OSErr`, MacTCP or Open Transport result).
    pub fn os_error(&self) -> Option<i32> {
        if self.code != 0 {
            Some(self.code)
        } else {
            None
        }
    }

    pub fn out_of_memory() -> Error {
        Error { kind: ErrorKind::OutOfMemory, code: -108 }
    }

    /// Ok for 0, else the error of `code`.
    pub(crate) fn check(code: i16) -> Result<()> {
        if code == 0 {
            Ok(())
        } else {
            Err(Error::from_os(code as i32))
        }
    }
}

impl From<ErrorKind> for Error {
    fn from(kind: ErrorKind) -> Error {
        Error::new(kind)
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.code != 0 {
            write!(f, "{:?} ({})", self.kind, self.code)
        } else {
            write!(f, "{:?}", self.kind)
        }
    }
}

#[cfg(feature = "std")]
impl From<Error> for std::io::Error {
    fn from(e: Error) -> std::io::Error {
        use std::io::ErrorKind as K;
        let kind = match e.kind {
            ErrorKind::NotFound => K::NotFound,
            ErrorKind::PermissionDenied => K::PermissionDenied,
            ErrorKind::AlreadyExists => K::AlreadyExists,
            ErrorKind::ConnectionRefused => K::ConnectionRefused,
            ErrorKind::ConnectionReset => K::ConnectionReset,
            ErrorKind::NotConnected => K::NotConnected,
            ErrorKind::TimedOut => K::TimedOut,
            ErrorKind::NetworkDown => K::NetworkDown,
            ErrorKind::WouldBlock => K::WouldBlock,
            ErrorKind::UnexpectedEof => K::UnexpectedEof,
            ErrorKind::Interrupted => K::Interrupted,
            ErrorKind::OutOfMemory => K::OutOfMemory,
            ErrorKind::StorageFull => K::StorageFull,
            ErrorKind::ResourceBusy => K::ResourceBusy,
            ErrorKind::NotADirectory => K::NotADirectory,
            ErrorKind::InvalidInput => K::InvalidInput,
            ErrorKind::Unsupported => K::Unsupported,
            ErrorKind::Other => K::Other,
        };
        match e.os_error() {
            Some(code) => std::io::Error::new(kind, std::format!("Mac OS error {code}")),
            None => std::io::Error::from(kind),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Error {}

fn kind_of(code: i32) -> ErrorKind {
    use ErrorKind::*;
    match code {
        // File Manager
        -43 | -35 | -120 | -53 => NotFound, // fnfErr, nsvErr, dirNFErr, volOffLinErr
        -54 | -61 | -44 | -45 | -46 | -5000 => PermissionDenied, // permErr, wrPermErr, wPrErr, fLckdErr, vLckdErr, afpAccessDenied
        -49 | -47 | -97 => ResourceBusy,    // opWrErr, fBsyErr, portInUse
        -48 => AlreadyExists,               // dupFNErr
        -39 => UnexpectedEof,               // eofErr
        -108 => OutOfMemory,                // memFullErr
        -34 => StorageFull,                 // dskFulErr
        -37 | -50 | -51 => InvalidInput,    // bdNamErr, paramErr, rfNumErr
        -27 => Interrupted,                 // abortErr (KillIO)
        -4 | -1 | -123 => Unsupported,      // unimpErr, qErr, wrgVolTypErr (an HFS call on an MFS volume)
        // MacTCP (MacTCP.h)
        -23003..=-23000 => NetworkDown,     // ipBadLapErr, ipBadCnfgErr, ipNoCnfgErr, ipLoadErr
        -23004 | -23006 | -23010 | -23013 | -23014 => InvalidInput, // ipBadAddr, invalidLength, invalidStreamPtr, invalidBufPtr, invalidRDS/WDS
        -23005 => UnexpectedEof,            // connectionClosing
        -23007 | -23011 | -23017 => AlreadyExists, // connectionExists, streamAlreadyOpen, duplicateSocket
        -23008 => NotConnected,             // connectionDoesntExist
        -23009 => OutOfMemory,              // insufficientResources
        -23012 => ConnectionReset,          // connectionTerminated
        -23015 => ConnectionRefused,        // openFailed
        -23016 => TimedOut,                 // commandTimeout
        -23037..=-23032 => NetworkDown,     // ipDontFragErr .. ipRouteErr
        // Open Transport: UNIX errors are -3199 - errno
        -3260 => ConnectionRefused,         // kECONNREFUSEDErr (61)
        -3253 | -3252 => ConnectionReset,   // kECONNRESETErr (54), kECONNABORTEDErr (53)
        -3259 => TimedOut,                  // kETIMEDOUTErr (60)
        -3264 | -3265 => NetworkDown,       // kEHOSTDOWNErr (64), kEHOSTUNREACHErr (65)
        -3162 | -3161 | -3234 => WouldBlock, // kOTNoDataErr, kOTFlowErr, kEWOULDBLOCKErr
        -3201 => NetworkDown,               // kOTNotFoundErr
        -3211 => OutOfMemory,               // kENOMEMErr
        -3155 => NotConnected,              // kOTOutStateErr
        _ => Other,
    }
}

/// A buffer whose bytes stay at one address however the value moves, and
/// which may be handed to the system for a call: the system reads `len()`
/// bytes from `ptr()` while the call is in flight, even after the future
/// that made it is gone (the buffer is kept with the call and dropped only
/// after it completes).
///
/// # Safety
///
/// `ptr()` is valid for reads of `len()` bytes for as long as the value
/// lives, and moving the value does not move those bytes or change `ptr()`.
pub unsafe trait IoBuf: 'static {
    fn io_ptr(&self) -> *const u8;
    fn io_len(&self) -> usize;
    fn io_is_empty(&self) -> bool {
        self.io_len() == 0
    }
}

/// An [`IoBuf`] the system may write into: up to `io_capacity()` bytes at
/// `io_ptr_mut()`; after a read the length becomes what was read.
///
/// # Safety
///
/// As [`IoBuf`], for writes of `io_capacity()` bytes at `io_ptr_mut()`, which is
/// the address `ptr()` gives; `set_len(n)` with `n <= capacity()` makes the
/// first `n` bytes the buffer's contents.
pub unsafe trait IoBufMut: IoBuf {
    fn io_ptr_mut(&mut self) -> *mut u8;
    fn io_capacity(&self) -> usize;
    /// # Safety
    /// `n <= capacity()`, and the first `n` bytes are initialized.
    unsafe fn io_set_len(&mut self, n: usize);
}

// SAFETY: a 'static slice never moves or goes away.
unsafe impl IoBuf for &'static [u8] {
    fn io_ptr(&self) -> *const u8 {
        <[u8]>::as_ptr(self)
    }
    fn io_len(&self) -> usize {
        <[u8]>::len(self)
    }
}

// SAFETY: as above; the slice is the caller's alone for 'static.
unsafe impl IoBuf for &'static mut [u8] {
    fn io_ptr(&self) -> *const u8 {
        <[u8]>::as_ptr(self)
    }
    fn io_len(&self) -> usize {
        <[u8]>::len(self)
    }
}

/// A buffer in a nonrelocatable block of the Memory Manager (`NewPtr`): no
/// Rust allocator needed. Main thread only (it is freed with `DisposePtr`).
pub struct IoBuffer {
    ptr: core::ptr::NonNull<u8>,
    len: usize,
    cap: usize,
}

impl IoBuffer {
    /// A zeroed buffer of `len` bytes, or `None` when memory is short.
    pub fn new(len: usize) -> Option<IoBuffer> {
        crate::main_thread::assert_main("aio::io::IoBuffer::new");
        // SAFETY: NewPtrClear gives a zeroed nonrelocatable block or null.
        let p = unsafe { sys::NewPtrClear(len.max(1) as sys::Size) } as *mut u8;
        core::ptr::NonNull::new(p).map(|ptr| IoBuffer { ptr, len, cap: len })
    }

    pub fn as_slice(&self) -> &[u8] {
        // SAFETY: `len` <= `cap` bytes of our own block, initialized (zeroed
        // at first, then written by us or the system).
        unsafe { core::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: as above; `&mut self` makes it the only reference.
        unsafe { core::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }

    /// Sets the length (at most the capacity; the bytes are initialized).
    pub fn set_len(&mut self, n: usize) {
        self.len = n.min(self.cap);
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }
}

impl core::ops::Deref for IoBuffer {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl core::ops::DerefMut for IoBuffer {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.as_mut_slice()
    }
}

impl Drop for IoBuffer {
    fn drop(&mut self) {
        // SAFETY: our own NewPtr block. IoBuffer is not Send (raw pointer),
        // so this is the thread that made it.
        unsafe { sys::DisposePtr(self.ptr.as_ptr() as sys::Ptr) };
    }
}

// SAFETY: the bytes are a NewPtr block, which never moves; `ptr` is fixed.
unsafe impl IoBuf for IoBuffer {
    fn io_ptr(&self) -> *const u8 {
        self.ptr.as_ptr()
    }
    fn io_len(&self) -> usize {
        self.len
    }
}

// SAFETY: as above; every byte up to `cap` is initialized (zeroed).
unsafe impl IoBufMut for IoBuffer {
    fn io_ptr_mut(&mut self) -> *mut u8 {
        self.ptr.as_ptr()
    }
    fn io_capacity(&self) -> usize {
        self.cap
    }
    unsafe fn io_set_len(&mut self, n: usize) {
        self.len = n.min(self.cap);
    }
}

// SAFETY: a boxed slice's bytes stay where they are while the box is owned
// (moved, the box keeps pointing at them).
#[cfg(any(feature = "alloc", feature = "std"))]
unsafe impl IoBuf for alloc::boxed::Box<[u8]> {
    fn io_ptr(&self) -> *const u8 {
        <[u8]>::as_ptr(self)
    }
    fn io_len(&self) -> usize {
        <[u8]>::len(self)
    }
}

// SAFETY: as above, for a Vec's buffer: nothing reallocates it while the
// operation owns the Vec.
#[cfg(any(feature = "alloc", feature = "std"))]
unsafe impl IoBuf for alloc::vec::Vec<u8> {
    fn io_ptr(&self) -> *const u8 {
        self.as_ptr()
    }
    fn io_len(&self) -> usize {
        self.len()
    }
}

// SAFETY: as above; the system writes at most `capacity()` bytes, and the
// length is set to what it wrote.
#[cfg(any(feature = "alloc", feature = "std"))]
unsafe impl IoBufMut for alloc::vec::Vec<u8> {
    fn io_ptr_mut(&mut self) -> *mut u8 {
        self.as_mut_ptr()
    }
    fn io_capacity(&self) -> usize {
        self.capacity()
    }
    unsafe fn io_set_len(&mut self, n: usize) {
        // SAFETY: (caller) the first `n` <= capacity bytes were written.
        unsafe { self.set_len(n.min(self.capacity())) }
    }
}
