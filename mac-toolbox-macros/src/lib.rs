//! Proc macros for Classic Mac OS Rust development.
//!
//! This crate provides:
//! - `#[mac_main]` - Transforms a `main()` function into a CFM-compatible entry point
//! - `p!` - Creates Pascal string literals at compile time

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, ItemFn, ItemStruct, LitStr, Meta, ReturnType, Type};

// Where the output finds the framework when the program depends on the
// `mac-toolbox` facade alone (shared with the other two macro crates).
#[allow(dead_code)]
#[path = "../../mac-toolbox-rsrc-macros/src/root.rs"]
mod root;


// ============================================================================
// Panic Alert Resources
// ============================================================================

/// Reserved resource ID for the panic alert.
const PANIC_ALERT_ID: i16 = 32100;

/// Position constant for AlertPositionMainScreen.
/// Matches `mac_toolbox_rsrc::DialogPosition::AlertPositionMainScreen`.
const ALERT_POSITION_MAIN_SCREEN: u16 = 0x300A;

/// Generate ALRT binary data for the panic handler.
fn generate_panic_alrt_binary() -> Vec<u8> {
    let mut data = Vec::with_capacity(14);
    // Alert dimensions: 360px wide, 130px tall
    // Position at 0,0 - we'll use auto-positioning via extended ALRT format.
    // The extended format adds 2 bytes for positioning code after the standard 12 bytes.
    data.extend_from_slice(&0i16.to_be_bytes()); // top
    data.extend_from_slice(&0i16.to_be_bytes()); // left
    data.extend_from_slice(&130i16.to_be_bytes()); // bottom (height)
    data.extend_from_slice(&360i16.to_be_bytes()); // right (width)
    data.extend_from_slice(&PANIC_ALERT_ID.to_be_bytes()); // DITL ID
    data.extend_from_slice(&0x5555u16.to_be_bytes()); // Stages: beep + bold button 1
    // Extended ALRT: positioning code (System 7+)
    data.extend_from_slice(&ALERT_POSITION_MAIN_SCREEN.to_be_bytes());
    data
}

/// Generate DITL binary data for the panic handler.
/// Uses ^0 placeholder for the panic message (set via ParamText).
fn generate_panic_ditl_binary() -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&1i16.to_be_bytes()); // 2 items (count - 1)

    // Item 1: OK button (must be first for default)
    // Centered at bottom of 360x130 dialog
    data.extend_from_slice(&0i32.to_be_bytes()); // handle placeholder
    data.extend_from_slice(&95i16.to_be_bytes()); // top
    data.extend_from_slice(&150i16.to_be_bytes()); // left
    data.extend_from_slice(&115i16.to_be_bytes()); // bottom
    data.extend_from_slice(&210i16.to_be_bytes()); // right
    data.push(4); // ctrlItem + btnCtrl (button)
    data.push(2); // "OK" length
    data.extend_from_slice(b"OK");

    // Item 2: Static text with ^0 placeholder (panic message via ParamText)
    // Leave room for stop icon on left (about 40px), text area is wider
    data.extend_from_slice(&0i32.to_be_bytes()); // handle placeholder
    data.extend_from_slice(&10i16.to_be_bytes()); // top
    data.extend_from_slice(&72i16.to_be_bytes()); // left (after icon)
    data.extend_from_slice(&80i16.to_be_bytes()); // bottom
    data.extend_from_slice(&350i16.to_be_bytes()); // right (wider)
    data.push(0x88); // statText + disabled
    let msg = b"^0"; // ParamText placeholder
    data.push(msg.len() as u8);
    data.extend_from_slice(msg);
    // Pad to even length if needed (^0 is 2 bytes, already even)

    data
}

/// A static that holds a resource, in the object file section `.mac_rsrc`.
/// The link step (`tools/mac_link.py`) collects these into the application's
/// resource fork. The record's layout is described in
/// `mac-toolbox-rsrc-macros/src/registry.rs`.
fn embed_resource(type_code: &[u8; 4], id: i16, data: &[u8]) -> proc_macro2::TokenStream {
    let mut bytes = Vec::with_capacity(20 + data.len());
    bytes.extend_from_slice(b"MacRsrc\x02");
    bytes.extend_from_slice(type_code);
    bytes.extend_from_slice(&id.to_be_bytes());
    bytes.extend_from_slice(&[0, 0]); // no attributes, no name
    bytes.extend_from_slice(&(data.len() as u32).to_be_bytes());
    bytes.extend_from_slice(data);
    let len = proc_macro2::Literal::usize_unsuffixed(bytes.len());
    let lit = proc_macro2::Literal::byte_string(&bytes);
    quote! {
        const _: () = {
            #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
            #[used]
            #[link_section = ".mac_rsrc"]
            static MAC_RESOURCE: [u8; #len] = *#lit;
        };
    }
}

/// The panic alert's resources (ALRT and DITL), as statics for the output.
fn panic_resources() -> proc_macro2::TokenStream {
    let alrt = embed_resource(b"ALRT", PANIC_ALERT_ID, &generate_panic_alrt_binary());
    let ditl = embed_resource(b"DITL", PANIC_ALERT_ID, &generate_panic_ditl_binary());
    quote!(#alrt #ditl)
}

/// Check if a return type is a Result type.
fn is_result_type(ret: &ReturnType) -> bool {
    match ret {
        ReturnType::Default => false,
        ReturnType::Type(_, ty) => {
            if let Type::Path(type_path) = ty.as_ref() {
                // Check if it's Result<...>
                type_path
                    .path
                    .segments
                    .last()
                    .map(|seg| seg.ident == "Result")
                    .unwrap_or(false)
            } else {
                false
            }
        }
    }
}

/// Transforms a `main()` function into a CFM-compatible entry point.
///
/// By default, this macro does NOT include a global allocator. The recommended
/// approach is to use handle-based types like `Handle<T>`, `HVec<T>`, and `HString`
/// which use the Mac OS Memory Manager directly without requiring a global allocator.
///
/// This macro generates:
/// - `extern "C" fn __start() -> !` - The entry point called by CFM
/// - `#[panic_handler]` - Required panic handler for `no_std`
/// - `#[global_allocator]` - Mac OS Memory Manager allocator (only if `with_alloc` is specified)
///
/// # Return Types
///
/// The main function can return either `()` or `Result<(), E>`:
///
/// - `fn main()` - Returns unit, program exits normally
/// - `fn main() -> Result<(), E>` - If `Ok(())`, exits normally. If `Err(_)`, currently
///   exits normally (future: will display an error alert)
///
/// # Early Exit
///
/// You can exit the program early in several ways:
///
/// - **`return`** - Returns from main, program exits normally via `ExitToShell()`
/// - **`return Ok(())`** / **`return Err(e)`** - For Result-returning main functions
/// - **`mac_toolbox::exit_to_shell()`** - Immediately terminates via `ExitToShell()`
///
/// # Attributes
///
/// - `#[mac_main]` - Default, no global allocator (use handle-based types)
/// - `#[mac_main(with_alloc)]` - Enables global allocator for `alloc` crate types (`Vec`, `Box`, `String`)
/// - `#[mac_main(std)]` - **No longer needed.** A program that uses Rust's standard library
///   (no `#![no_std]`, no `#![no_main]`; the framework crates with their feature `std`) writes
///   an ordinary `fn main`, which std's start-up calls; the framework does the rest by itself
///   (the panic alert's hook is installed before `main`, A/UX's environment is entered when the
///   Toolbox is started, and the `at_exit` hooks run when `main` returns or the program calls
///   `std::process::exit`). The attribute is still accepted, and gives the function back as it
///   is: `#[mac_main(std)] fn main() { .. }` is `fn main() { .. }`.
///
/// # Example (default - handle-based types)
///
/// ```rust,ignore
/// #![no_std]
/// #![no_main]
///
/// use mac_toolbox::handle::{HVec, HString};
/// use mac_toolbox_macros::mac_main;
///
/// #[mac_main]
/// fn main() -> Result<(), mac_toolbox::HandleError> {
///     let mut v = HVec::new();
///     v.push(42)?;
///
///     let s = HString::from_str("Hello, Mac!")?;
///     Ok(())
/// }
/// ```
///
/// # Example (with Result return type)
///
/// ```rust,ignore
/// #![no_std]
/// #![no_main]
///
/// use mac_toolbox::HandleError;
/// use mac_toolbox_macros::mac_main;
///
/// #[mac_main]
/// fn main() -> Result<(), HandleError> {
///     let h = mac_toolbox::Handle::new(42)?;
///     Ok(())
/// }
/// ```
///
/// # Example (early return)
///
/// ```rust,ignore
/// #![no_std]
/// #![no_main]
///
/// use mac_toolbox::{beep, exit};
/// use mac_toolbox_macros::mac_main;
///
/// #[mac_main]
/// fn main() {
///     if some_condition() {
///         return;  // Exit early, program terminates normally
///     }
///
///     if critical_error() {
///         exit_to_shell();  // Immediate termination
///     }
///
///     beep(30);
/// }
/// ```
///
/// # Example (with global allocator)
///
/// ```rust,ignore
/// #![no_std]
/// #![no_main]
///
/// extern crate alloc;
/// use alloc::vec::Vec;
/// use mac_toolbox_macros::mac_main;
///
/// #[mac_main(with_alloc)]
/// fn main() {
///     let mut v = Vec::new();
///     v.push(42);
/// }
/// ```
#[proc_macro_attribute]
pub fn mac_main(attr: TokenStream, input: TokenStream) -> TokenStream {
    mac_main_impl(attr, input, None)
}

/// `#[mac_main]`. `facade` is the root of the `mac-toolbox` facade's hidden
/// module when the program depends on the facade: the panic handler and the
/// std prologue are then the facade's (chosen by the facade's feature
/// `panic_alert`, not by one of the program's own), and the caller rewrites
/// the paths. Without it the output is that of `#[mac_main]` as it always was.
fn mac_main_impl(attr: TokenStream, input: TokenStream, facade: Option<&proc_macro2::TokenStream>) -> TokenStream {
    let item_fn = parse_macro_input!(input as ItemFn);
    let fn_name = &item_fn.sig.ident;
    let block = &item_fn.block;
    let ret_type = &item_fn.sig.output;

    // Check if main returns Result
    let returns_result = is_result_type(ret_type);

    // The attribute: `with_alloc`, `std`, or nothing.
    let (with_alloc, with_std) = if attr.is_empty() {
        (false, false)
    } else {
        let metas = parse_macro_input!(
            attr with syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated
        );
        let mut flags = (false, false);
        for meta in &metas {
            match meta {
                Meta::Path(path) if path.is_ident("with_alloc") => flags.0 = true,
                Meta::Path(path) if path.is_ident("std") => flags.1 = true,
                _ => {
                    return syn::Error::new_spanned(meta, "expected `with_alloc` or `std`")
                        .to_compile_error()
                        .into()
                }
            }
        }
        flags
    };
    if with_alloc && with_std {
        return syn::Error::new_spanned(
            &item_fn.sig,
            "`#[mac_main(std)]`: std has its global allocator (the C library's malloc); leave out `with_alloc`",
        )
        .to_compile_error()
        .into();
    }

    let allocator_code = if with_alloc {
        quote! {
            // With std (mac-toolbox-base's feature, which every crate of the
            // program shares) std's allocator is the global allocator.
            ::mac_toolbox_core::__with_std! {
                compile_error!(
                    "`#[mac_main(with_alloc)]` is for programs without std: with the feature `std` the global allocator is std's (the C library's malloc), on every thread. Leave out `with_alloc`; a std program's `main` is a plain `fn main` without `#[mac_main]`"
                );
            }

            // ====================================================================
            // Allocator support (for `alloc` crate - Vec, Box, String, etc.)
            // Uses Mac OS Memory Manager via NewPtr/DisposePtr
            // ====================================================================

            mod __mac_alloc {
                // The Memory Manager's calls, as plain byte-pointer functions.
                use ::mac_toolbox_core::sys;
                #[inline(always)]
                unsafe fn NewPtr(size: i32) -> *mut u8 { sys::NewPtr(size) as *mut u8 }
                #[inline(always)]
                unsafe fn NewPtrClear(size: i32) -> *mut u8 { sys::NewPtrClear(size) as *mut u8 }
                #[inline(always)]
                unsafe fn DisposePtr(p: *mut u8) { sys::DisposePtr(p as sys::Ptr) }
                #[inline(always)]
                unsafe fn SetPtrSize(p: *mut u8, size: i32) { sys::SetPtrSize(p as sys::Ptr, size) }
                #[inline(always)]
                unsafe fn MemError() -> i16 { sys::MemError() }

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
    } else {
        quote! {}
    };

    // Generate the main function call based on return type
    let main_call = if returns_result {
        quote! {
            // Define the user's main function with Result return type
            #[inline(always)]
            fn #fn_name() #ret_type #block

            // Call main and handle the result
            match #fn_name() {
                Ok(()) => {
                    // Success - exit normally
                }
                Err(_e) => {
                    // Error occurred
                    // TODO: In the future, display an alert dialog with the error
                    // For now, just exit cleanly
                }
            }
        }
    } else {
        quote! {
            // Define the user's main function (returns unit)
            #[inline(always)]
            fn #fn_name() #block

            // Call main
            #fn_name();
        }
    };

    // The panic alert's resources are always in the program: they are small,
    // and only used if the panic_alert feature is enabled at the user crate level.
    let panic_resources = panic_resources();

    // Generate panic handler - feature check happens in the GENERATED code,
    // not at proc-macro compile time. This allows the user's crate features
    // to control the behavior.
    let panic_handler = if let Some(root) = facade {
        quote! { #root::panic_handler! {} }
    } else { quote! {
        // Panic handler: The cfg check happens at the user crate's compile time
        #[cfg(feature = "panic_alert")]
        #[panic_handler]
        fn _panic(info: &::core::panic::PanicInfo) -> ! {
            // Get the panic message
            let message = info.message();

            // Extract location from PanicInfo
            if let Some(loc) = info.location() {
                ::mac_toolbox_core::panic::show_panic_alert_with_message(
                    &message,
                    loc.file(),
                    loc.line(),
                    loc.column()
                )
            } else {
                ::mac_toolbox_core::panic::show_panic_alert_with_message(
                    &message,
                    "<unknown>",
                    0,
                    0
                )
            }
        }

        #[cfg(not(feature = "panic_alert"))]
        #[panic_handler]
        fn _panic(_: &::core::panic::PanicInfo) -> ! {
            ::mac_toolbox_core::processes::exit_to_shell()
        }
    } };

    // With std the attribute is no longer needed, and gives the function
    // back as it is: the entry point is std's (the C library's start-up calls
    // the `main` that rustc makes, which runs this ordinary `fn main`), std
    // has the panic handler and the global allocator, and the framework does
    // what this used to write (mac-toolbox-base: `panic_alert` installs the
    // alert's hook before `main`, `init::init_graf` enters A/UX's
    // environment, `processes::at_exit` hooks run at the C library's `exit`;
    // the alert's resources are defined there too).
    if with_std {
        return TokenStream::from(quote! { #item_fn });
    }

    // The program's entry point is `main`, as in C:
    // - PowerPC: the Code Fragment Manager calls it (peflink's default entry).
    // - 68k: the SDK's start code (start.S, the first bytes of CODE 1) calls it
    //   after relocating the program.
    // - A/UX: its start-up code (maccrt0.o) calls it after `InitMac`, with
    //   argc, argv and envp, which are not looked at here.
    // With std (mac-toolbox-base's feature, which every crate of the program
    // shares) the attribute without `std` is a mistake: say so, before the
    // errors that follow from it (`exit_to_shell` is private, a second panic
    // handler). `with_alloc` has its own message above.
    let std_check = if with_alloc {
        quote! {}
    } else {
        quote! {
            ::mac_toolbox_core::__with_std! {
                compile_error!(
                    "`#[mac_main]` is for programs without std: with the feature `std` a program's `main` is a plain `fn main` without `#[mac_main]` (std has the entry point, the panic handler and the allocator)"
                );
            }
        }
    };

    let output = quote! {
        #std_check

        #[no_mangle]
        pub extern "C" fn main() -> ! {
            ::mac_toolbox_core::processes::enter();
            #main_call
            ::mac_toolbox_core::processes::exit_to_shell()
        }

        #panic_handler

        #allocator_code

        #panic_resources
    };

    TokenStream::from(output)
}

/// **DEPRECATED**: Use `#[mac_main(with_alloc)]` instead.
///
/// This macro is kept for backward compatibility. It enables the global allocator
/// for programs that need `alloc` crate types like `Vec`, `Box`, and `String`.
///
/// For new code, prefer handle-based types (`HVec`, `HString`, etc.) with plain `#[mac_main]`.
#[deprecated(since = "0.2.0", note = "Use #[mac_main(with_alloc)] instead")]
#[proc_macro_attribute]
pub fn mac_main_alloc(_attr: TokenStream, input: TokenStream) -> TokenStream {
    // Force with_alloc for backward compatibility
    let with_alloc_attr: TokenStream = "with_alloc".parse().unwrap();
    mac_main(with_alloc_attr, input)
}

// ============================================================================
// p! macro - Compile-time Pascal string literals
// ============================================================================

/// Unicode to MacRoman lookup table for the proc macro.
///
/// Contains (Unicode code point, MacRoman byte) pairs, sorted by code point.
const UNICODE_TO_MACROMAN: &[(char, u8)] = &[
    // Non-breaking space
    ('\u{00A0}', 0xCA),
    // Latin characters with diacritics
    ('¡', 0xC1),
    ('¢', 0xA2),
    ('£', 0xA3),
    ('¥', 0xB4),
    ('§', 0xA4),
    ('¨', 0xAC),
    ('©', 0xA9),
    ('ª', 0xBB),
    ('«', 0xC7),
    ('¬', 0xC2),
    ('®', 0xA8),
    ('¯', 0xF8),
    ('°', 0xA1),
    ('±', 0xB1),
    ('´', 0xAB),
    ('µ', 0xB5),
    ('¶', 0xA6),
    ('·', 0xE1),
    ('¸', 0xFC),
    ('º', 0xBC),
    ('»', 0xC8),
    ('¿', 0xC0),
    ('À', 0xCB),
    ('Á', 0xE7),
    ('Â', 0xE5),
    ('Ã', 0xCC),
    ('Ä', 0x80),
    ('Å', 0x81),
    ('Æ', 0xAE),
    ('Ç', 0x82),
    ('È', 0xE9),
    ('É', 0x83),
    ('Ê', 0xE6),
    ('Ë', 0xE8),
    ('Ì', 0xED),
    ('Í', 0xEA),
    ('Î', 0xEB),
    ('Ï', 0xEC),
    ('Ñ', 0x84),
    ('Ò', 0xF1),
    ('Ó', 0xEE),
    ('Ô', 0xEF),
    ('Õ', 0xCD),
    ('Ö', 0x85),
    ('Ø', 0xAF),
    ('Ù', 0xF4),
    ('Ú', 0xF2),
    ('Û', 0xF3),
    ('Ü', 0x86),
    ('ß', 0xA7),
    ('à', 0x88),
    ('á', 0x87),
    ('â', 0x89),
    ('ã', 0x8B),
    ('ä', 0x8A),
    ('å', 0x8C),
    ('æ', 0xBE),
    ('ç', 0x8D),
    ('è', 0x8F),
    ('é', 0x8E),
    ('ê', 0x90),
    ('ë', 0x91),
    ('ì', 0x93),
    ('í', 0x92),
    ('î', 0x94),
    ('ï', 0x95),
    ('ñ', 0x96),
    ('ò', 0x98),
    ('ó', 0x97),
    ('ô', 0x99),
    ('õ', 0x9B),
    ('ö', 0x9A),
    ('÷', 0xD6),
    ('ø', 0xBF),
    ('ù', 0x9D),
    ('ú', 0x9C),
    ('û', 0x9E),
    ('ü', 0x9F),
    ('ÿ', 0xD8),
    ('Ÿ', 0xD9),
    // Latin Extended-A
    ('Œ', 0xCE),
    ('œ', 0xCF),
    // Latin Extended-B
    ('ƒ', 0xC4),
    // Spacing Modifier Letters
    ('ˆ', 0xF6),
    ('˘', 0xF9),
    ('˙', 0xFA),
    ('˚', 0xFB),
    ('˛', 0xFE),
    ('˜', 0xF7),
    ('˝', 0xFD),
    // Greek
    ('π', 0xB9),
    ('Ω', 0xBD),
    // General Punctuation
    ('–', 0xD0),
    ('—', 0xD1),
    ('\u{2018}', 0xD4),
    ('\u{2019}', 0xD5),
    ('‚', 0xE2),
    ('"', 0xD2),
    ('"', 0xD3),
    ('„', 0xE3),
    ('†', 0xA0),
    ('‡', 0xE0),
    ('•', 0xA5),
    ('…', 0xC9),
    ('‰', 0xE4),
    ('‹', 0xDC),
    ('›', 0xDD),
    // Currency
    ('€', 0xDB),
    // Letterlike Symbols
    ('™', 0xAA),
    // Mathematical Operators
    ('∂', 0xB6),
    ('∆', 0xC6),
    ('∏', 0xB8),
    ('∑', 0xB7),
    ('√', 0xC3),
    ('∞', 0xB0),
    ('∫', 0xBA),
    ('≈', 0xC5),
    ('≠', 0xAD),
    ('≤', 0xB2),
    ('≥', 0xB3),
    // Geometric Shapes
    ('◊', 0xD7),
    // Ligatures
    ('\u{FB01}', 0xDE),
    ('\u{FB02}', 0xDF),
    // Apple logo (Private Use Area)
    ('\u{F8FF}', 0xF0),
    // Dotless i
    ('ı', 0xF5),
    // Caron
    ('ˇ', 0xFF),
    // Fraction slash
    ('⁄', 0xDA),
];

/// Convert a Unicode character to MacRoman byte (compile-time).
fn char_to_macroman(c: char) -> Option<u8> {
    let code = c as u32;
    // Fast path: ASCII
    if code < 0x80 {
        return Some(code as u8);
    }
    // Binary search the lookup table
    match UNICODE_TO_MACROMAN.binary_search_by_key(&c, |&(ch, _)| ch) {
        Ok(idx) => Some(UNICODE_TO_MACROMAN[idx].1),
        Err(_) => None,
    }
}

/// Creates a Pascal string literal at compile time.
///
/// This macro converts a UTF-8 string literal to MacRoman encoding and
/// produces a `&'static pstr` reference. The name `p!` follows the convention
/// of short macro names like `c!` for C strings.
///
/// # Compile-Time Validation
///
/// The macro validates at compile time that:
/// - All characters can be represented in MacRoman encoding
/// - The string length does not exceed 255 characters
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::p;
/// use mac_toolbox::strings::pstr;
///
/// // Simple ASCII string
/// const HELLO: &pstr = p!("Hello, World!");
///
/// // MacRoman characters work too
/// let cafe: &pstr = p!("Café");  // é becomes 0x8E
///
/// // Use with Toolbox functions
/// unsafe { SetWTitle(window, HELLO.as_ptr()); }
/// ```
///
/// # Errors
///
/// Compile error if:
/// - A character cannot be represented in MacRoman (e.g., Chinese characters)
/// - The string exceeds 255 characters
#[proc_macro]
pub fn p(input: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(input as LitStr);
    let s = lit.value();

    // Validate length
    let char_count = s.chars().count();
    if char_count > 255 {
        return syn::Error::new_spanned(
            lit,
            format!("Pascal string exceeds 255 characters (got {})", char_count),
        )
        .to_compile_error()
        .into();
    }

    // Convert UTF-8 to MacRoman
    let mut bytes = Vec::with_capacity(char_count + 1);
    bytes.push(char_count as u8); // Length byte

    for (i, c) in s.chars().enumerate() {
        match char_to_macroman(c) {
            Some(byte) => bytes.push(byte),
            None => {
                return syn::Error::new_spanned(
                    lit,
                    format!(
                        "Character '{}' (U+{:04X}) at position {} cannot be represented in MacRoman",
                        c, c as u32, i
                    ),
                )
                .to_compile_error()
                .into();
            }
        }
    }

    let len = bytes.len();

    // Generate output: a static byte array transmuted to &pstr
    let output = quote! {
        {
            const __PSTR_DATA: [u8; #len] = [#(#bytes),*];
            // Safety: pstr is repr(transparent) over [u8], and we've validated
            // that the length byte matches the data length
            unsafe {
                &*(__PSTR_DATA.as_slice() as *const [u8] as *const ::mac_toolbox_core::strings::pstr)
            }
        }
    };

    output.into()
}

/// Converts a UTF-8 string literal to MacRoman at compile time.
///
/// Returns `&'static mstr` containing the MacRoman-encoded string.
/// Unlike [`p!`], this macro has no length limit and produces a string
/// without a length prefix.
///
/// # Use Cases
///
/// - TextEdit content that may exceed 255 characters
/// - Any situation where MacRoman strings are needed without Pascal format
/// - Building [`MacString`] from compile-time content
///
/// # Compile-Time Validation
///
/// The macro validates at compile time that all characters can be
/// represented in MacRoman encoding.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::m;
/// use mac_toolbox::strings::mstr;
/// use mac_toolbox::collections::MacString;
///
/// // Compile-time MacRoman string
/// const WELCOME: &mstr = m!("Welcome to the editor!");
///
/// // Use with TextEdit
/// editor.set_text(m!("Hello with éxtended chars"));
///
/// // Use with MacString
/// let s = MacString::from_macroman(m!("Dynamic content").as_bytes());
///
/// // Long strings work fine (unlike p! which is limited to 255 chars)
/// let long_text: &mstr = m!("This can be as long as you want...");
///
/// // Iterate over characters
/// for c in m!("Héllo").chars() {
///     // c is a Unicode char
/// }
/// ```
///
/// # Errors
///
/// Compile error if a character cannot be represented in MacRoman
/// (e.g., Chinese characters, emoji).
#[proc_macro]
pub fn m(input: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(input as LitStr);
    let s = lit.value();

    // Convert UTF-8 to MacRoman (no length limit, no length byte)
    let mut bytes = Vec::with_capacity(s.len());

    for (i, c) in s.chars().enumerate() {
        match char_to_macroman(c) {
            Some(byte) => bytes.push(byte),
            None => {
                return syn::Error::new_spanned(
                    lit,
                    format!(
                        "Character '{}' (U+{:04X}) at position {} cannot be represented in MacRoman",
                        c, c as u32, i
                    ),
                )
                .to_compile_error()
                .into();
            }
        }
    }

    let len = bytes.len();

    let output = quote! {
        {
            const __MACROMAN_DATA: [u8; #len] = [#(#bytes),*];
            // Safety: all bytes are valid MacRoman (validated above)
            unsafe {
                ::mac_toolbox_core::strings::mstr::from_bytes_unchecked(&__MACROMAN_DATA[..])
            }
        }
    };

    output.into()
}

// ============================================================================
// #[manager] - Custom Manager Support
// ============================================================================

/// Attribute macro for creating custom Toolbox managers.
///
/// This macro reduces boilerplate when creating custom managers. It generates:
/// - A manager group type alias (e.g., `BeepManagers` from `BeepManager`)
/// - The `Manager` trait implementation
/// - A subsystem struct for the `ctx.get::<Manager>()` pattern
/// - The `HasSubsystem` trait implementation
/// - `HasManager` implementation for the new manager
///
/// # Attributes
///
/// - `depends_on`: The base manager group to extend (required)
/// - `group`: Custom name for the manager group type (optional, defaults to `{Manager}s`)
///
/// # Supported Base Groups
///
/// - `StandardManagers`: QuickDraw, FontManager, WindowManager, MenuManager, TextEdit, DialogManager, CursorManager
/// - `NetworkManagers`: OpenTransport + all StandardManagers
/// - `MinimalManagers`: QuickDraw, FontManager, WindowManager
///
/// # Naming Conventions
///
/// - Manager struct: as defined by user (e.g., `BeepManager`)
/// - Group type: `{Manager}s` (e.g., `BeepManagers`) unless `group =` is specified
/// - Subsystem struct: strip "Manager" suffix (e.g., `Beep`)
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_app::prelude::*;
/// use mac_toolbox_macros::manager;
///
/// #[manager(depends_on = StandardManagers)]
/// pub struct SoundManager;
///
/// impl SoundManager {
///     fn init() {
///         // Initialize the Sound Manager
///         unsafe { sys::SndInit() };
///     }
/// }
///
/// // Add methods to the auto-generated subsystem struct
/// impl Sound<'_> {
///     pub fn play(&self, res_id: i16) {
///         unsafe { sys::SndPlay(res_id) };
///     }
/// }
///
/// // Use the new manager group (SoundManagers was auto-generated)
/// impl Application<SoundManagers> for MyApp {
///     fn new(ctx: &mut AppContext<SoundManagers>) -> Self {
///         ctx.get::<SoundManager>().play(128);
///         Self
///     }
///
///     fn update(&mut self, event: Event, ctx: &mut AppContext<SoundManagers>) -> Command {
///         Command::None
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn manager(attr: TokenStream, input: TokenStream) -> TokenStream {
    let item_struct = parse_macro_input!(input as ItemStruct);
    let manager_name = &item_struct.ident;
    let vis = &item_struct.vis;

    // Parse attributes: #[manager(depends_on = ..., group = ...)]
    let mut group_name: Option<syn::Ident> = None;
    let mut depends_on: Option<syn::Ident> = None;

    let attr_parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("group") {
            let _: syn::Token![=] = meta.input.parse()?;
            group_name = Some(meta.input.parse()?);
        } else if meta.path.is_ident("depends_on") {
            let _: syn::Token![=] = meta.input.parse()?;
            depends_on = Some(meta.input.parse()?);
        }
        Ok(())
    });

    parse_macro_input!(attr with attr_parser);

    let depends_on = match depends_on {
        Some(d) => d,
        None => {
            return syn::Error::new_spanned(
                &item_struct.ident,
                "Missing `depends_on` attribute. Use #[manager(depends_on = StandardManagers)]",
            )
            .to_compile_error()
            .into();
        }
    };

    // Derive group name if not specified: BeepManager -> BeepManagers
    let manager_str = manager_name.to_string();
    let group_name = group_name.unwrap_or_else(|| {
        format_ident!("{}s", manager_name)
    });

    // Derive subsystem name by stripping "Manager" suffix
    let subsystem_name = if manager_str.ends_with("Manager") {
        format_ident!("{}", &manager_str[..manager_str.len() - 7])
    } else {
        format_ident!("{}Subsystem", manager_name)
    };

    // NOTE: We do NOT generate HasManager impls for base managers here.
    // A blanket impl in mac-toolbox-app/src/manager/set.rs handles transitivity:
    //   impl<Head, Tail, M> HasManager<M> for (Head, Tail) where Tail: HasManager<M>
    // This means if StandardManagers has CursorManager, then (BeepManager, StandardManagers)
    // automatically also has CursorManager.

    let output = quote! {
        // Original struct definition (pass through)
        #item_struct

        /// Manager group type alias created by #[manager].
        #vis type #group_name = (#manager_name, ::mac_toolbox_app::manager::#depends_on);

        impl ::mac_toolbox_app::manager::Manager for #manager_name {
            type Dependencies = ::mac_toolbox_app::manager::#depends_on;

            fn init() {
                Self::init()
            }
        }

        /// Subsystem struct for ctx.get::<#manager_name>() pattern.
        #vis struct #subsystem_name<'a> {
            _ctx: &'a mut ::mac_toolbox_app::manager::AppContextBase,
        }

        impl<'a> #subsystem_name<'a> {
            /// Create a new subsystem instance from the context.
            #[doc(hidden)]
            pub fn new(ctx: &'a mut ::mac_toolbox_app::manager::AppContextBase) -> Self {
                Self { _ctx: ctx }
            }
        }

        impl ::mac_toolbox_app::manager::HasSubsystem for #manager_name {
            type Subsystem<'a> = #subsystem_name<'a>;

            fn subsystem(ctx: &mut ::mac_toolbox_app::manager::AppContextBase) -> Self::Subsystem<'_> {
                #subsystem_name::new(ctx)
            }
        }

        // HasManager for the new manager itself
        // (Base managers are provided by the blanket impl in mac-toolbox-app)
        impl ::mac_toolbox_app::manager::HasManager<#manager_name> for #group_name {}
    };

    output.into()
}

// ============================================================================
// Entry points for the `mac-toolbox` facade
// ============================================================================
//
// The macros above again, for a program that depends on the `mac-toolbox`
// facade alone: the same output with its paths rewritten to the facade's
// hidden module (see `root.rs` in mac-toolbox-rsrc-macros). The facade
// re-exports them under the ordinary names; they are not for use by name.

/// `#[mac_main]` of the facade: `#[mac_main(crate = path, with_alloc | std)]`.
/// The panic alert follows the facade's feature `panic_alert`.
#[doc(hidden)]
#[proc_macro_attribute]
pub fn __facade_mac_main(attr: TokenStream, input: TokenStream) -> TokenStream {
    root::facade_attribute(attr.into(), input.into(), |root, attr, item| {
        mac_main_impl(attr.into(), item.into(), Some(root)).into()
    })
    .into()
}

/// `#[manager]` of the facade (feature `app`).
#[doc(hidden)]
#[proc_macro_attribute]
pub fn __facade_manager(attr: TokenStream, input: TokenStream) -> TokenStream {
    root::facade_attribute(attr.into(), input.into(), |_, attr, item| manager(attr.into(), item.into()).into()).into()
}

/// `p!` of the facade, which writes `__facade_p!(($crate::__private) "text")`.
#[doc(hidden)]
#[proc_macro]
pub fn __facade_p(input: TokenStream) -> TokenStream {
    match root::split_root_group(input.into()) {
        Ok((root, rest)) => root::rebase(p(rest.into()).into(), &root).into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// `m!` of the facade, as `__facade_p`.
#[doc(hidden)]
#[proc_macro]
pub fn __facade_m(input: TokenStream) -> TokenStream {
    match root::split_root_group(input.into()) {
        Ok((root, rest)) => root::rebase(m(rest.into()).into(), &root).into(),
        Err(e) => e.to_compile_error().into(),
    }
}
