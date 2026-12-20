//! MacRoman encoding support.
//!
//! Classic Mac OS uses MacRoman encoding for text. This module provides
//! compile-time conversion from UTF-8/Unicode to MacRoman.
//!
//! Note: Runtime conversion functions that require heap allocation are
//! only available in the proc-macro crate (`mac-toolbox-rsrc-macros`).
//! This crate is `no_std` and only provides the lookup table and
//! const conversion function.

/// The Mac OS Roman table: mac-toolbox-base's own `encoding.rs`, compiled
/// here too, so that this crate, the macros and the run-time conversions
/// share one table.
#[path = "../../mac-toolbox-base/src/encoding.rs"]
#[allow(dead_code)]
mod table;

/// Unicode to MacRoman lookup table.
///
/// Contains (Unicode code point, MacRoman byte) pairs, sorted by code point:
/// mac-toolbox-base's `encoding::UNICODE_TO_MACROMAN`, the one table of the
/// framework.
pub const UNICODE_TO_MACROMAN: &[(char, u8)] = table::UNICODE_TO_MACROMAN;

/// Convert a Unicode character to MacRoman byte.
///
/// Returns `Some(byte)` if the character can be represented in MacRoman,
/// or `None` if it cannot.
///
/// This is a const function that can be used at compile time.
pub const fn char_to_macroman(c: char) -> Option<u8> {
    let code = c as u32;
    // Fast path: ASCII (0x00-0x7F maps directly)
    if code < 0x80 {
        return Some(code as u8);
    }
    // Binary search the lookup table
    let mut low = 0usize;
    let mut high = UNICODE_TO_MACROMAN.len();
    while low < high {
        let mid = low + (high - low) / 2;
        let (ch, byte) = UNICODE_TO_MACROMAN[mid];
        if ch as u32 == code {
            return Some(byte);
        } else if (ch as u32) < code {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    None
}
