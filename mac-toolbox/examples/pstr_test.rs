//! Test Pascal string FFI compatibility.
//!
//! This example validates that our `pstr` type is correctly laid out for
//! Mac OS Toolbox FFI. It tests:
//! - Memory layout (length byte + character bytes)
//! - Pointer compatibility with Toolbox functions
//! - StringHandle FFI compatibility
//! - MacRoman encoding via the `p!` macro

#![no_std]
#![no_main]

use mac_toolbox::collections::StringHandle;
use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox::sys::{BlockMove, Size};
use mac_toolbox::{p, pstr};
use mac_toolbox_macros::mac_main;

/// Test that pstr memory layout matches Pascal string format.
fn test_memory_layout() -> bool {
    // Create a simple ASCII string
    let s = p!("Hello");

    // Get raw bytes - should be [5, 'H', 'e', 'l', 'l', 'o']
    let raw = s.as_raw_bytes();

    // Verify length byte
    if raw[0] != 5 {
        return false;
    }

    // Verify character bytes
    if raw[1] != b'H' || raw[2] != b'e' || raw[3] != b'l' || raw[4] != b'l' || raw[5] != b'o' {
        return false;
    }

    // Verify len() method
    if s.len() != 5 {
        return false;
    }

    // Verify as_bytes() excludes length byte
    let chars = s.as_bytes();
    if chars.len() != 5 || chars[0] != b'H' {
        return false;
    }

    true
}

/// Test that as_ptr() returns pointer to length byte (for Toolbox FFI).
fn test_pointer_ffi() -> bool {
    let s = p!("Test");

    // as_ptr() should point to the length byte
    let ptr = s.as_ptr();

    // Dereference to verify it's the length byte
    let len_byte = unsafe { *ptr };
    if len_byte != 4 {
        return false;
    }

    // Next byte should be 'T'
    let first_char = unsafe { *ptr.add(1) };
    if first_char != b'T' {
        return false;
    }

    true
}

/// Test MacRoman encoding via p! macro.
fn test_macroman_encoding() -> bool {
    // Test extended MacRoman characters
    // "Café" should encode as: [4, 'C', 'a', 'f', 0x8E]
    // where 0x8E is MacRoman for 'é'
    let s = p!("Café");

    let raw = s.as_raw_bytes();
    if raw[0] != 4 {
        return false;
    }
    if raw[1] != b'C' || raw[2] != b'a' || raw[3] != b'f' {
        return false;
    }
    // 'é' in MacRoman is 0x8E
    if raw[4] != 0x8E {
        return false;
    }

    // Test more MacRoman characters
    // "©™" should be [2, 0xA9, 0xAA]
    let s2 = p!("©™");
    let raw2 = s2.as_raw_bytes();
    if raw2[0] != 2 || raw2[1] != 0xA9 || raw2[2] != 0xAA {
        return false;
    }

    true
}

/// Test StringHandle with BlockMove (actual Toolbox FFI).
fn test_stringhandle_blockmove() -> bool {
    let original = p!("BlockMove Test");
    let sh = StringHandle::from_pstr(original);

    // Lock the handle and get pointer
    let guard = sh.lock();
    let src_ptr = guard.as_ptr();

    // Allocate a destination buffer on stack
    let mut dest_buf: [u8; 32] = [0; 32];

    // Use BlockMove to copy the Pascal string (length byte + chars)
    let copy_len = (guard.len() + 1) as Size; // +1 for length byte
    unsafe {
        BlockMove(
            src_ptr as *const core::ffi::c_void,
            dest_buf.as_mut_ptr() as *mut core::ffi::c_void,
            copy_len,
        );
    }

    // Verify the copy
    if dest_buf[0] != 14 {
        // "BlockMove Test" = 14 chars
        return false;
    }
    if dest_buf[1] != b'B' || dest_buf[14] != b't' {
        return false;
    }

    // Parse the destination as a pstr to fully validate
    let copied = pstr::from_bytes(&dest_buf[..15]).unwrap();
    if copied.len() != 14 {
        return false;
    }

    true
}

/// Test empty string handling.
fn test_empty_string() -> bool {
    let empty = p!("");

    if empty.len() != 0 {
        return false;
    }
    if !empty.is_empty() {
        return false;
    }

    // Raw bytes should just be [0]
    let raw = empty.as_raw_bytes();
    if raw.len() != 1 || raw[0] != 0 {
        return false;
    }

    // as_bytes() should return empty slice
    if !empty.as_bytes().is_empty() {
        return false;
    }

    true
}

/// Test StringHandle creation and access.
fn test_stringhandle() -> bool {
    let original = p!("StringHandle");
    let sh = StringHandle::from_pstr(original);

    // Lock and verify contents
    {
        let guard = sh.lock();
        if guard.len() != 12 {
            return false;
        }

        // Deref to &pstr and check
        let ps = &*guard;
        if ps.as_bytes()[0] != b'S' {
            return false;
        }
    }

    // Test mutable access
    let mut sh2 = StringHandle::from_pstr(p!("Mutable"));
    {
        let mut guard = sh2.lock_mut();
        guard.truncate(3); // "Mut"
    }

    // Verify truncation
    {
        let guard = sh2.lock();
        if guard.len() != 3 {
            return false;
        }
    }

    true
}

#[mac_main]
fn main() {
    // Run all tests, count failures
    let mut failed = 0;

    if !test_memory_layout() {
        failed += 1;
    }

    if !test_pointer_ffi() {
        failed += 1;
    }

    if !test_macroman_encoding() {
        failed += 1;
    }

    if !test_stringhandle_blockmove() {
        failed += 1;
    }

    if !test_empty_string() {
        failed += 1;
    }

    if !test_stringhandle() {
        failed += 1;
    }

    // Signal results via beeps
    // One short beep = all passed, multiple beeps = failures
    if failed == 0 {
        sys_beep(5); // Short beep = success!
        delay(10);
    } else {
        // Beep once for each failure
        for _ in 0..failed {
            sys_beep(30);
            delay(30);
        }
    }
}
