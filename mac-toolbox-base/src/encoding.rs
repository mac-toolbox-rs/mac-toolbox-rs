//! MacRoman encoding conversion utilities.
//!
//! MacRoman is the native character encoding used by Classic Mac OS.
//! This module provides conversion between MacRoman and Unicode (UTF-8).

/// MacRoman to Unicode lookup table.
///
/// Maps each MacRoman byte (0x00-0xFF) to its Unicode code point.
/// The first 128 entries (0x00-0x7F) are identical to ASCII.
/// The upper 128 entries (0x80-0xFF) contain Mac-specific characters.
pub const MACROMAN_TO_UNICODE: [char; 256] = [
    // 0x00-0x0F: Control characters (same as ASCII)
    '\u{0000}', '\u{0001}', '\u{0002}', '\u{0003}',
    '\u{0004}', '\u{0005}', '\u{0006}', '\u{0007}',
    '\u{0008}', '\u{0009}', '\u{000A}', '\u{000B}',
    '\u{000C}', '\u{000D}', '\u{000E}', '\u{000F}',
    // 0x10-0x1F: Control characters
    '\u{0010}', '\u{0011}', '\u{0012}', '\u{0013}',
    '\u{0014}', '\u{0015}', '\u{0016}', '\u{0017}',
    '\u{0018}', '\u{0019}', '\u{001A}', '\u{001B}',
    '\u{001C}', '\u{001D}', '\u{001E}', '\u{001F}',
    // 0x20-0x2F: Punctuation (same as ASCII)
    ' ', '!', '"', '#', '$', '%', '&', '\'',
    '(', ')', '*', '+', ',', '-', '.', '/',
    // 0x30-0x3F: Digits and punctuation (same as ASCII)
    '0', '1', '2', '3', '4', '5', '6', '7',
    '8', '9', ':', ';', '<', '=', '>', '?',
    // 0x40-0x4F: @ and uppercase letters (same as ASCII)
    '@', 'A', 'B', 'C', 'D', 'E', 'F', 'G',
    'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O',
    // 0x50-0x5F: Uppercase letters and punctuation (same as ASCII)
    'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W',
    'X', 'Y', 'Z', '[', '\\', ']', '^', '_',
    // 0x60-0x6F: Backtick and lowercase letters (same as ASCII)
    '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g',
    'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o',
    // 0x70-0x7F: Lowercase letters and DEL (same as ASCII)
    'p', 'q', 'r', 's', 't', 'u', 'v', 'w',
    'x', 'y', 'z', '{', '|', '}', '~', '\u{007F}',
    // 0x80-0x8F: MacRoman high characters
    'Ä', 'Å', 'Ç', 'É', 'Ñ', 'Ö', 'Ü', 'á',
    'à', 'â', 'ä', 'ã', 'å', 'ç', 'é', 'è',
    // 0x90-0x9F
    'ê', 'ë', 'í', 'ì', 'î', 'ï', 'ñ', 'ó',
    'ò', 'ô', 'ö', 'õ', 'ú', 'ù', 'û', 'ü',
    // 0xA0-0xAF
    '†', '°', '¢', '£', '§', '•', '¶', 'ß',
    '®', '©', '™', '´', '¨', '≠', 'Æ', 'Ø',
    // 0xB0-0xBF
    '∞', '±', '≤', '≥', '¥', 'µ', '∂', '∑',
    '∏', 'π', '∫', 'ª', 'º', 'Ω', 'æ', 'ø',
    // 0xC0-0xCF
    '¿', '¡', '¬', '√', 'ƒ', '≈', '∆', '«',
    '»', '…', '\u{00A0}', 'À', 'Ã', 'Õ', 'Œ', 'œ',
    // 0xD0-0xDF
    '–', '—', '"', '"', '\u{2018}', '\u{2019}', '÷', '◊',
    'ÿ', 'Ÿ', '⁄', '€', '‹', '›', '\u{FB01}', '\u{FB02}',
    // 0xE0-0xEF
    '‡', '·', '‚', '„', '‰', 'Â', 'Ê', 'Á',
    'Ë', 'È', 'Í', 'Î', 'Ï', 'Ì', 'Ó', 'Ô',
    // 0xF0-0xFF
    '\u{F8FF}', 'Ò', 'Ú', 'Û', 'Ù', 'ı', 'ˆ', '˜',
    '¯', '˘', '˙', '˚', '¸', '˝', '˛', 'ˇ',
];

/// Unicode to MacRoman lookup table.
///
/// Contains (Unicode code point, MacRoman byte) pairs, sorted by code point
/// for binary search. Only includes characters that differ from their byte value.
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

/// Convert a MacRoman byte to a Unicode character.
#[inline]
pub fn macroman_to_char(byte: u8) -> char {
    MACROMAN_TO_UNICODE[byte as usize]
}

/// Convert a Unicode character to a MacRoman byte.
///
/// Returns `Some(byte)` if the character can be represented in MacRoman,
/// `None` otherwise.
#[inline]
pub fn char_to_macroman(c: char) -> Option<u8> {
    // Fast path: ASCII characters (0x00-0x7F) map directly
    let code = c as u32;
    if code < 0x80 {
        return Some(code as u8);
    }

    // Binary search the lookup table
    match UNICODE_TO_MACROMAN.binary_search_by_key(&c, |&(ch, _)| ch) {
        Ok(idx) => Some(UNICODE_TO_MACROMAN[idx].1),
        Err(_) => None,
    }
}

/// Convert a MacRoman byte slice to a UTF-8 string, writing to the provided buffer.
///
/// Returns the number of bytes written to the buffer, or `None` if the buffer
/// is too small.
pub fn macroman_to_utf8(macroman: &[u8], buf: &mut [u8]) -> Option<usize> {
    let mut pos = 0;
    for &byte in macroman {
        let c = macroman_to_char(byte);
        let len = c.len_utf8();
        if pos + len > buf.len() {
            return None;
        }
        c.encode_utf8(&mut buf[pos..]);
        pos += len;
    }
    Some(pos)
}

/// Convert a UTF-8 string to MacRoman, writing to the provided buffer.
///
/// Characters that cannot be represented in MacRoman are replaced with '?'.
/// Returns the number of bytes written.
pub fn utf8_to_macroman(s: &str, buf: &mut [u8]) -> Option<usize> {
    let mut pos = 0;
    for c in s.chars() {
        if pos >= buf.len() {
            return None;
        }
        buf[pos] = char_to_macroman(c).unwrap_or(b'?');
        pos += 1;
    }
    Some(pos)
}

/// Convert a UTF-8 string to MacRoman, returning None if any character
/// cannot be represented.
pub fn utf8_to_macroman_exact(s: &str, buf: &mut [u8]) -> Option<usize> {
    let mut pos = 0;
    for c in s.chars() {
        if pos >= buf.len() {
            return None;
        }
        buf[pos] = char_to_macroman(c)?;
        pos += 1;
    }
    Some(pos)
}

/// Iterator that converts MacRoman bytes to Unicode characters.
pub struct MacRomanChars<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> MacRomanChars<'a> {
    /// Create a new iterator over MacRoman bytes.
    #[inline]
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }
}

impl Iterator for MacRomanChars<'_> {
    type Item = char;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.pos < self.bytes.len() {
            let c = macroman_to_char(self.bytes[self.pos]);
            self.pos += 1;
            Some(c)
        } else {
            None
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.bytes.len() - self.pos;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for MacRomanChars<'_> {}
