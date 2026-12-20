//! The Memory Manager as a Rust allocator.
//!
//! `MacAllocator` keeps blocks in the application heap with `NewPtr` and
//! `DisposePtr`. It is an allocator for one collection
//! (`Vec::new_in(MacAllocator)`, `Box::new_in(value, MacAllocator)`), with or
//! without std, and without std also a program's global allocator.
//!
//! # A program without std
//!
//! `#[mac_main(with_alloc)]` gives the program a global allocator over the
//! Memory Manager (or write it yourself):
//!
//! ```rust,ignore
//! #![no_std]
//! #![no_main]
//!
//! extern crate alloc;
//! use mac_toolbox::alloc::MacAllocator;
//!
//! #[global_allocator]
//! static ALLOCATOR: MacAllocator = MacAllocator;
//!
//! use alloc::vec::Vec;
//!
//! #[mac_main]
//! fn main() {
//!     let mut v = Vec::new();
//!     v.push(1);
//! }
//! ```
//!
//! # With the feature `std`
//!
//! std's allocator (the C library's `malloc`, also `NewPtr` in the same heap)
//! is the global allocator, and every thread may use it. `MacAllocator` is
//! then only the allocator of a collection, the main thread's (its methods
//! panic on another thread): it does not implement `GlobalAlloc`, so
//! `#[global_allocator] static A: MacAllocator` does not compile ("the trait
//! bound `MacAllocator: GlobalAlloc` is not satisfied"), and
//! `#[mac_main(with_alloc)]` says to leave it out.

use core::alloc::{AllocError, Allocator, GlobalAlloc, Layout};
use core::ptr::NonNull;

/// Global allocator using Mac OS Memory Manager.
///
/// Uses `NewPtr` for allocation and `DisposePtr` for deallocation.
/// The Memory Manager guarantees 4-byte (word) alignment on PowerPC.
/// For higher alignment requirements, this allocator over-allocates
/// and stores the original pointer in metadata.
///
/// # Reallocation Optimization
///
/// The `realloc` implementation first attempts to resize the block in-place
/// using `SetPtrSize`. If that fails (e.g., due to fragmentation), it falls
/// back to allocating a new block, copying data, and freeing the old block.
///
/// # Threads (feature `std`)
///
/// The Memory Manager is the main thread's (see `main_thread`). As the
/// allocator of one collection (`Vec::new_in(MacAllocator)`), allocating or
/// freeing on another thread panics. With std it is not a global allocator
/// (see the module's docs): std's own allocator is, which every thread may
/// use.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacAllocator;

// The Memory Manager's `GlobalAlloc`: `MacAllocator`'s own without std; with
// std a private type's, which only `MacAllocator`'s `Allocator` uses (so that
// `MacAllocator` cannot be a program's `#[global_allocator]`).
mac_toolbox_base::__without_std! {
    type MemoryManager = MacAllocator;

    #[inline(always)]
    fn memory_manager(allocator: &MacAllocator) -> &MemoryManager {
        allocator
    }
}
mac_toolbox_base::__with_std! {
    #[derive(Clone, Copy)]
    struct MemoryManager;

    #[inline(always)]
    fn memory_manager(_: &MacAllocator) -> &'static MemoryManager {
        &MemoryManager
    }
}

unsafe impl GlobalAlloc for MemoryManager {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        #[cfg(feature = "std")]
        if !crate::main_thread::is_current() {
            return core::ptr::null_mut();
        }
        // NewPtr guarantees 4-byte alignment (word-aligned on PPC)
        // For higher alignment, we allocate extra and align manually
        if layout.align() <= 4 {
            crate::mem::program_alloc(core::ptr::null_mut(), || mac_toolbox_sys::NewPtr(layout.size() as mac_toolbox_sys::Size)) as *mut u8
        } else {
            // Allocate extra space: size + align + sizeof(usize) for metadata
            let total = layout.size() + layout.align() + core::mem::size_of::<usize>();
            let raw = crate::mem::program_alloc(core::ptr::null_mut(), || mac_toolbox_sys::NewPtr(total as mac_toolbox_sys::Size)) as *mut u8;
            if raw.is_null() {
                return core::ptr::null_mut();
            }
            // Align the pointer, store original before aligned region
            let aligned = align_ptr(raw, layout.align());
            // Store original pointer just before aligned region
            let meta = (aligned as *mut usize).sub(1);
            meta.write(raw as usize);
            aligned
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        #[cfg(feature = "std")]
        if !crate::main_thread::is_current() {
            return;
        }
        let raw = if layout.align() <= 4 {
            ptr
        } else {
            // Recover original pointer from metadata
            let meta = (ptr as *mut usize).sub(1);
            (*meta) as *mut u8
        };
        mac_toolbox_sys::DisposePtr(raw as mac_toolbox_sys::Ptr);
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        #[cfg(feature = "std")]
        if !crate::main_thread::is_current() {
            return core::ptr::null_mut();
        }
        if layout.align() <= 4 {
            crate::mem::program_alloc(core::ptr::null_mut(), || mac_toolbox_sys::NewPtrClear(layout.size() as mac_toolbox_sys::Size)) as *mut u8
        } else {
            // Fall back to alloc + memset for aligned allocations
            let ptr = self.alloc(layout);
            if !ptr.is_null() {
                core::ptr::write_bytes(ptr, 0, layout.size());
            }
            ptr
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        #[cfg(feature = "std")]
        if !crate::main_thread::is_current() {
            return core::ptr::null_mut();
        }
        // For simple 4-byte aligned allocations, try in-place resize first
        if layout.align() <= 4 {
            // Clear MemError and try SetPtrSize
            let _ = mac_toolbox_sys::MemError(); // Clear any previous error
            // Growing is refused in the low-space state (`mem::program_alloc`);
            // shrinking always works.
            let resize = || {
                mac_toolbox_sys::SetPtrSize(ptr as mac_toolbox_sys::Ptr, new_size as mac_toolbox_sys::Size);
                mac_toolbox_sys::MemError() == 0
            };
            let resized = if new_size <= layout.size() { resize() } else { crate::mem::program_alloc(false, resize) };
            if resized {
                return ptr; // In-place resize succeeded!
            }
        }

        // Fall back to alloc + copy + dealloc
        let new_layout = Layout::from_size_align_unchecked(new_size, layout.align());
        let new_ptr = self.alloc(new_layout);
        if !new_ptr.is_null() {
            let copy_size = if layout.size() < new_size {
                layout.size()
            } else {
                new_size
            };
            core::ptr::copy_nonoverlapping(ptr, new_ptr, copy_size);
            self.dealloc(ptr, layout);
        }
        new_ptr
    }
}

/// Align a pointer to the specified alignment, leaving space for metadata.
fn align_ptr(ptr: *mut u8, align: usize) -> *mut u8 {
    let addr = ptr as usize;
    // Reserve space for metadata (one usize before aligned region)
    let with_meta = addr + core::mem::size_of::<usize>();
    let aligned = (with_meta + align - 1) & !(align - 1);
    aligned as *mut u8
}

/// `MacAllocator` for one collection: `Vec::new_in(MacAllocator)` keeps that
/// vector in Memory Manager blocks whether or not the program has a global
/// allocator.
unsafe impl Allocator for MacAllocator {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        // The Memory Manager is the main thread's (a `Vec<T, MacAllocator>`
        // is `Send`, so this is checked here and not by the compiler).
        crate::main_thread::assert_main("alloc::MacAllocator::allocate");
        if layout.size() == 0 {
            // Nothing to allocate: any well-aligned address will do.
            let dangling = layout.align() as *mut u8;
            return Ok(NonNull::slice_from_raw_parts(unsafe { NonNull::new_unchecked(dangling) }, 0));
        }
        let block = unsafe { GlobalAlloc::alloc(memory_manager(self), layout) };
        NonNull::new(block).map(|p| NonNull::slice_from_raw_parts(p, layout.size())).ok_or(AllocError)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        crate::main_thread::assert_main("alloc::MacAllocator::deallocate");
        if layout.size() != 0 {
            GlobalAlloc::dealloc(memory_manager(self), ptr.as_ptr(), layout);
        }
    }
}
