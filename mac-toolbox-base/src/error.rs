//! Error types for Mac OS Memory Manager operations
//!
//! This module provides a Rust-friendly error type for Classic Mac OS
//! Memory Manager errors (OSErr values).

use core::fmt;

/// Common Mac OS Memory Manager error codes.
///
/// These are the most frequently encountered error codes from the Memory Manager.
/// The full list of error codes is much larger, but these cover the common cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum MemoryError {
    /// No error (noErr = 0)
    None = 0,
    /// Not enough room in heap zone (memFullErr = -108)
    MemoryFull = -108,
    /// Handle was nil (nilHandleErr = -109)
    NilHandle = -109,
    /// Block was too big (memWZErr = -111)
    BlockTooBig = -111,
    /// Pointer was nil (nilPtr = -110)
    NilPointer = -110,
    /// Attempt to operate on a locked block (memLockedErr = -117)
    MemoryLocked = -117,
    /// Attempt to purge a locked block (memPurErr = -112)
    PurgeLocked = -112,
    /// Handle zone check failed (memAZErr = -113)
    AddressZoneError = -113,
    /// Size check failed (memSCErr = -116)
    SizeCheckError = -116,
    /// Block check failed (memBCErr = -115)
    BlockCheckError = -115,
    /// Unknown error code
    Unknown = -1,
}

impl MemoryError {
    /// Create a MemoryError from a raw OSErr value.
    pub fn from_os_err(err: i16) -> Self {
        match err {
            0 => MemoryError::None,
            -108 => MemoryError::MemoryFull,
            -109 => MemoryError::NilHandle,
            -110 => MemoryError::NilPointer,
            -111 => MemoryError::BlockTooBig,
            -112 => MemoryError::PurgeLocked,
            -113 => MemoryError::AddressZoneError,
            -115 => MemoryError::BlockCheckError,
            -116 => MemoryError::SizeCheckError,
            -117 => MemoryError::MemoryLocked,
            _ => MemoryError::Unknown,
        }
    }

    /// Get the raw OSErr value.
    pub fn as_os_err(self) -> i16 {
        self as i16
    }

    /// Returns true if this represents success (no error).
    pub fn is_ok(self) -> bool {
        matches!(self, MemoryError::None)
    }
}

impl fmt::Display for MemoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MemoryError::None => write!(f, "no error"),
            MemoryError::MemoryFull => write!(f, "not enough memory"),
            MemoryError::NilHandle => write!(f, "nil handle"),
            MemoryError::NilPointer => write!(f, "nil pointer"),
            MemoryError::BlockTooBig => write!(f, "block too big"),
            MemoryError::PurgeLocked => write!(f, "cannot purge locked block"),
            MemoryError::AddressZoneError => write!(f, "address zone error"),
            MemoryError::BlockCheckError => write!(f, "block check failed"),
            MemoryError::SizeCheckError => write!(f, "size check failed"),
            MemoryError::MemoryLocked => write!(f, "memory locked"),
            MemoryError::Unknown => write!(f, "unknown memory error"),
        }
    }
}

/// Result type alias for Memory Manager operations.
pub type MemResult<T> = Result<T, MemoryError>;

/// Get the last Memory Manager error.
///
/// This reads the global MemError value set by the last Memory Manager call.
/// Note that successful calls typically clear this value to 0.
#[inline]
pub fn last_mem_error() -> MemoryError {
    crate::main_thread::assert_main("error::last_mem_error");
    let err = unsafe { mac_toolbox_sys::MemError() };
    MemoryError::from_os_err(err)
}

/// Check the last Memory Manager error and return a Result.
///
/// Returns Ok(()) if no error, or Err(MemoryError) if an error occurred.
#[inline]
pub fn check_mem_error() -> MemResult<()> {
    let err = last_mem_error();
    if err.is_ok() {
        Ok(())
    } else {
        Err(err)
    }
}

// ============================================================================
// Operating system errors in general
// ============================================================================

/// An error code from a Toolbox or operating system call (an `OSErr`), for the
/// calls that have no error type of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OsError(pub i16);

impl OsError {
    /// `Ok(())` for `noErr` (0), the error otherwise.
    #[inline]
    pub fn check(code: i16) -> OsResult<()> {
        if code == 0 {
            Ok(())
        } else {
            Err(OsError(code))
        }
    }

    /// The error code.
    #[inline]
    pub fn code(self) -> i16 {
        self.0
    }
}

impl fmt::Display for OsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OS error {}", self.0)
    }
}

/// The result of a call that can fail with an [`OsError`].
pub type OsResult<T> = Result<T, OsError>;

// With std, the framework's errors are `std::error::Error`s (`?` into a
// `Box<dyn Error>`, for example).
#[cfg(feature = "std")]
impl std::error::Error for MemoryError {}
#[cfg(feature = "std")]
impl std::error::Error for OsError {}
