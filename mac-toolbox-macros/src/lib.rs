//! Proc macros for Classic Mac OS Rust development.
//!
//! This crate provides:
//! - `#[mac_main]` - Transforms a `main()` function into a CFM-compatible entry point
//! - `p!` - Creates Pascal string literals at compile time
//! - `p_rsrc!` - Creates Pascal strings loaded from shared STR# resource at runtime

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, LitStr, Meta, ReturnType, Type};

use base64::{engine::general_purpose::STANDARD, Engine};
use std::fs::{create_dir_all, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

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

/// Register a resource in the registry file.
fn register_resource_binary(
    type_code: &str,
    id: i16,
    name: &str,
    data: &[u8],
) -> Result<(), String> {
    let path = match resource_registry_path() {
        Some(p) => p,
        None => return Ok(()), // Not in build context
    };

    if let Some(parent) = path.parent() {
        let _ = create_dir_all(parent);
    }

    let base64_data = STANDARD.encode(data);
    let entry = format!("{}|{}|{}|{}\n", type_code, id, name, base64_data);

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("Failed to open registry file: {}", e))?;

    file.write_all(entry.as_bytes())
        .map_err(|e| format!("Failed to write to registry: {}", e))?;

    Ok(())
}

/// Get the resource registry file path.
fn resource_registry_path() -> Option<PathBuf> {
    if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
        let mut path = PathBuf::from(&manifest_dir);

        // Walk up to find workspace root
        loop {
            let cargo_toml = path.join("Cargo.toml");
            if cargo_toml.exists() {
                if let Ok(content) = std::fs::read_to_string(&cargo_toml) {
                    if content.contains("[workspace]") {
                        break;
                    }
                }
            }
            if !path.pop() {
                path = PathBuf::from(&manifest_dir);
                break;
            }
        }

        let resources_dir = path.join("target").join("resources");
        let _ = create_dir_all(&resources_dir);
        return Some(resources_dir.join("mac-toolbox.registry"));
    }
    None
}

/// Register the panic alert resources (called during macro expansion).
fn register_panic_resources() {
    // Generate and register ALRT resource
    let alrt_data = generate_panic_alrt_binary();
    if let Err(e) = register_resource_binary("ALRT", PANIC_ALERT_ID, "PANIC_ALRT", &alrt_data) {
        eprintln!("Warning: Failed to register panic ALRT: {}", e);
    }

    // Generate and register DITL resource
    let ditl_data = generate_panic_ditl_binary();
    if let Err(e) = register_resource_binary("DITL", PANIC_ALERT_ID, "PANIC_DITL", &ditl_data) {
        eprintln!("Warning: Failed to register panic DITL: {}", e);
    }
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
    let item_fn = parse_macro_input!(input as ItemFn);
    let fn_name = &item_fn.sig.ident;
    let block = &item_fn.block;
    let ret_type = &item_fn.sig.output;

    // Check if main returns Result
    let returns_result = is_result_type(ret_type);

    // Parse attribute to check for with_alloc
    let with_alloc = if attr.is_empty() {
        false
    } else {
        let meta = parse_macro_input!(attr as Meta);
        match meta {
            Meta::Path(path) => path.is_ident("with_alloc"),
            _ => false,
        }
    };

    let allocator_code = if with_alloc {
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

    // Always register panic alert resources - they're small and only used
    // if the panic_alert feature is enabled at the user crate level.
    register_panic_resources();

    // Generate panic handler - feature check happens in the GENERATED code,
    // not at proc-macro compile time. This allows the user's crate features
    // to control the behavior.
    let panic_handler = quote! {
        // Panic handler: The cfg check happens at the user crate's compile time
        #[cfg(feature = "panic_alert")]
        #[panic_handler]
        fn _panic(info: &::core::panic::PanicInfo) -> ! {
            // Extract location from PanicInfo
            // Pass raw pointers to avoid any method calls that might allocate
            // Note: info.message().as_str() doesn't work reliably on this target,
            // so we skip the message and just show the location
            if let Some(loc) = info.location() {
                let file = loc.file();
                let file_ptr = file.as_ptr();
                let file_len = file.len();
                let line = loc.line();
                let col = loc.column();

                ::mac_toolbox::panic::show_panic_alert_with_location(
                    file_ptr, file_len,
                    line, col
                )
            } else {
                ::mac_toolbox::panic::show_panic_alert_with_line(0)
            }
        }

        #[cfg(not(feature = "panic_alert"))]
        #[panic_handler]
        fn _panic(_: &::core::panic::PanicInfo) -> ! {
            unsafe { ExitToShell() }
        }
    };

    let output = quote! {
        extern "C" {
            fn ExitToShell() -> !;
        }

        #[no_mangle]
        pub extern "C" fn __start() -> ! {
            #main_call
            unsafe { ExitToShell() }
        }

        #panic_handler

        #allocator_code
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
                &*(__PSTR_DATA.as_slice() as *const [u8] as *const ::mac_toolbox::strings::pstr)
            }
        }
    };

    output.into()
}

// ============================================================================
// p_rsrc! macro - Resource-based Pascal string literals
// ============================================================================

/// Resource ID for the shared string list (high ID to avoid conflicts).
const SHARED_STR_RSRC_ID: i16 = 32000;

/// FNV-1a hash for content-addressable string deduplication.
///
/// Returns a 16-bit hash by XOR-folding a 32-bit FNV-1a hash.
fn fnv1a_hash(bytes: &[u8]) -> u16 {
    const FNV_OFFSET: u32 = 2166136261;
    const FNV_PRIME: u32 = 16777619;

    let mut hash = FNV_OFFSET;
    for &byte in bytes {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    // Fold to 16-bit (XOR high and low halves)
    ((hash >> 16) ^ hash) as u16
}

/// Determine the optimal Pstr type for a string of the given length (in MacRoman bytes).
fn optimal_pstr_type(len: usize) -> &'static str {
    if len <= 15 {
        "Pstr15"
    } else if len <= 27 {
        "Pstr27"
    } else if len <= 31 {
        "Pstr31"
    } else if len <= 32 {
        "Pstr32"
    } else if len <= 63 {
        "Pstr63"
    } else {
        "Pstr255"
    }
}

/// Get the registry file path for PSTR entries.
fn pstr_registry_path() -> Option<PathBuf> {
    if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
        let mut path = PathBuf::from(&manifest_dir);

        // Walk up to find workspace root
        loop {
            let cargo_toml = path.join("Cargo.toml");
            if cargo_toml.exists() {
                if let Ok(content) = std::fs::read_to_string(&cargo_toml) {
                    if content.contains("[workspace]") {
                        break;
                    }
                }
            }
            if !path.pop() {
                path = PathBuf::from(&manifest_dir);
                break;
            }
        }

        let resources_dir = path.join("target").join("resources");
        let _ = create_dir_all(&resources_dir);
        return Some(resources_dir.join("mac-toolbox.registry"));
    }
    None
}

/// Register a PSTR entry in the registry file.
fn register_pstr(hash: u16, macroman_bytes: &[u8]) -> Result<(), String> {
    let path = match pstr_registry_path() {
        Some(p) => p,
        None => return Ok(()), // Not in build context
    };

    if let Some(parent) = path.parent() {
        let _ = create_dir_all(parent);
    }

    let base64_data = STANDARD.encode(macroman_bytes);
    let entry = format!("PSTR|{}||{}\n", hash, base64_data);

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("Failed to open registry file: {}", e))?;

    file.write_all(entry.as_bytes())
        .map_err(|e| format!("Failed to write to registry: {}", e))?;

    Ok(())
}

/// Creates a Pascal string that is loaded from a shared STR# resource at runtime.
///
/// Unlike `p!` which embeds the string data directly in the binary, `p_rsrc!`
/// stores strings in a shared STR# resource in the resource fork. This reduces
/// binary size when using many inline strings.
///
/// # How It Works
///
/// 1. At compile time: The string is registered in the resource registry
/// 2. At build time: `macpak` collects all strings and creates a shared STR# resource
/// 3. At runtime: `GetIndString` loads the string from the resource fork
///
/// # Return Type
///
/// Returns an optimally-sized Pascal string buffer (`Pstr15`, `Pstr27`, etc.)
/// based on the string length. The buffer type implements `Borrow<pstr>` and
/// `Deref<Target = pstr>`, so it can be used anywhere a `&pstr` is expected.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_macros::p_rsrc;
///
/// // Load string from resource fork (not embedded in binary)
/// let msg = p_rsrc!("Hello, World!");
///
/// // Use with drawing functions
/// pen.draw_string(&msg);  // Pstr15 derefs to &pstr
/// ```
///
/// # Compile-Time Validation
///
/// Like `p!`, this macro validates at compile time that:
/// - All characters can be represented in MacRoman encoding
/// - The string length does not exceed 255 characters
///
/// # Trade-offs vs `p!`
///
/// | | `p!` | `p_rsrc!` |
/// |---|---|---|
/// | Binary size | Larger (strings embedded) | Smaller (strings in resource fork) |
/// | Runtime cost | Zero (static reference) | One `GetIndString` call (first use only) |
/// | Return type | `&'static pstr` | `&'static pstr` |
/// | Memory | No allocation | Static buffer (~16-256 bytes per unique string) |
///
/// Use `p_rsrc!` when you have many strings and want to minimize binary size.
/// Use `p!` for performance-critical paths where even first-call overhead matters.
#[proc_macro]
pub fn p_rsrc(input: TokenStream) -> TokenStream {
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

    // Convert UTF-8 to MacRoman (without length byte for hashing)
    let mut macroman_bytes = Vec::with_capacity(char_count);

    for (i, c) in s.chars().enumerate() {
        match char_to_macroman(c) {
            Some(byte) => macroman_bytes.push(byte),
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

    // Compute hash for deduplication
    let hash = fnv1a_hash(&macroman_bytes);

    // Register in the PSTR registry
    if let Err(e) = register_pstr(hash, &macroman_bytes) {
        eprintln!("Warning: Failed to register PSTR: {}", e);
    }

    // Determine optimal buffer size based on string length
    let buf_size = match optimal_pstr_type(macroman_bytes.len()) {
        "Pstr15" => 16usize,
        "Pstr27" => 28usize,
        "Pstr31" => 32usize,
        "Pstr32" => 33usize,
        "Pstr63" => 64usize,
        _ => 256usize,
    };
    let rsrc_id = SHARED_STR_RSRC_ID;
    let hash_lit = hash;

    // Generate output: static buffer with lazy initialization, returns &'static pstr
    let output = quote! {
        {
            // Static buffer for this string (initialized once on first use)
            static mut __PSTR_BUF: [u8; #buf_size] = [0u8; #buf_size];
            static mut __PSTR_LOADED: bool = false;

            // Hash computed at compile time (identifies this string)
            const __STRING_HASH: u16 = #hash_lit;

            // Safety: Classic Mac OS is single-threaded, so no data races.
            // The buffer is only written once on first access.
            unsafe {
                let buf_ptr = core::ptr::addr_of_mut!(__PSTR_BUF);
                let loaded_ptr = core::ptr::addr_of_mut!(__PSTR_LOADED);

                if !*loaded_ptr {
                    // First access: load from resource fork
                    let index = ::mac_toolbox::strings::lookup_shared_string(__STRING_HASH);
                    ::mac_toolbox_sys::GetIndString(
                        (*buf_ptr).as_mut_ptr(),
                        #rsrc_id,
                        index,
                    );
                    *loaded_ptr = true;
                }

                // Return reference to the static pstr
                // Safety: pstr is repr(transparent) over [u8]
                let len = (*buf_ptr)[0] as usize;
                &*((*buf_ptr).as_slice().get_unchecked(..len + 1) as *const [u8] as *const ::mac_toolbox::strings::pstr)
            }
        }
    };

    output.into()
}
