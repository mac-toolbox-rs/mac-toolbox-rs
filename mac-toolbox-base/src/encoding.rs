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
    '–', '—', '\u{201C}', '\u{201D}', '\u{2018}', '\u{2019}', '÷', '◊',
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
/// The (Unicode character, MacRoman byte) pair of every byte from 0x80 up,
/// sorted by character for the binary search of [`char_to_macroman`]
/// (`MACROMAN_TO_UNICODE` turned around; a test checks the order and the
/// round trip of every byte).
pub const UNICODE_TO_MACROMAN: &[(char, u8)] = &[
    ('\u{00A0}', 0xCA), ('\u{00A1}', 0xC1), ('\u{00A2}', 0xA2), ('\u{00A3}', 0xA3),
    ('\u{00A5}', 0xB4), ('\u{00A7}', 0xA4), ('\u{00A8}', 0xAC), ('\u{00A9}', 0xA9),
    ('\u{00AA}', 0xBB), ('\u{00AB}', 0xC7), ('\u{00AC}', 0xC2), ('\u{00AE}', 0xA8),
    ('\u{00AF}', 0xF8), ('\u{00B0}', 0xA1), ('\u{00B1}', 0xB1), ('\u{00B4}', 0xAB),
    ('\u{00B5}', 0xB5), ('\u{00B6}', 0xA6), ('\u{00B7}', 0xE1), ('\u{00B8}', 0xFC),
    ('\u{00BA}', 0xBC), ('\u{00BB}', 0xC8), ('\u{00BF}', 0xC0), ('\u{00C0}', 0xCB),
    ('\u{00C1}', 0xE7), ('\u{00C2}', 0xE5), ('\u{00C3}', 0xCC), ('\u{00C4}', 0x80),
    ('\u{00C5}', 0x81), ('\u{00C6}', 0xAE), ('\u{00C7}', 0x82), ('\u{00C8}', 0xE9),
    ('\u{00C9}', 0x83), ('\u{00CA}', 0xE6), ('\u{00CB}', 0xE8), ('\u{00CC}', 0xED),
    ('\u{00CD}', 0xEA), ('\u{00CE}', 0xEB), ('\u{00CF}', 0xEC), ('\u{00D1}', 0x84),
    ('\u{00D2}', 0xF1), ('\u{00D3}', 0xEE), ('\u{00D4}', 0xEF), ('\u{00D5}', 0xCD),
    ('\u{00D6}', 0x85), ('\u{00D8}', 0xAF), ('\u{00D9}', 0xF4), ('\u{00DA}', 0xF2),
    ('\u{00DB}', 0xF3), ('\u{00DC}', 0x86), ('\u{00DF}', 0xA7), ('\u{00E0}', 0x88),
    ('\u{00E1}', 0x87), ('\u{00E2}', 0x89), ('\u{00E3}', 0x8B), ('\u{00E4}', 0x8A),
    ('\u{00E5}', 0x8C), ('\u{00E6}', 0xBE), ('\u{00E7}', 0x8D), ('\u{00E8}', 0x8F),
    ('\u{00E9}', 0x8E), ('\u{00EA}', 0x90), ('\u{00EB}', 0x91), ('\u{00EC}', 0x93),
    ('\u{00ED}', 0x92), ('\u{00EE}', 0x94), ('\u{00EF}', 0x95), ('\u{00F1}', 0x96),
    ('\u{00F2}', 0x98), ('\u{00F3}', 0x97), ('\u{00F4}', 0x99), ('\u{00F5}', 0x9B),
    ('\u{00F6}', 0x9A), ('\u{00F7}', 0xD6), ('\u{00F8}', 0xBF), ('\u{00F9}', 0x9D),
    ('\u{00FA}', 0x9C), ('\u{00FB}', 0x9E), ('\u{00FC}', 0x9F), ('\u{00FF}', 0xD8),
    ('\u{0131}', 0xF5), ('\u{0152}', 0xCE), ('\u{0153}', 0xCF), ('\u{0178}', 0xD9),
    ('\u{0192}', 0xC4), ('\u{02C6}', 0xF6), ('\u{02C7}', 0xFF), ('\u{02D8}', 0xF9),
    ('\u{02D9}', 0xFA), ('\u{02DA}', 0xFB), ('\u{02DB}', 0xFE), ('\u{02DC}', 0xF7),
    ('\u{02DD}', 0xFD), ('\u{03A9}', 0xBD), ('\u{03C0}', 0xB9), ('\u{2013}', 0xD0),
    ('\u{2014}', 0xD1), ('\u{2018}', 0xD4), ('\u{2019}', 0xD5), ('\u{201A}', 0xE2),
    ('\u{201C}', 0xD2), ('\u{201D}', 0xD3), ('\u{201E}', 0xE3), ('\u{2020}', 0xA0),
    ('\u{2021}', 0xE0), ('\u{2022}', 0xA5), ('\u{2026}', 0xC9), ('\u{2030}', 0xE4),
    ('\u{2039}', 0xDC), ('\u{203A}', 0xDD), ('\u{2044}', 0xDA), ('\u{20AC}', 0xDB),
    ('\u{2122}', 0xAA), ('\u{2202}', 0xB6), ('\u{2206}', 0xC6), ('\u{220F}', 0xB8),
    ('\u{2211}', 0xB7), ('\u{221A}', 0xC3), ('\u{221E}', 0xB0), ('\u{222B}', 0xBA),
    ('\u{2248}', 0xC5), ('\u{2260}', 0xAD), ('\u{2264}', 0xB2), ('\u{2265}', 0xB3),
    ('\u{25CA}', 0xD7), ('\u{F8FF}', 0xF0), ('\u{FB01}', 0xDE), ('\u{FB02}', 0xDF),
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
