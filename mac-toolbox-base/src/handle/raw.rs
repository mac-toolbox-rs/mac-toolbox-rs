//! Raw handle wrapper for low-level Memory Manager access.

use core::ptr::NonNull;
use mac_toolbox_sys as sys;

/// Errors from Handle operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleError {
    /// Not enough memory to allocate the handle
    OutOfMemory,
    /// The handle's master pointer is nil
    NilHandle,
    /// The handle is invalid
    InvalidHandle,
    /// Size mismatch during operation
    SizeMismatch,
    /// Invalid parameter passed to a function
    InvalidParameter,
    /// Unknown Memory Manager error
    Unknown(i16),
}

impl HandleError {
    /// Check the last Memory Manager error and return it if non-zero.
    #[inline]
    pub(crate) fn check() -> Result<(), HandleError> {
        let err = unsafe { sys::MemError() };
        match err {
            0 => Ok(()),
            -108 => Err(HandleError::OutOfMemory),
            -109 => Err(HandleError::NilHandle),
            -111 => Err(HandleError::InvalidHandle),
            other => Err(HandleError::Unknown(other)),
        }
    }
}

/// The state of a Handle's master pointer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleState {
    /// Normal relocatable handle
    Unlocked,
    /// Was purgeable and has been purged (master pointer is null)
    Purged,
}

/// Handle allocation strategy.
///
/// Classic Mac OS provides different memory heaps for different purposes:
///
/// - **Application heap**: The default. Memory is allocated within the application's
///   partition and is freed when the application quits.
///
/// - **System heap**: Memory persists across application launches. Used by system
///   software, extensions, and shared resources. Use sparingly as it's a limited
///   shared resource.
///
/// - **Temporary memory**: Memory allocated outside the application's partition,
///   from unused RAM. Ideal for large temporary allocations that would otherwise
///   require increasing the app's memory partition. Must be disposed before the
///   app quits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AllocStrategy {
    /// Allocate in the application heap (default).
    #[default]
    Application,
    /// Allocate in the system heap (persistent across app launches).
    System,
    /// Allocate from temporary memory (outside app partition).
    Temporary,
}

/// Handle state flags for use with `HGetState`/`HSetState`.
///
/// These flags represent the lock, purgeable, and resource status of a handle.
/// The underlying Mac OS API uses `SInt8`, but we use `u8` for cleaner bit manipulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandleFlags(pub u8);

impl HandleFlags {
    /// Handle is locked (bit 7)
    pub const LOCKED: u8 = 0x80;
    /// Handle is purgeable (bit 6)
    pub const PURGEABLE: u8 = 0x40;
    /// Handle is a resource (bit 5)
    pub const RESOURCE: u8 = 0x20;

    /// Create empty flags (unlocked, non-purgeable, not a resource)
    #[inline]
    pub const fn empty() -> Self {
        HandleFlags(0)
    }

    /// Create flags from raw byte value
    #[inline]
    pub const fn from_raw(raw: i8) -> Self {
        HandleFlags(raw as u8)
    }

    /// Get the raw byte value for FFI
    #[inline]
    pub const fn to_raw(self) -> i8 {
        self.0 as i8
    }

    /// Check if the handle is locked
    #[inline]
    pub const fn is_locked(self) -> bool {
        (self.0 & Self::LOCKED) != 0
    }

    /// Check if the handle is purgeable
    #[inline]
    pub const fn is_purgeable(self) -> bool {
        (self.0 & Self::PURGEABLE) != 0
    }

    /// Check if the handle is a resource
    #[inline]
    pub const fn is_resource(self) -> bool {
        (self.0 & Self::RESOURCE) != 0
    }
}

/// Raw handle wrapper providing safe access to Memory Manager handles.
///
/// This is the low-level building block. Most code should use `Handle<T>` instead.
///
/// # Memory Management
///
/// `RawHandle` owns the underlying Mac OS Handle and will dispose it when dropped.
/// The handle's data can be relocated by the Memory Manager unless locked.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::handle::RawHandle;
///
/// let mut h = RawHandle::new(100)?;
///
/// // Lock before accessing
/// let ptr = h.lock();
/// unsafe {
///     core::ptr::write(ptr as *mut u32, 42);
/// }
/// h.unlock();
/// ```
pub struct RawHandle {
    handle: NonNull<*mut u8>,
}

impl RawHandle {
    /// Allocate a new handle with the given size in the application heap.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new`](Self::try_new) for a fallible version.
    #[inline]
    pub fn new(size: usize) -> Self {
        Self::try_new(size).expect("RawHandle::new: allocation failed")
    }

    /// Try to allocate a new handle with the given size in the application heap.
    ///
    /// Returns `Err` if memory allocation fails.
    #[inline]
    pub fn try_new(size: usize) -> Result<Self, HandleError> {
        Self::try_new_with_strategy(size, false, AllocStrategy::Application)
    }

    /// Allocate a new zero-filled handle in the application heap.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new_clear`](Self::try_new_clear) for a fallible version.
    #[inline]
    pub fn new_clear(size: usize) -> Self {
        Self::try_new_clear(size).expect("RawHandle::new_clear: allocation failed")
    }

    /// Try to allocate a new zero-filled handle in the application heap.
    #[inline]
    pub fn try_new_clear(size: usize) -> Result<Self, HandleError> {
        Self::try_new_with_strategy(size, true, AllocStrategy::Application)
    }

    /// Allocate a new handle in the system heap.
    ///
    /// System heap handles persist across application launches and are shared
    /// by all applications. Use sparingly as the system heap is a limited resource.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new_sys`](Self::try_new_sys) for a fallible version.
    #[inline]
    pub fn new_sys(size: usize) -> Self {
        Self::try_new_sys(size).expect("RawHandle::new_sys: allocation failed")
    }

    /// Try to allocate a new handle in the system heap.
    #[inline]
    pub fn try_new_sys(size: usize) -> Result<Self, HandleError> {
        Self::try_new_with_strategy(size, false, AllocStrategy::System)
    }

    /// Allocate a new zero-filled handle in the system heap.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn new_sys_clear(size: usize) -> Self {
        Self::try_new_sys_clear(size).expect("RawHandle::new_sys_clear: allocation failed")
    }

    /// Try to allocate a new zero-filled handle in the system heap.
    #[inline]
    pub fn try_new_sys_clear(size: usize) -> Result<Self, HandleError> {
        Self::try_new_with_strategy(size, true, AllocStrategy::System)
    }

    /// Allocate a new handle from temporary memory.
    ///
    /// Temporary memory is allocated outside the application's memory partition,
    /// from unused RAM. This is ideal for large temporary allocations that would
    /// otherwise require increasing the application's memory partition size.
    ///
    /// # Note
    /// Temporary handles must be disposed before the application quits.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new_temp`](Self::try_new_temp) for a fallible version.
    #[inline]
    pub fn new_temp(size: usize) -> Self {
        Self::try_new_temp(size).expect("RawHandle::new_temp: allocation failed")
    }

    /// Try to allocate a new handle from temporary memory.
    #[inline]
    pub fn try_new_temp(size: usize) -> Result<Self, HandleError> {
        Self::try_new_with_strategy(size, false, AllocStrategy::Temporary)
    }

    /// Allocate a new handle and return it already locked.
    ///
    /// This is useful for initialization patterns where you need to write
    /// data immediately after allocation, avoiding a separate lock call.
    ///
    /// Returns the handle and a pointer to the locked data. The caller is
    /// responsible for unlocking the handle when done.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new_locked`](Self::try_new_locked) for a fallible version.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let (handle, ptr) = RawHandle::new_locked(100);
    /// unsafe {
    ///     // Write data...
    ///     core::ptr::write(ptr as *mut u32, 42);
    /// }
    /// handle.unlock();
    /// ```
    #[inline]
    pub fn new_locked(size: usize) -> (Self, *mut u8) {
        Self::try_new_locked(size).expect("RawHandle::new_locked: allocation failed")
    }

    /// Try to allocate a new handle and return it already locked.
    #[inline]
    pub fn try_new_locked(size: usize) -> Result<(Self, *mut u8), HandleError> {
        Self::try_new_locked_with_strategy(size, false, AllocStrategy::Application)
    }

    /// Allocate a new zero-filled handle and return it already locked.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn new_clear_locked(size: usize) -> (Self, *mut u8) {
        Self::try_new_clear_locked(size).expect("RawHandle::new_clear_locked: allocation failed")
    }

    /// Try to allocate a new zero-filled handle and return it already locked.
    #[inline]
    pub fn try_new_clear_locked(size: usize) -> Result<(Self, *mut u8), HandleError> {
        Self::try_new_locked_with_strategy(size, true, AllocStrategy::Application)
    }

    /// Allocate a new handle with the specified strategy and return it already locked.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn new_locked_with_strategy(
        size: usize,
        clear: bool,
        strategy: AllocStrategy,
    ) -> (Self, *mut u8) {
        Self::try_new_locked_with_strategy(size, clear, strategy)
            .expect("RawHandle::new_locked_with_strategy: allocation failed")
    }

    /// Try to allocate a new handle with the specified strategy and return it already locked.
    #[inline]
    pub fn try_new_locked_with_strategy(
        size: usize,
        clear: bool,
        strategy: AllocStrategy,
    ) -> Result<(Self, *mut u8), HandleError> {
        let handle = Self::try_new_with_strategy(size, clear, strategy)?;
        let ptr = handle.lock();
        Ok((handle, ptr))
    }

    /// Allocate a new handle with the specified allocation strategy.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails.
    #[inline]
    pub fn new_with_strategy(size: usize, clear: bool, strategy: AllocStrategy) -> Self {
        Self::try_new_with_strategy(size, clear, strategy)
            .expect("RawHandle::new_with_strategy: allocation failed")
    }

    /// Try to allocate a new handle with the specified allocation strategy.
    #[inline]
    pub fn try_new_with_strategy(
        size: usize,
        clear: bool,
        strategy: AllocStrategy,
    ) -> Result<Self, HandleError> {
        crate::main_thread::assert_main("handle::RawHandle::try_new_with_strategy");
        if size > sys::Size::MAX as usize {
            return Err(HandleError::OutOfMemory);
        }

        // The program's own block: never the Toolbox's memory reserve, and
        // none at all in the low-space state (`mem::program_alloc`).
        let handle = crate::mem::program_alloc(Err(HandleError::OutOfMemory), || unsafe {
            match strategy {
                AllocStrategy::Application => {
                    Ok(if clear {
                        sys::NewHandleClear(size as sys::Size)
                    } else {
                        sys::NewHandle(size as sys::Size)
                    })
                }
                AllocStrategy::System => {
                    Ok(if clear {
                        sys::NewHandleSysClear(size as sys::Size)
                    } else {
                        sys::NewHandleSys(size as sys::Size)
                    })
                }
                AllocStrategy::Temporary => {
                    // _OSDispatch (A88F): MultiFinder or System 7. Without it
                    // (System 1 to 5 without MultiFinder, the 64K ROM) there
                    // is no temporary memory: unimpErr (-4).
                    if !crate::compat::trap_available(0xA88F) {
                        return Err(HandleError::Unknown(-4));
                    }
                    let mut err: sys::OSErr = 0;
                    let h = sys::TempNewHandle(size as sys::Size, &mut err);
                    if err != 0 {
                        return Err(match err {
                            -108 => HandleError::OutOfMemory,
                            -109 => HandleError::NilHandle,
                            -111 => HandleError::InvalidHandle,
                            other => HandleError::Unknown(other),
                        });
                    }
                    Ok(h)
                }
            }
        })?;

        match NonNull::new(handle as *mut *mut u8) {
            Some(h) => Ok(RawHandle { handle: h }),
            None => {
                // Check what error the Memory Manager returned
                match HandleError::check() {
                    Ok(()) => Err(HandleError::OutOfMemory), // Handle is null but no error - assume OOM
                    Err(e) => Err(e),
                }
            }
        }
    }

    /// Create from a raw Mac OS handle.
    ///
    /// # Safety
    /// The handle must be valid and this RawHandle takes ownership.
    #[inline]
    pub unsafe fn from_raw(handle: sys::Handle) -> Option<Self> {
        NonNull::new(handle as *mut *mut u8).map(|h| RawHandle { handle: h })
    }

    /// Get the raw Mac OS handle. Does not transfer ownership.
    #[inline]
    pub fn as_raw(&self) -> sys::Handle {
        self.handle.as_ptr() as sys::Handle
    }

    /// Consume and return the raw handle, transferring ownership.
    #[inline]
    pub fn into_raw(self) -> sys::Handle {
        let raw = self.handle.as_ptr() as sys::Handle;
        core::mem::forget(self);
        raw
    }

    /// Get the current size of the handle's data.
    #[inline]
    pub fn size(&self) -> usize {
        let size = unsafe { sys::GetHandleSize(self.as_raw()) };
        size.max(0) as usize
    }

    /// Resize the handle's data block.
    ///
    /// This may cause relocation if the handle is unlocked.
    /// If locked, resize will fail if the block can't grow in place.
    #[inline]
    pub fn resize(&mut self, new_size: usize) -> Result<(), HandleError> {
        if new_size > sys::Size::MAX as usize {
            return Err(HandleError::OutOfMemory);
        }

        // Shrinking is always allowed; growing is the program's allocation.
        if new_size > self.size() && crate::mem::low_space() {
            return Err(HandleError::OutOfMemory);
        }
        crate::mem::guarded(|| unsafe {
            sys::SetHandleSize(self.as_raw(), new_size as sys::Size);
        });

        HandleError::check()
    }

    /// Lock the handle, preventing relocation.
    ///
    /// Returns the current pointer to the data.
    #[inline]
    pub fn lock(&self) -> *mut u8 {
        unsafe {
            sys::HLock(self.as_raw());
            *self.handle.as_ptr()
        }
    }

    /// Unlock the handle, allowing relocation.
    #[inline]
    pub fn unlock(&self) {
        unsafe {
            sys::HUnlock(self.as_raw());
        }
    }

    /// Move the handle high in the heap, then lock it.
    ///
    /// This is the preferred way to lock handles for extended use,
    /// as it reduces heap fragmentation.
    #[inline]
    pub fn lock_high(&self) -> *mut u8 {
        unsafe {
            crate::compat::h_lock_hi(self.as_raw());
            *self.handle.as_ptr()
        }
    }

    /// Move the handle high in the heap without locking.
    #[inline]
    pub fn move_high(&self) {
        unsafe {
            crate::compat::move_hhi(self.as_raw());
        }
    }

    /// Get the current master pointer (may be invalid if unlocked!).
    ///
    /// # Safety
    /// The returned pointer is only valid while the handle is locked.
    /// Using it after unlock is undefined behavior.
    #[inline]
    pub unsafe fn master_ptr(&self) -> *mut u8 {
        *self.handle.as_ptr()
    }

    /// Check if the handle has been purged.
    #[inline]
    pub fn is_purged(&self) -> bool {
        unsafe { (*self.handle.as_ptr()).is_null() }
    }

    /// Get the handle's state.
    #[inline]
    pub fn state(&self) -> HandleState {
        if self.is_purged() {
            HandleState::Purged
        } else {
            HandleState::Unlocked
        }
    }

    /// Make the handle purgeable.
    ///
    /// Purgeable handles may have their data discarded under memory pressure.
    #[inline]
    pub fn make_purgeable(&self) {
        unsafe {
            sys::HPurge(self.as_raw());
        }
    }

    /// Make the handle non-purgeable.
    #[inline]
    pub fn make_non_purgeable(&self) {
        unsafe {
            sys::HNoPurge(self.as_raw());
        }
    }

    /// Get the handle's state flags.
    ///
    /// Returns the lock, purgeable, and resource status of the handle.
    /// Use this with `set_flags` to save and restore handle state.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let flags = handle.get_flags();
    /// // ... do something that might change handle state ...
    /// handle.set_flags(flags); // restore original state
    /// ```
    #[inline]
    pub fn get_flags(&self) -> HandleFlags {
        HandleFlags::from_raw(unsafe { crate::compat::h_get_state(self.as_raw()) })
    }

    /// Set the handle's state flags.
    ///
    /// Restores the lock, purgeable, and resource status of the handle.
    /// Typically used with `get_flags` to save and restore handle state.
    #[inline]
    pub fn set_flags(&self, flags: HandleFlags) {
        unsafe {
            crate::compat::h_set_state(self.as_raw(), flags.to_raw());
        }
    }

    /// Check if the handle is currently locked.
    #[inline]
    pub fn is_locked(&self) -> bool {
        self.get_flags().is_locked()
    }

    /// Check if the handle is currently purgeable.
    #[inline]
    pub fn is_purgeable(&self) -> bool {
        self.get_flags().is_purgeable()
    }

    /// Get the maximum amount of temporary memory available.
    ///
    /// Returns the size of the largest contiguous block that can be allocated
    /// from temporary memory.
    #[inline]
    pub fn temp_max_mem() -> usize {
        crate::main_thread::assert_main("handle::RawHandle::temp_max_mem");
        if !crate::compat::trap_available(0xA88F) {
            return 0; // no temporary memory (see try_new_with_strategy)
        }
        let mut grow: sys::Size = 0;
        let size = unsafe { sys::TempMaxMem(&mut grow) };
        size.max(0) as usize
    }

    /// Get the total amount of free temporary memory.
    #[inline]
    pub fn temp_free_mem() -> usize {
        crate::main_thread::assert_main("handle::RawHandle::temp_free_mem");
        if !crate::compat::trap_available(0xA88F) {
            return 0;
        }
        let size = unsafe { sys::TempFreeMem() };
        size.max(0) as usize
    }
}

impl Drop for RawHandle {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            sys::DisposeHandle(self.as_raw());
        }
    }
}

// Not Send and not Sync: the Memory Manager is the main thread's, and a Mac OS 9
// task (a std thread) must not even dispose of a handle. See crate::main_thread.
impl !Send for RawHandle {}

// ============================================================================
// Toolbox interop (see the crate's docs): bytes in and out of a handle.
// ============================================================================

// In a module of their own: an `impl` written straight in this module would
// come before the impls that macros and derives make in the order the
// compiler numbers them, and change their symbols in every program (a no_std
// program's binary must not change).
mod interop_impls {
    use super::*;

    impl RawHandle {
        /// A new handle holding a copy of `bytes` (a `Vec<u8>`'s too:
        /// `RawHandle::try_from_bytes(&vec)`).
        #[inline]
        pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, HandleError> {
            let mut handle = Self::try_new(bytes.len())?;
            handle.with_bytes_mut(|block| block.copy_from_slice(bytes));
            Ok(handle)
        }

        /// Calls `f` with the handle's bytes, the block kept from moving while
        /// `f` runs (its locked state is put back after). A purged handle is
        /// given as no bytes.
        #[inline]
        pub fn with_bytes<R>(&self, f: impl FnOnce(&[u8]) -> R) -> R {
            let h = self.as_raw();
            unsafe {
                let size = self.size();
                if size == 0 || (*h).is_null() {
                    return f(&[]);
                }
                let state = crate::compat::h_get_state(h);
                sys::HLock(h);
                let result = f(core::slice::from_raw_parts(*h as *const u8, size));
                crate::compat::h_set_state(h, state);
                result
            }
        }

        /// [`with_bytes`](Self::with_bytes), to change them.
        #[inline]
        pub fn with_bytes_mut<R>(&mut self, f: impl FnOnce(&mut [u8]) -> R) -> R {
            let h = self.as_raw();
            unsafe {
                let size = self.size();
                if size == 0 || (*h).is_null() {
                    return f(&mut []);
                }
                let state = crate::compat::h_get_state(h);
                sys::HLock(h);
                let result = f(core::slice::from_raw_parts_mut(*h as *mut u8, size));
                crate::compat::h_set_state(h, state);
                result
            }
        }
    }

    impl TryFrom<&[u8]> for RawHandle {
        type Error = HandleError;

        /// [`RawHandle::try_from_bytes`].
        #[inline]
        fn try_from(bytes: &[u8]) -> Result<Self, HandleError> {
            Self::try_from_bytes(bytes)
        }
    }

    #[cfg(feature = "std")]
    impl From<&RawHandle> for std::vec::Vec<u8> {
        /// A copy of the handle's bytes, for std's side (a worker thread).
        #[inline]
        fn from(handle: &RawHandle) -> Self {
            handle.with_bytes(|bytes| bytes.to_vec())
        }
    }

    impl core::fmt::Display for HandleError {
        #[inline]
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            match *self {
                HandleError::OutOfMemory => f.write_str("not enough memory for the handle"),
                HandleError::NilHandle => f.write_str("the handle's master pointer is nil"),
                HandleError::InvalidHandle => f.write_str("the handle is not valid"),
                HandleError::SizeMismatch => f.write_str("the handle's size does not match"),
                HandleError::InvalidParameter => f.write_str("a parameter is not valid"),
                HandleError::Unknown(code) => write!(f, "Memory Manager error {code}"),
            }
        }
    }

    #[cfg(feature = "std")]
    impl std::error::Error for HandleError {}
}

// ============================================================================
// Large blocks: temporary memory where the system has it. In a module of
// their own, at the end, as above.
// ============================================================================

mod large_impls {
    use super::*;

    impl RawHandle {
        /// A zero-filled handle of `size` bytes for a large work buffer: from
        /// temporary memory (`TempNewHandle`, outside the application's
        /// partition) where the system has it and it has room, otherwise from
        /// the application heap (`NewHandleClear`). Main thread only.
        ///
        /// Temporary memory is used only where Gestalt says the system has
        /// real, tracked temporary memory (System 7: the Process Manager
        /// releases what a program still holds when it quits); see
        /// [`crate::compat::has_temp_memory`]. On older systems (a Macintosh
        /// Plus with System 3 has no Gestalt) and when temporary memory is
        /// short, the block comes from the application heap: a handle either
        /// way, with every Memory Manager call, to lend or pin.
        #[inline]
        pub fn try_new_large(size: usize) -> Result<Self, HandleError> {
            crate::main_thread::assert_main("handle::RawHandle::try_new_large");
            if crate::compat::has_temp_memory() {
                if let Ok(mut h) = Self::try_new_with_strategy(size, false, AllocStrategy::Temporary) {
                    h.with_bytes_mut(|bytes| bytes.fill(0));
                    return Ok(h);
                }
            }
            Self::try_new_with_strategy(size, true, AllocStrategy::Application)
        }

        /// True when the block is in the application heap (and not in
        /// temporary memory or the system heap).
        #[inline]
        pub fn in_application_heap(&self) -> bool {
            crate::main_thread::assert_main("handle::RawHandle::in_application_heap");
            unsafe { sys::HandleZone(self.as_raw()) == sys::ApplicationZone() }
        }
    }
}
