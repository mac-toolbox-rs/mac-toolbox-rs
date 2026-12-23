//! The C library's memory plan, for programs that use std: how big the pool
//! is that `malloc` (and so Rust's global allocator) serves from, how much of
//! the application heap stays for the Toolbox, how many threads are made at
//! start-up, and how much temporary memory may be taken past the pool.
//!
//! A program declares its plan with [`mac_memory!`](crate::mac_memory); the
//! linker reads it, writes the resolved numbers back into it and computes the
//! SIZE resource from them, so that the Finder gives the program the memory
//! the plan needs. Without a declaration the C library uses its defaults and
//! the linker its default SIZE. The link options `--mac-pool`, `--mac-threads`
//! and so on (and `MAC_POOL`, ...) override what the program declares.
//!
//! [`TempBuffer`] is a block of temporary memory (outside the partition) for
//! large, short-lived data: it does not count against the pool. It starts at a
//! multiple of 16, as AltiVec's aligned loads need.
//!
//! [`memory_info`] and [`TempBuffer`] need the feature `std` and a C library
//! with the memory plan; they are not on A/UX, whose C library is UNIX's.

/// `'MEMC'`
const MAGIC: u32 = 0x4D45_4D43;
/// Unset: the default.
pub const AUTO: u16 = 0xFFFF;

/// The pool keeps its declared size: extra room in the partition stays in
/// the application heap (for the Toolbox) instead of going to the pool.
pub const POOL_FIXED: u16 = 0x0001;
/// No temporary-memory overflow: `malloc` fails when the pool is full (a thread: at once).
pub const NO_OVERFLOW: u16 = 0x0002;
/// Under MP, `pthread_create` from a task fails (EAGAIN) when no worker is
/// idle, instead of queuing the thread for the next worker that goes idle or
/// the main thread's next wait.
pub const STRICT_THREADS: u16 = 0x0004;
/// No alert when the partition is too small for the plan: the C library
/// shrinks the pool instead.
pub const NO_ALERT: u16 = 0x0008;
/// At exit, write the pool's use to stderr.
pub const REPORT: u16 = 0x0010;
const DECLARED: u16 = 0x4000;

/// `struct __mac_memory_config` of the C library (`<macmem.h>`): 48 bytes,
/// big-endian, as the linker reads and writes it. Sizes in bytes, 0 for the
/// default.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MemoryConfig {
    magic: u32,
    version: u16,
    flags: u16,
    pool: u32,
    pool_min: u32,
    toolbox: u32,
    threads: u16,
    proxies: u16,
    thread_stack: u32,
    overflow_max: u32,
    size_kb: u32,
    min_kb: u32,
    reserved: [u32; 2],
}

impl MemoryConfig {
    /// The defaults: what the C library uses without a declaration.
    pub const fn new() -> Self {
        MemoryConfig {
            magic: MAGIC,
            version: 1,
            flags: DECLARED,
            pool: 0,
            pool_min: 0,
            toolbox: 0,
            threads: AUTO,
            proxies: AUTO,
            thread_stack: 0,
            overflow_max: 0,
            size_kb: 0,
            min_kb: 0,
            reserved: [0; 2],
        }
    }
    /// The pool, in KiB.
    pub const fn pool_kb(mut self, kb: u32) -> Self {
        self.pool = kb * 1024;
        self
    }
    /// The least pool the program runs with, in KiB: a partition with less
    /// room shows an alert (unless [`NO_ALERT`]).
    pub const fn pool_min_kb(mut self, kb: u32) -> Self {
        self.pool_min = kb * 1024;
        self
    }
    /// The application heap kept free for the Toolbox, in KiB.
    pub const fn toolbox_kb(mut self, kb: u32) -> Self {
        self.toolbox = kb * 1024;
        self
    }
    /// The threads made at start-up (std's `thread::spawn` takes one of them).
    pub const fn threads(mut self, n: u16) -> Self {
        self.threads = n;
        self
    }
    /// Their stacks, in KiB.
    pub const fn thread_stack_kb(mut self, kb: u32) -> Self {
        self.thread_stack = kb * 1024;
        self
    }
    /// Thread Manager proxies made at start-up (PowerPC MP only).
    pub const fn proxies(mut self, n: u16) -> Self {
        self.proxies = n;
        self
    }
    /// The most temporary memory taken past the pool, in KiB.
    pub const fn overflow_max_kb(mut self, kb: u32) -> Self {
        self.overflow_max = kb * 1024;
        self
    }
    /// Flags: [`POOL_FIXED`], [`NO_OVERFLOW`], [`STRICT_THREADS`],
    /// [`NO_ALERT`], [`REPORT`], or-ed.
    pub const fn flags(mut self, flags: u16) -> Self {
        self.flags = DECLARED | (flags & 0x00FF);
        self
    }
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Declares the program's memory plan (see [`memplan`](crate::memplan)), once,
/// at the top level of the program's crate:
///
/// ```ignore
/// use mac_toolbox_core::memplan::{MemoryConfig, REPORT};
/// mac_toolbox_core::mac_memory!(MemoryConfig::new().pool_kb(2048).threads(8).flags(REPORT));
/// ```
#[macro_export]
macro_rules! mac_memory {
    ($config:expr) => {
        #[unsafe(no_mangle)]
        #[used]
        pub static __mac_memory_config: $crate::memplan::MemoryConfig = $config;
    };
}

/// What the C library reports about its memory (`__mac_memory_info`).
#[cfg(all(feature = "std", not(target_os = "aux")))]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct MemoryInfo {
    /// The application heap's room at start-up.
    pub room: u32,
    /// The pool, its free bytes and its largest free block.
    pub pool: u32,
    pub pool_free: u32,
    pub largest_free: u32,
    /// Bytes in use (all of malloc), and their peak.
    pub live: u32,
    pub peak_live: u32,
    /// Overflow (temporary memory or heap chunks) held now and at most.
    pub overflow_held: u32,
    pub overflow_peak: u32,
    pub chunks: u32,
    pub oldest_chunk_ticks: u32,
    /// Allocations a thread could not have at once (it waited for main, or failed).
    pub task_fails: u32,
    pub low_water_hits: u32,
    /// Threads made, their peak use, and starts left to the main thread.
    pub workers: u32,
    pub workers_busy_peak: u32,
    pub deferred_starts: u32,
    /// The least MaxBlock seen, and the Toolbox's reserve.
    pub toolbox_low: u32,
    pub toolbox: u32,
    /// 0 no threads, 1 cooperative, 2 MP; why the plan was cut short.
    pub mode: u32,
    pub mode_reason: u32,
    pub grows: u32,
    pub returns: u32,
    pub temp_free_start: u32,
    pub overflow_max: u32,
    pub flags: u32,
}

#[cfg(all(feature = "std", not(target_os = "aux")))]
unsafe extern "C" {
    fn __mac_memory_info(out: *mut MemoryInfo);
    fn __mac_temp_alloc(n: usize, handle: *mut *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn __mac_temp_free(handle: *mut core::ffi::c_void);
}

/// The C library's numbers about its memory now.
#[cfg(all(feature = "std", not(target_os = "aux")))]
pub fn memory_info() -> MemoryInfo {
    let mut info = MemoryInfo::default();
    // SAFETY: the C library fills the 24 words of the struct.
    unsafe { __mac_memory_info(&mut info) };
    info
}

/// A block of temporary memory (TempNewHandle, locked), outside the
/// partition: for large data that lives a short time, so that it does not
/// need room in the pool. Freed on drop. Only the main thread may make or drop
/// one (the Memory Manager is not for MP tasks); a task gets `None`.
///
/// The bytes start at a multiple of [`TempBuffer::ALIGN`] (16), for AltiVec.
/// The Memory Manager does not promise that: Mac OS 9.2.1 aligned every block
/// to 16 when measured, but Inside Macintosh speaks of 2 or 4 bytes. So the
/// block is a little larger, and the buffer starts at the first multiple of 16
/// in it. The block is locked, so the address stays.
#[cfg(all(feature = "std", not(target_os = "aux")))]
pub struct TempBuffer {
    ptr: core::ptr::NonNull<u8>,
    len: usize,
    handle: *mut core::ffi::c_void,
}

#[cfg(all(feature = "std", not(target_os = "aux")))]
impl TempBuffer {
    /// What the address of the first byte is a multiple of.
    pub const ALIGN: usize = 16;

    /// A buffer of `len` bytes, zeroed; `None` when temporary memory has no
    /// room (or on a system without it, or in an MP task).
    pub fn new(len: usize) -> Option<TempBuffer> {
        let mut handle = core::ptr::null_mut();
        // Room to start up to ALIGN - 1 bytes later.
        let size = len.max(1).checked_add(Self::ALIGN - 1)?;
        // SAFETY: the C library returns a locked block of size bytes and its
        // handle, or NULL.
        let p = unsafe { __mac_temp_alloc(size, &mut handle) };
        let block = core::ptr::NonNull::new(p as *mut u8)?;
        let start = block.as_ptr() as usize;
        // SAFETY: at most ALIGN - 1 bytes on, and the block has that many more
        // than len.
        let ptr = unsafe { block.add(start.next_multiple_of(Self::ALIGN) - start) };
        // SAFETY: the block has len bytes from ptr on.
        unsafe { core::ptr::write_bytes(ptr.as_ptr(), 0, len) };
        Some(TempBuffer { ptr, len, handle })
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(all(feature = "std", not(target_os = "aux")))]
impl core::ops::Deref for TempBuffer {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        // SAFETY: the block is locked and len bytes long for as long as self.
        unsafe { core::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

#[cfg(all(feature = "std", not(target_os = "aux")))]
impl core::ops::DerefMut for TempBuffer {
    fn deref_mut(&mut self) -> &mut [u8] {
        // SAFETY: as in deref, and self is borrowed mutably.
        unsafe { core::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

#[cfg(all(feature = "std", not(target_os = "aux")))]
impl Drop for TempBuffer {
    fn drop(&mut self) {
        // SAFETY: handle came from __mac_temp_alloc and is freed once.
        unsafe { __mac_temp_free(self.handle) };
    }
}
