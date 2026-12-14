//! Open Transport error types.
//!
//! This module provides error types for Open Transport operations,
//! mapping XTI errors, UNIX errors, and OSStatus codes to a unified enum.

use core::fmt;

/// Open Transport error codes.
///
/// These errors are mapped from XTI errors (TBADADDR, etc.), UNIX-style
/// errors, and Mac OS OSStatus codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OTError {
    // XTI Errors (1-31)
    /// Bad address specified (TBADADDR = 1)
    BadAddress,
    /// Bad option specified (TBADOPT = 2)
    BadOption,
    /// Access permission denied (TACCES = 3)
    AccessDenied,
    /// Bad provider reference (TBADF = 4)
    BadRef,
    /// No address specified (TNOADDR = 5)
    NoAddress,
    /// Wrong state for operation (TOUTSTATE = 6)
    WrongState,
    /// Bad sequence number (TBADSEQ = 7)
    BadSequence,
    /// System error occurred (TSYSERR = 8)
    SystemError,
    /// Event requires attention - call look() (TLOOK = 9)
    LookRequired,
    /// Bad data amount specified (TBADDATA = 10)
    BadData,
    /// Buffer too small for data (TBUFOVFLW = 11)
    BufferOverflow,
    /// Flow control active - try again (TFLOW = 12)
    FlowControl,
    /// No data available (TNODATA = 13)
    NoData,
    /// No disconnect indication (TNODIS = 14)
    NoDisconnect,
    /// No unit data error (TNOUDERR = 15)
    NoUnitDataError,
    /// Bad flags specified (TBADFLAG = 16)
    BadFlag,
    /// No orderly release indication (TNOREL = 17)
    NoRelease,
    /// Operation not supported (TNOTSUPPORT = 18)
    NotSupported,
    /// State is changing (TSTATECHNG = 19)
    StateChanging,
    /// Bad structure type (TNOSTRUCTYPE = 20)
    BadStructType,
    /// Bad endpoint name (TBADNAME = 21)
    BadName,
    /// Bad queue length (TBADQLEN = 22)
    BadQueueLen,
    /// Address already in use (TADDRBUSY = 23)
    AddressInUse,
    /// Outstanding indications (TINDOUT = 24)
    OutstandingIndications,
    /// Provider mismatch (TPROVMISMATCH = 25)
    ProviderMismatch,
    /// Resfd queue len (TRESQLEN = 26)
    ResQLen,
    /// Resfd addr (TRESADDR = 27)
    ResAddr,
    /// Queue full (TQFULL = 28)
    QueueFull,
    /// Protocol error (TPROTO = 29)
    ProtocolError,
    /// Bad synchronization (TBADSYNC = 30)
    BadSync,
    /// Operation cancelled (TCANCELED = 31)
    Cancelled,

    // Network-level errors
    /// Connection refused by remote host
    ConnectionRefused,
    /// Connection reset by remote host
    ConnectionReset,
    /// Network is unreachable
    NetworkUnreachable,
    /// Host is unreachable
    HostUnreachable,
    /// Operation timed out
    TimedOut,
    /// Out of memory
    OutOfMemory,
    /// Open Transport not initialized
    NotInitialized,
    /// Connection is closing
    ConnectionClosing,
    /// Invalid stream pointer
    InvalidStream,

    /// Unknown error code
    Unknown(i32),
}

impl OTError {
    /// Convert from an OSStatus error code.
    ///
    /// OSStatus values from Open Transport are typically negative.
    pub fn from_os_status(status: i32) -> Self {
        if status == 0 {
            return OTError::Unknown(0); // Should not happen for errors
        }

        // XTI errors: OSStatus = -3149 - xti_error, from kOTBadAddressErr
        // (-3150) to kOTCanceledErr (-3180). kOTNoDataErr is -3162.
        if (-3180..=-3150).contains(&status) {
            let xti = (-3149 - status) as u16;
            return Self::from_xti_error(xti);
        }

        match status {
            // kOTNotFoundErr: Open Transport is not installed (and what the
            // 68k calls give when its libraries were not found).
            // kOTClientNotInittedErr: InitOpenTransport was not called.
            -3201 | -3279 => OTError::NotInitialized,
            // UNIX errors: OSStatus = -3199 - unix_error.
            -3278..=-3200 => Self::from_unix_error(-3199 - status),
            _ => OTError::Unknown(status),
        }
    }

    /// Convert from an XTI error code (TBADADDR, etc.)
    pub fn from_xti_error(err: u16) -> Self {
        match err {
            1 => OTError::BadAddress,
            2 => OTError::BadOption,
            3 => OTError::AccessDenied,
            4 => OTError::BadRef,
            5 => OTError::NoAddress,
            6 => OTError::WrongState,
            7 => OTError::BadSequence,
            8 => OTError::SystemError,
            9 => OTError::LookRequired,
            10 => OTError::BadData,
            11 => OTError::BufferOverflow,
            12 => OTError::FlowControl,
            13 => OTError::NoData,
            14 => OTError::NoDisconnect,
            15 => OTError::NoUnitDataError,
            16 => OTError::BadFlag,
            17 => OTError::NoRelease,
            18 => OTError::NotSupported,
            19 => OTError::StateChanging,
            20 => OTError::BadStructType,
            21 => OTError::BadName,
            22 => OTError::BadQueueLen,
            23 => OTError::AddressInUse,
            24 => OTError::OutstandingIndications,
            25 => OTError::ProviderMismatch,
            26 => OTError::ResQLen,
            27 => OTError::ResAddr,
            28 => OTError::QueueFull,
            29 => OTError::ProtocolError,
            30 => OTError::BadSync,
            31 => OTError::Cancelled,
            _ => OTError::Unknown(err as i32),
        }
    }

    /// Convert from a UNIX-style error code.
    pub fn from_unix_error(err: i32) -> Self {
        match err {
            12 => OTError::OutOfMemory,       // ENOMEM
            32 => OTError::ConnectionReset,   // EPIPE (broken pipe)
            60 => OTError::TimedOut,          // ETIMEDOUT
            61 => OTError::ConnectionRefused, // ECONNREFUSED
            64 => OTError::HostUnreachable,   // EHOSTDOWN
            65 => OTError::HostUnreachable,   // EHOSTUNREACH
            51 => OTError::NetworkUnreachable, // ENETUNREACH
            54 => OTError::ConnectionReset,   // ECONNRESET
            _ => OTError::Unknown(err),
        }
    }

    /// Check an OTResult and convert to Result.
    ///
    /// OT functions return negative values for errors, 0 for success,
    /// and positive values for byte counts or other results.
    pub fn check(result: i32) -> Result<i32, Self> {
        if result >= 0 {
            Ok(result)
        } else {
            Err(Self::from_os_status(result))
        }
    }

    /// Check an OSStatus and return Ok(()) for success.
    pub fn check_status(status: i32) -> Result<(), Self> {
        if status == 0 {
            Ok(())
        } else {
            Err(Self::from_os_status(status))
        }
    }
}

impl fmt::Display for OTError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OTError::BadAddress => write!(f, "bad address"),
            OTError::BadOption => write!(f, "bad option"),
            OTError::AccessDenied => write!(f, "access denied"),
            OTError::BadRef => write!(f, "bad provider reference"),
            OTError::NoAddress => write!(f, "no address specified"),
            OTError::WrongState => write!(f, "wrong state for operation"),
            OTError::BadSequence => write!(f, "bad sequence number"),
            OTError::SystemError => write!(f, "system error"),
            OTError::LookRequired => write!(f, "event requires attention"),
            OTError::BadData => write!(f, "bad data amount"),
            OTError::BufferOverflow => write!(f, "buffer overflow"),
            OTError::FlowControl => write!(f, "flow control active"),
            OTError::NoData => write!(f, "no data available"),
            OTError::NoDisconnect => write!(f, "no disconnect indication"),
            OTError::NoUnitDataError => write!(f, "no unit data error"),
            OTError::BadFlag => write!(f, "bad flags"),
            OTError::NoRelease => write!(f, "no orderly release"),
            OTError::NotSupported => write!(f, "operation not supported"),
            OTError::StateChanging => write!(f, "state is changing"),
            OTError::BadStructType => write!(f, "bad structure type"),
            OTError::BadName => write!(f, "bad endpoint name"),
            OTError::BadQueueLen => write!(f, "bad queue length"),
            OTError::AddressInUse => write!(f, "address in use"),
            OTError::OutstandingIndications => write!(f, "outstanding indications"),
            OTError::ProviderMismatch => write!(f, "provider mismatch"),
            OTError::ResQLen => write!(f, "resfd queue length error"),
            OTError::ResAddr => write!(f, "resfd address error"),
            OTError::QueueFull => write!(f, "queue full"),
            OTError::ProtocolError => write!(f, "protocol error"),
            OTError::BadSync => write!(f, "bad synchronization"),
            OTError::Cancelled => write!(f, "operation cancelled"),
            OTError::ConnectionRefused => write!(f, "connection refused"),
            OTError::ConnectionReset => write!(f, "connection reset"),
            OTError::NetworkUnreachable => write!(f, "network unreachable"),
            OTError::HostUnreachable => write!(f, "host unreachable"),
            OTError::TimedOut => write!(f, "timed out"),
            OTError::OutOfMemory => write!(f, "out of memory"),
            OTError::NotInitialized => write!(f, "Open Transport not initialized"),
            OTError::ConnectionClosing => write!(f, "connection closing"),
            OTError::InvalidStream => write!(f, "invalid stream"),
            OTError::Unknown(code) => write!(f, "unknown error ({})", code),
        }
    }
}

/// Result type for Open Transport operations.
pub type OTResult<T> = Result<T, OTError>;
