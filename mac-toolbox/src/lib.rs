//! Rust bindings for PowerPC Classic Mac OS (System 7-9)
//!
//! This crate provides safe Rust wrappers for the Mac OS Toolbox APIs.
//!
//! # Memory Management
//!
//! Classic Mac OS uses relocatable memory blocks called "handles" to reduce heap
//! fragmentation. The Memory Manager can move handle data to compact the heap,
//! so handles must be locked before accessing their contents.
//!
//! This crate provides:
//! - [`MacAllocator`]: A global allocator using `NewPtr` for `Vec`, `String`, etc.
//! - [`Handle<T>`]: Safe wrapper for a single value in relocatable memory
//! - [`HVec<T>`]: A growable array using handle-based storage
//!
//! # Example
//!
//! ```rust,ignore
//! #![no_std]
//! #![no_main]
//!
//! use mac_toolbox::{beep, delay};
//! use mac_toolbox_macros::cfm_main;
//!
//! #[cfm_main]
//! fn main() {
//!     beep(30);
//!     delay(60);
//! }
//! ```
//!
//! # Using Handles
//!
//! ```rust,ignore
//! use mac_toolbox::handle::{Handle, HVec};
//!
//! // Single value in relocatable memory
//! let h = Handle::new(42u32)?;
//! {
//!     let guard = h.lock();  // immutable access
//!     assert_eq!(*guard, 42);
//! }
//! h.with_mut(|val| *val = 100);  // mutable access
//!
//! // Growable array in relocatable memory
//! let mut hv = HVec::new()?;
//! hv.push(1)?;
//! hv.push(2)?;
//! {
//!     let guard = hv.lock();
//!     for val in guard.iter() {
//!         // ...
//!     }
//! }
//! ```

#![no_std]

pub extern crate mac_toolbox_sys;

// Re-export raw FFI bindings for advanced users
pub use mac_toolbox_sys as sys;

// Error types
pub mod error;
pub use error::{check_mem_error, last_mem_error, MemResult, MemoryError};

// Allocator module
pub mod alloc;
pub use alloc::MacAllocator;

// Handle-based memory management
pub mod handle;
pub use handle::{HVec, HVecBuilder, HVecRef, HVecRefMut, Handle, HandleError, HandleRef, HandleRefMut, HandleState, RawHandle};

/// Play the system alert sound.
///
/// # Arguments
///
/// * `duration` - Duration in ticks (1/60th of a second). Typical values are 1-30.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::beep;
/// beep(30); // Beep for half a second
/// ```
#[inline(always)]
pub fn beep(duration: i16) {
    unsafe { mac_toolbox_sys::SysBeep(duration) }
}

/// Delay execution for a specified number of ticks.
///
/// # Arguments
///
/// * `ticks` - Number of ticks to delay (1 tick = 1/60th of a second).
///
/// # Returns
///
/// The actual number of ticks that elapsed.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::delay;
/// delay(60); // Delay for 1 second
/// ```
#[inline(always)]
pub fn delay(ticks: u32) -> u32 {
    let mut final_ticks: mac_toolbox_sys::c_ulong = 0;
    unsafe { mac_toolbox_sys::Delay(ticks as mac_toolbox_sys::c_ulong, &mut final_ticks) }
    final_ticks as u32
}

/// Get the current tick count.
///
/// Returns the number of ticks (1/60th of a second) since system startup.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::tick_count;
/// let ticks = tick_count();
/// ```
#[inline(always)]
pub fn tick_count() -> u32 {
    unsafe { mac_toolbox_sys::TickCount() as u32 }
}

/// Terminate the application and return to the Finder.
///
/// This function never returns.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::exit;
/// exit(); // Never returns
/// ```
#[inline(always)]
pub fn exit() -> ! {
    unsafe { mac_toolbox_sys::ExitToShell() }
    // ExitToShell is declared as returning () in the bindings,
    // but it actually never returns. Loop to satisfy the ! return type.
    #[allow(clippy::empty_loop)]
    loop {}
}

// ============================================================================
// Memory Manager utilities
// ============================================================================

/// Compact the application heap.
///
/// The Memory Manager will move unlocked relocatable blocks to create
/// the largest possible contiguous free block. Returns the size of the
/// largest contiguous free block after compaction.
///
/// # Arguments
///
/// * `needed` - The amount of contiguous space needed. The Memory Manager
///   will stop compacting once this much space is available.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::compact_mem;
/// let largest_block = compact_mem(0); // Compact as much as possible
/// ```
#[inline(always)]
pub fn compact_mem(needed: usize) -> usize {
    unsafe { mac_toolbox_sys::CompactMem(needed as mac_toolbox_sys::Size) as usize }
}

/// Get the total amount of free memory in the application heap.
///
/// This includes both relocatable and non-relocatable free space,
/// but the memory may be fragmented.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::free_mem;
/// let free = free_mem();
/// ```
#[inline(always)]
pub fn free_mem() -> usize {
    unsafe { mac_toolbox_sys::FreeMem() as usize }
}

/// Get the size of the largest contiguous free block.
///
/// Also compacts memory and returns the amount of additional space
/// that could be obtained by purging.
///
/// # Arguments
///
/// * `grow` - If provided, will be set to the amount of additional space
///   available by purging purgeable blocks.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::max_mem;
/// let mut purgeable = 0;
/// let largest = max_mem(Some(&mut purgeable));
/// ```
#[inline(always)]
pub fn max_mem(grow: Option<&mut usize>) -> usize {
    let mut grow_val: mac_toolbox_sys::Size = 0;
    let result = unsafe { mac_toolbox_sys::MaxMem(&mut grow_val) };
    if let Some(g) = grow {
        *g = grow_val as usize;
    }
    result as usize
}
