//! mac-toolbox-base's `strings` and `encoding`, compiled on the development
//! computer so that their tests run there (see Cargo.toml). The modules are
//! base's own files; `crate::strings` and `crate::encoding` name them here as
//! there.
#![allow(dead_code)]

#[cfg(feature = "utf8")]
#[path = "../../src/encoding.rs"]
pub mod encoding;

#[path = "../../src/strings.rs"]
pub mod strings;

#[cfg(test)]
mod interop {
    use crate::strings::*;

    #[test]
    fn ascii_into_pascal_strings() {
        let p = Pstr255::try_from("Hello, Mac").unwrap();
        assert_eq!(p.as_bytes(), b"Hello, Mac");
        let p: Pstr15 = "fifteen chars!!".parse().unwrap();
        assert_eq!(p.len(), 15);
        assert_eq!(Pstr15::try_from(""), Ok(Pstr15::new()));
    }

    #[test]
    fn too_long() {
        let long = "x".repeat(300);
        assert_eq!(Pstr255::try_from(long.as_str()), Err(TextError::TooLong { len: 300, max: 255 }));
        assert_eq!(Pstr15::try_from("sixteen chars!!!"), Err(TextError::TooLong { len: 16, max: 15 }));
        assert_eq!(Pstr255::from_str_lossy(&long).len(), 255);
        assert_eq!(Pstr255::try_from(long.as_bytes()), Err(TextError::TooLong { len: 300, max: 255 }));
        assert_eq!(Pstr255::try_from(&long.as_bytes()[..255]).unwrap().len(), 255);
        let mut buf = [0u8; 4];
        assert_eq!(encode_macroman("abcdef", &mut buf), Err(TextError::TooLong { len: 6, max: 4 }));
        assert_eq!(encode_macroman_lossy("abcdef", &mut buf), 4);
        assert_eq!(&buf, b"abcd");
        assert_eq!(macroman_len(&long), Ok(300));
    }

    #[test]
    fn a_character_mac_os_roman_lacks() {
        // U+2713 CHECK MARK is in no Mac OS Roman.
        let text = "ok \u{2713} done";
        assert_eq!(Pstr255::try_from(text), Err(TextError::Unmappable { ch: '\u{2713}', at: 3 }));
        assert_eq!(macroman_len(text), Err(TextError::Unmappable { ch: '\u{2713}', at: 3 }));
        assert_eq!(Pstr255::from_str_lossy(text).as_bytes(), b"ok ? done");
        let shown = format!("{}", TextError::Unmappable { ch: '\u{2713}', at: 3 });
        assert!(shown.contains("not in Mac OS Roman"), "{shown}");
        let shown = format!("{}", TextError::TooLong { len: 300, max: 255 });
        assert!(shown.contains("300") && shown.contains("255"), "{shown}");
    }

    /// The limits: exactly the most a string holds, one more, nothing, and a
    /// NUL inside (a Pascal string counts its bytes; a NUL is a byte as any).
    #[test]
    fn limits() {
        let full = "y".repeat(255);
        let p = Pstr255::try_from(full.as_str()).unwrap();
        assert_eq!((p.len(), p.as_raw_buffer()[0], p.as_raw_buffer()[255]), (255, 255, b'y'));
        assert_eq!(full.parse::<Pstr255>().unwrap().len(), 255);
        let over = "y".repeat(256);
        assert_eq!(Pstr255::try_from(over.as_str()), Err(TextError::TooLong { len: 256, max: 255 }));
        assert_eq!(Pstr255::try_from(over.as_bytes()), Err(TextError::TooLong { len: 256, max: 255 }));
        assert_eq!(Pstr255::from_str_lossy(&over).len(), 255);
        for (len, max) in [(Pstr63::try_from(over.as_str()).unwrap_err(), 63), (Pstr32::try_from(over.as_str()).unwrap_err(), 32),
            (Pstr31::try_from(over.as_str()).unwrap_err(), 31), (Pstr27::try_from(over.as_str()).unwrap_err(), 27)] {
            assert_eq!(len, TextError::TooLong { len: 256, max });
        }
        assert_eq!(Pstr31::try_from(&full[..31]).unwrap().len(), 31);
        assert_eq!(Pstr31::try_from(&full[..32]), Err(TextError::TooLong { len: 32, max: 31 }));
        assert_eq!(Pstr31::from_str_lossy(&full).len(), 31);

        let empty = Pstr255::try_from("").unwrap();
        assert_eq!((empty.len(), empty.as_raw_buffer()[0]), (0, 0));
        assert_eq!(Pstr255::try_from(&b""[..]).unwrap().len(), 0);
        assert_eq!(Pstr255::from_str_lossy("").len(), 0);
        assert_eq!(macroman_len(""), Ok(0));
        assert_eq!(encode_macroman("", &mut []), Ok(0));
        assert_eq!(encode_macroman("a", &mut []), Err(TextError::TooLong { len: 1, max: 0 }));
        assert_eq!(encode_macroman_lossy("a", &mut []), 0);

        let nul = Pstr255::try_from("a\0b").unwrap();
        assert_eq!(nul.as_bytes(), b"a\0b");
        assert_eq!(Pstr255::try_from(&b"\0\0"[..]).unwrap().len(), 2);

        // The first thing wrong is what the error says: a character that
        // does not go before the end of the room, the room before a
        // character past it.
        let mut buf = [0u8; 2];
        assert_eq!(encode_macroman("\u{2713}abc", &mut buf), Err(TextError::Unmappable { ch: '\u{2713}', at: 0 }));
        assert_eq!(encode_macroman("abc\u{2713}", &mut buf), Err(TextError::TooLong { len: 4, max: 2 }));
    }

    /// With `utf8`: the limit counts Mac OS Roman bytes (characters), not
    /// UTF-8 bytes, and the lossy conversion cuts between characters.
    #[cfg(feature = "utf8")]
    #[test]
    fn limits_count_characters() {
        let full = "\u{e9}".repeat(255); // 510 bytes of UTF-8
        let p = Pstr255::try_from(full.as_str()).unwrap();
        assert_eq!(p.len(), 255);
        assert!(p.as_bytes().iter().all(|&b| b == 0x8E));
        let over = "\u{e9}".repeat(256);
        assert_eq!(Pstr255::try_from(over.as_str()), Err(TextError::TooLong { len: 256, max: 255 }));
        let cut = Pstr15::from_str_lossy(&over);
        assert_eq!(cut.as_bytes(), &[0x8E; 15]);
        // A character in two parts (e and a combining accent) is not the one
        // Mac OS Roman has: the accent does not go.
        assert_eq!(Pstr255::try_from("e\u{301}"), Err(TextError::Unmappable { ch: '\u{301}', at: 1 }));
        // Every byte, through a Pascal string and back.
        let all: Vec<u8> = (0..=254u8).collect();
        let p = Pstr255::try_from(all.as_slice()).unwrap();
        let text: String = p.as_bytes().iter().map(|&b| macroman_char(b)).collect();
        assert_eq!(Pstr255::try_from(text.as_str()).unwrap().as_bytes(), all.as_slice());
        assert_eq!(macroman_byte(macroman_char(255)), Some(255));
    }

    /// Without `utf8` there is no table: only ASCII goes in, and a byte above
    /// 0x7F comes out as U+FFFD.
    #[cfg(not(feature = "utf8"))]
    #[test]
    fn without_utf8_ascii_only() {
        assert_eq!(Pstr255::try_from("caf\u{e9}"), Err(TextError::Unmappable { ch: '\u{e9}', at: 3 }));
        assert_eq!(Pstr255::from_str_lossy("caf\u{e9}").as_bytes(), b"caf?");
        assert_eq!(macroman_char(0x8E), char::REPLACEMENT_CHARACTER);
        assert_eq!(macroman_byte('A'), Some(b'A'));
    }

    #[cfg(feature = "utf8")]
    #[test]
    fn mac_os_roman_both_ways() {
        let text = "Gr\u{fc}\u{df}e, caf\u{e9}, na\u{ef}ve \u{2014} 1\u{a2} \u{2260} \u{20ac}";
        let p = Pstr255::try_from(text).unwrap();
        // One byte a character.
        assert_eq!(p.len(), text.chars().count());
        // é is 0x8E, ü 0x9F, ß 0xA7, — 0xD1, € 0xDB in Mac OS Roman.
        assert!(p.as_bytes().contains(&0x8E) && p.as_bytes().contains(&0x9F) && p.as_bytes().contains(&0xA7));
        assert!(p.as_bytes().contains(&0xD1) && p.as_bytes().contains(&0xDB));
        assert_eq!(p.to_string(), text);
        for b in 0..=255u8 {
            let c = macroman_char(b);
            assert_eq!(macroman_byte(c), Some(b), "byte {b:#x} -> {c:?}");
        }
        // The table the reverse lookup searches is sorted (it was not:
        // U+03C0, U+0131, the Apple logo and others were not found), and the
        // double quotes are the curly ones (0xD2 and 0xD3 were ASCII '"').
        let table = crate::encoding::UNICODE_TO_MACROMAN;
        assert!(table.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(macroman_char(0xD2), '\u{201C}');
        assert_eq!(macroman_byte('\u{201D}'), Some(0xD3));
        assert_eq!(macroman_byte('"'), Some(b'"'));
        assert_eq!(Pstr15::try_from("\u{3c0} \u{f8ff}").unwrap().as_bytes(), &[0xB9, b' ', 0xF0]);
    }

    #[cfg(feature = "std")]
    #[test]
    fn std_strings_and_bytes() {
        let text = "Gr\u{fc}\u{df}e aus dem Thread \u{2014} caf\u{e9}";
        let bytes = to_macroman(text).unwrap();
        assert_eq!(bytes.len(), text.chars().count());
        assert_eq!(from_macroman(&bytes), text);
        assert_eq!(String::from(mstr::from_bytes(&bytes)), text);
        let p = Pstr255::try_from(bytes.as_slice()).unwrap();
        assert_eq!(String::from(&*p), text);
        assert_eq!(to_macroman("a\u{2713}"), Err(TextError::Unmappable { ch: '\u{2713}', at: 1 }));
        assert_eq!(to_macroman_lossy("a\u{2713}b"), b"a?b");
        let long = "\u{e9}".repeat(40_000);
        assert_eq!(to_macroman(&long).unwrap().len(), 40_000);
        let e: Box<dyn std::error::Error> = Box::new(TextError::TooLong { len: 1, max: 0 });
        assert!(!e.to_string().is_empty());
    }
}
