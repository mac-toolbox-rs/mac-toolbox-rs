//! Proc macros for Classic Mac OS Rust development.
//!
//! This crate provides the `#[cfm_main]` attribute macro that transforms
//! a user's `main()` function into a CFM-compatible entry point.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

/// Transforms a `main()` function into a CFM-compatible entry point.
///
/// This macro generates:
/// - `extern "C" fn __start() -> !` - The entry point called by CFM
/// - `#[panic_handler]` - Required panic handler for `no_std`
///
/// Note: This macro does NOT include heap allocation support. For programs
/// that need `Vec`, `Box`, `String`, etc., use `#[cfm_main_alloc]` instead.
///
/// # Example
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
/// #[cfm_main]
/// fn main() {
///     unsafe { SysBeep(30); }
/// }
/// ```
#[proc_macro_attribute]
pub fn cfm_main(_attr: TokenStream, input: TokenStream) -> TokenStream {
    let item_fn = parse_macro_input!(input as ItemFn);
    let block = &item_fn.block;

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

        // Note: For programs that need heap allocation (Vec, Box, String, etc.),
        // use the #[cfm_main_alloc] macro instead, which includes a global allocator.
    };

    TokenStream::from(output)
}

/// Transforms a `main()` function into a CFM-compatible entry point with heap allocation.
///
/// This macro generates:
/// - `extern "C" fn __start() -> !` - The entry point called by CFM
/// - `#[panic_handler]` - Required panic handler for `no_std`
/// - `#[global_allocator]` - Mac OS Memory Manager allocator for `alloc` crate
///
/// Use this macro when your program needs heap allocation (`Vec`, `Box`, `String`, etc.).
/// For simpler programs without heap allocation, use `#[cfm_main]` instead.
///
/// # Example
///
/// ```rust,ignore
/// #![no_std]
/// #![no_main]
///
/// extern crate alloc;
/// use alloc::vec::Vec;
/// use mac_toolbox_macros::cfm_main_alloc;
///
/// #[cfm_main_alloc]
/// fn main() {
///     let mut v = Vec::new();
///     v.push(42);
/// }
/// ```
#[proc_macro_attribute]
pub fn cfm_main_alloc(_attr: TokenStream, input: TokenStream) -> TokenStream {
    let item_fn = parse_macro_input!(input as ItemFn);
    let block = &item_fn.block;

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
            }

            /// Global allocator using Mac OS Memory Manager
            pub struct MacAllocator;

            unsafe impl core::alloc::GlobalAlloc for MacAllocator {
                unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
                    // Mac OS NewPtr guarantees 4-byte alignment
                    NewPtr(layout.size() as i32)
                }

                unsafe fn dealloc(&self, ptr: *mut u8, _layout: core::alloc::Layout) {
                    DisposePtr(ptr);
                }

                unsafe fn alloc_zeroed(&self, layout: core::alloc::Layout) -> *mut u8 {
                    NewPtrClear(layout.size() as i32)
                }

                unsafe fn realloc(
                    &self,
                    ptr: *mut u8,
                    layout: core::alloc::Layout,
                    new_size: usize,
                ) -> *mut u8 {
                    // Simple realloc: allocate new, copy, free old
                    let new_ptr = NewPtr(new_size as i32);
                    if !new_ptr.is_null() {
                        let copy_size = if layout.size() < new_size { layout.size() } else { new_size };
                        core::ptr::copy_nonoverlapping(ptr, new_ptr, copy_size);
                        DisposePtr(ptr);
                    }
                    new_ptr
                }
            }
        }

        #[global_allocator]
        static __ALLOCATOR: __mac_alloc::MacAllocator = __mac_alloc::MacAllocator;
    };

    TokenStream::from(output)
}
