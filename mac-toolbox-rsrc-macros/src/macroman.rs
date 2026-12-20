//! Text for resources: the Mac's own character set, MacRoman.

/// The Mac OS Roman table: mac-toolbox-base's own `encoding.rs`, compiled
/// here too (and, through this file, in mac-toolbox-gui-macros), so that a
/// resource's text is encoded as the run-time conversions encode it. One
/// table for every crate; the test below checks it.
#[path = "../../mac-toolbox-base/src/encoding.rs"]
#[allow(dead_code)]
mod table;

/// Convert a Unicode character to MacRoman encoding.
pub fn char_to_macroman(c: char) -> Option<u8> {
    table::char_to_macroman(c)
}

/// A string as MacRoman bytes. A character MacRoman does not have is an
/// error, which the macros report at the resource's definition.
pub fn encode(s: &str) -> Result<Vec<u8>, String> {
    s.chars()
        .map(|c| {
            char_to_macroman(c).ok_or_else(|| {
                format!("the character {:?} in {:?} is not in the Mac's character set (MacRoman)", c, s)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{char_to_macroman, encode, table};

    /// All 128 characters above ASCII, both ways, against base's table.
    #[test]
    fn the_resource_table_is_base_table() {
        for byte in 0x80..=0xFFu8 {
            let ch = table::MACROMAN_TO_UNICODE[byte as usize];
            assert_eq!(char_to_macroman(ch), Some(byte), "{ch:?}");
        }
        for &(ch, byte) in table::UNICODE_TO_MACROMAN {
            assert_eq!(table::macroman_to_char(byte), ch);
            assert_eq!(char_to_macroman(ch), Some(byte));
        }
        assert_eq!(encode("\u{201C}12 \u{20AC}\u{201D}"), Ok(vec![0xD2, b'1', b'2', b' ', 0xDB, 0xD3]));
        assert!(encode("\u{2713}").is_err());
    }
}
