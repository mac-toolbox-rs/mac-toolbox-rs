//! Proc macros for Classic Mac OS Rust development.
//!
//! This crate provides the `#[cfm_main]` attribute macro that transforms
//! a user's `main()` function into a CFM-compatible entry point.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, Meta};

/// Transforms a `main()` function into a CFM-compatible entry point.
///
/// By default, this macro includes a global allocator using the Mac OS Memory Manager,
/// enabling use of `Vec`, `Box`, `String`, and other heap-allocated types from the
/// `alloc` crate.
///
/// This macro generates:
/// - `extern "C" fn __start() -> !` - The entry point called by CFM
/// - `#[panic_handler]` - Required panic handler for `no_std`
/// - `#[global_allocator]` - Mac OS Memory Manager allocator (unless `no_alloc` is specified)
///
/// # Attributes
///
/// - `#[cfm_main]` - Default, includes global allocator for heap allocation
/// - `#[cfm_main(no_alloc)]` - Disables the global allocator for minimal binary size
///
/// # Example (with allocator - default)
///
/// ```rust,ignore
/// #![no_std]
/// #![no_main]
///
/// extern crate alloc;
/// use alloc::vec::Vec;
/// use mac_toolbox_macros::cfm_main;
///
/// #[cfm_main]
/// fn main() {
///     let mut v = Vec::new();
///     v.push(42);
/// }
/// ```
///
/// # Example (without allocator)
///
/// ```rust,ignore
/// #![no_std]
/// #![no_main]
///
/// use mac_toolbox_macros::cfm_main;
///
/// extern "C" {
///     fn SysBeep(duration: i16);
/// }
///
/// #[cfm_main(no_alloc)]
/// fn main() {
///     unsafe { SysBeep(30); }
/// }
/// ```
#[proc_macro_attribute]
pub fn cfm_main(attr: TokenStream, input: TokenStream) -> TokenStream {
    let item_fn = parse_macro_input!(input as ItemFn);
    let block = &item_fn.block;

    // Parse attribute to check for no_alloc
    let no_alloc = if attr.is_empty() {
        false
    } else {
        let meta = parse_macro_input!(attr as Meta);
        match meta {
            Meta::Path(path) => path.is_ident("no_alloc"),
            _ => false,
        }
    };

    let allocator_code = if no_alloc {
        quote! {}
    } else {
        quote! {
            // ====================================================================
            // Allocator support (for `alloc` crate - Vec, Box, String, etc.)
            // Uses Mac OS Memory Manager via NewPtr/DisposePtr
            // ====================================================================

            mod __mac_alloc {
                // Import Memory Manager functions
                extern "C" {
                    pub fn NewPtr(byteCount: i32) -> *mut u8;
                    pub fn NewPtrClear(byteCount: i32) -> *mut u8;
                    pub fn DisposePtr(p: *mut u8);
                    pub fn SetPtrSize(p: *mut u8, newSize: i32);
                    pub fn MemError() -> i16;
                }

                /// Global allocator using Mac OS Memory Manager.
                ///
                /// Uses `NewPtr` for allocation and `DisposePtr` for deallocation.
                /// The Memory Manager guarantees 4-byte (word) alignment on PowerPC.
                /// For higher alignment requirements, this allocator over-allocates
                /// and stores the original pointer in metadata.
                pub struct MacAllocator;

                unsafe impl core::alloc::GlobalAlloc for MacAllocator {
                    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
                        // NewPtr guarantees 4-byte alignment (word-aligned on PPC)
                        // For higher alignment, we allocate extra and align manually
                        if layout.align() <= 4 {
                            NewPtr(layout.size() as i32)
                        } else {
                            // Allocate extra space: size + align + sizeof(usize) for metadata
                            let total = layout.size() + layout.align() + core::mem::size_of::<usize>();
                            let raw = NewPtr(total as i32);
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

                    unsafe fn dealloc(&self, ptr: *mut u8, layout: core::alloc::Layout) {
                        let raw = if layout.align() <= 4 {
                            ptr
                        } else {
                            // Recover original pointer from metadata
                            let meta = (ptr as *mut usize).sub(1);
                            (*meta) as *mut u8
                        };
                        DisposePtr(raw);
                    }

                    unsafe fn alloc_zeroed(&self, layout: core::alloc::Layout) -> *mut u8 {
                        if layout.align() <= 4 {
                            NewPtrClear(layout.size() as i32)
                        } else {
                            // Fall back to alloc + memset for aligned allocations
                            let ptr = self.alloc(layout);
                            if !ptr.is_null() {
                                core::ptr::write_bytes(ptr, 0, layout.size());
                            }
                            ptr
                        }
                    }

                    unsafe fn realloc(
                        &self,
                        ptr: *mut u8,
                        layout: core::alloc::Layout,
                        new_size: usize,
                    ) -> *mut u8 {
                        // For simple 4-byte aligned allocations, try in-place resize first
                        if layout.align() <= 4 {
                            // Clear MemError and try SetPtrSize
                            let _ = MemError();  // Clear any previous error
                            SetPtrSize(ptr, new_size as i32);
                            if MemError() == 0 {
                                return ptr;  // In-place resize succeeded!
                            }
                        }

                        // Fall back to alloc + copy + dealloc
                        let new_layout = core::alloc::Layout::from_size_align_unchecked(
                            new_size,
                            layout.align()
                        );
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
            }

            #[global_allocator]
            static __ALLOCATOR: __mac_alloc::MacAllocator = __mac_alloc::MacAllocator;
        }
    };

    let output = quote! {
        extern "C" {
            fn ExitToShell() -> !;
        }

        #[no_mangle]
        pub extern "C" fn __start() -> ! {
            #block
            unsafe { ExitToShell() }
        }

        #[panic_handler]
        fn _panic(_: &::core::panic::PanicInfo) -> ! {
            unsafe { ExitToShell() }
        }

        #allocator_code
    };

    TokenStream::from(output)
}

/// **DEPRECATED**: Use `#[cfm_main]` instead (allocator is now included by default).
///
/// This macro is kept for backward compatibility. It behaves identically to `#[cfm_main]`.
///
/// For programs without heap allocation, use `#[cfm_main(no_alloc)]`.
#[deprecated(since = "0.2.0", note = "Use #[cfm_main] instead (allocator is now included by default)")]
#[proc_macro_attribute]
pub fn cfm_main_alloc(attr: TokenStream, input: TokenStream) -> TokenStream {
    // Just delegate to cfm_main - it includes the allocator by default
    cfm_main(attr, input)
}
