//! MacRoman encoding support.
//!
//! Classic Mac OS uses MacRoman encoding for text. This module provides
//! compile-time conversion from UTF-8/Unicode to MacRoman.
//!
//! Note: Runtime conversion functions that require heap allocation are
//! only available in the proc-macro crate (`mac-toolbox-rsrc-macros`).
//! This crate is `no_std` and only provides the lookup table and
//! const conversion function.

/// Unicode to MacRoman lookup table.
///
/// Contains (Unicode code point, MacRoman byte) pairs, sorted by code point.
/// This is the same table used in mac-toolbox-macros for the p! macro.
pub const UNICODE_TO_MACROMAN: &[(char, u8)] = &[
    // Non-breaking space
    ('\u{00A0}', 0xCA),
    // Latin characters with diacritics
    ('¡', 0xC1), ('¢', 0xA2), ('£', 0xA3), ('¥', 0xB4),
    ('§', 0xA4), ('¨', 0xAC), ('©', 0xA9), ('ª', 0xBB),
    ('«', 0xC7), ('¬', 0xC2), ('®', 0xA8), ('¯', 0xF8),
    ('°', 0xA1), ('±', 0xB1), ('´', 0xAB), ('µ', 0xB5),
    ('¶', 0xA6), ('·', 0xE1), ('¸', 0xFC), ('º', 0xBC),
    ('»', 0xC8), ('¿', 0xC0),
    ('À', 0xCB), ('Á', 0xE7), ('Â', 0xE5), ('Ã', 0xCC),
    ('Ä', 0x80), ('Å', 0x81), ('Æ', 0xAE), ('Ç', 0x82),
    ('È', 0xE9), ('É', 0x83), ('Ê', 0xE6), ('Ë', 0xE8),
    ('Ì', 0xED), ('Í', 0xEA), ('Î', 0xEB), ('Ï', 0xEC),
    ('Ñ', 0x84), ('Ò', 0xF1), ('Ó', 0xEE), ('Ô', 0xEF),
    ('Õ', 0xCD), ('Ö', 0x85), ('Ø', 0xAF), ('Ù', 0xF4),
    ('Ú', 0xF2), ('Û', 0xF3), ('Ü', 0x86),
    ('ß', 0xA7),
    ('à', 0x88), ('á', 0x87), ('â', 0x89), ('ã', 0x8B),
    ('ä', 0x8A), ('å', 0x8C), ('æ', 0xBE), ('ç', 0x8D),
    ('è', 0x8F), ('é', 0x8E), ('ê', 0x90), ('ë', 0x91),
    ('ì', 0x93), ('í', 0x92), ('î', 0x94), ('ï', 0x95),
    ('ñ', 0x96), ('ò', 0x98), ('ó', 0x97), ('ô', 0x99),
    ('õ', 0x9B), ('ö', 0x9A), ('÷', 0xD6), ('ø', 0xBF),
    ('ù', 0x9D), ('ú', 0x9C), ('û', 0x9E), ('ü', 0x9F),
    ('ÿ', 0xD8),
    ('Ÿ', 0xD9),
    // Latin Extended-A
    ('Œ', 0xCE), ('œ', 0xCF),
    // Latin Extended-B
    ('ƒ', 0xC4),
    // Spacing Modifier Letters
    ('ˆ', 0xF6), ('˘', 0xF9), ('˙', 0xFA), ('˚', 0xFB),
    ('˛', 0xFE), ('˜', 0xF7), ('˝', 0xFD),
    // Greek
    ('π', 0xB9), ('Ω', 0xBD),
    // General Punctuation
    ('–', 0xD0), ('—', 0xD1),
    ('\u{2018}', 0xD4), ('\u{2019}', 0xD5), ('‚', 0xE2),
    ('"', 0xD2), ('"', 0xD3), ('„', 0xE3),
    ('†', 0xA0), ('‡', 0xE0), ('•', 0xA5),
    ('…', 0xC9), ('‰', 0xE4), ('‹', 0xDC), ('›', 0xDD),
    // Currency
    ('€', 0xDB),
    // Letterlike Symbols
    ('™', 0xAA),
    // Mathematical Operators
    ('∂', 0xB6), ('∆', 0xC6), ('∏', 0xB8), ('∑', 0xB7),
    ('√', 0xC3), ('∞', 0xB0), ('∫', 0xBA),
    ('≈', 0xC5), ('≠', 0xAD), ('≤', 0xB2), ('≥', 0xB3),
    // Geometric Shapes
    ('◊', 0xD7),
    // Ligatures
    ('\u{FB01}', 0xDE), ('\u{FB02}', 0xDF),
    // Apple logo (Private Use Area)
    ('\u{F8FF}', 0xF0),
    // Dotless i
    ('ı', 0xF5),
    // Caron
    ('ˇ', 0xFF),
    // Fraction slash
    ('⁄', 0xDA),
];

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
