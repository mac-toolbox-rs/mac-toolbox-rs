//! mac-toolbox-base's `strings` and `encoding`, compiled on the development
//! computer so that their tests run there (see Cargo.toml). The modules are
//! base's own files; `crate::strings` and `crate::encoding` name them here as
//! there.
#![allow(dead_code)]

// For the tests of `p!` and `m!`: their output names
// `::mac_toolbox_core::strings`, which is this crate's `strings`.
#[cfg(test)]
extern crate self as mac_toolbox_core;

#[cfg(feature = "utf8")]
#[path = "../../src/encoding.rs"]
pub mod encoding;

#[path = "../../src/strings.rs"]
pub mod strings;

// The pure parts of `os` (calendar dates, the time zone record) and of
// `files` (which volume a path names).
#[path = "../../src/os/date.rs"]
pub mod date;
#[path = "../../src/files/volume_path.rs"]
pub mod volume_path;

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

/// One Mac OS Roman table: the compile-time literals (`p!`, `m!` of
/// mac-toolbox-macros), the resource macros' encoder and mac-toolbox-rsrc's
/// const lookup against base's table and run-time conversions.
#[cfg(all(test, feature = "utf8"))]
mod one_table {
    use crate::encoding::{MACROMAN_TO_UNICODE, UNICODE_TO_MACROMAN};
    use crate::strings::*;
    use mac_toolbox_macros::{m, p};

    /// The 128 characters of bytes 0x80 to 0xFF, in order, written out (not
    /// taken from the table, so that the table is checked against it).
    const HIGH: &str = "\
        ÄÅÇÉÑÖÜáàâäãåçéèêëíìîïñóòôöõúùûü\
        †°¢£§•¶ß®©™´¨≠ÆØ∞±≤≥¥µ∂∑∏π∫ªºΩæø\
        ¿¡¬√ƒ≈∆«»…\u{A0}ÀÃÕŒœ–—“”‘’÷◊ÿŸ⁄€‹›ﬁﬂ\
        ‡·‚„‰ÂÊÁËÈÍÎÏÌÓÔ\u{F8FF}ÒÚÛÙıˆ˜¯˘˙˚¸˝˛ˇ";

    #[test]
    fn base_table_is_the_written_one() {
        assert_eq!(HIGH.chars().count(), 128);
        for (i, ch) in HIGH.chars().enumerate() {
            assert_eq!(MACROMAN_TO_UNICODE[0x80 + i], ch, "byte {:#x}", 0x80 + i);
        }
    }

    /// Compile time = run time, both ways, all 128: `p!` and `m!` give the
    /// bytes 0x80..=0xFF for the text, as `Pstr255::try_from` and
    /// `to_macroman` do, and the bytes read back as the text.
    #[test]
    fn macros_match_base_for_every_high_character() {
        let expected: Vec<u8> = (0x80..=0xFFu8).collect();
        let lit: &pstr = p!("\
        ÄÅÇÉÑÖÜáàâäãåçéèêëíìîïñóòôöõúùûü\
        †°¢£§•¶ß®©™´¨≠ÆØ∞±≤≥¥µ∂∑∏π∫ªºΩæø\
        ¿¡¬√ƒ≈∆«»…\u{A0}ÀÃÕŒœ–—“”‘’÷◊ÿŸ⁄€‹›ﬁﬂ\
        ‡·‚„‰ÂÊÁËÈÍÎÏÌÓÔ\u{F8FF}ÒÚÛÙıˆ˜¯˘˙˚¸˝˛ˇ");
        assert_eq!(lit.as_bytes(), expected.as_slice());
        assert_eq!(lit, &*Pstr255::try_from(HIGH).unwrap());
        let mlit: &mstr = m!("\
        ÄÅÇÉÑÖÜáàâäãåçéèêëíìîïñóòôöõúùûü\
        †°¢£§•¶ß®©™´¨≠ÆØ∞±≤≥¥µ∂∑∏π∫ªºΩæø\
        ¿¡¬√ƒ≈∆«»…\u{A0}ÀÃÕŒœ–—“”‘’÷◊ÿŸ⁄€‹›ﬁﬂ\
        ‡·‚„‰ÂÊÁËÈÍÎÏÌÓÔ\u{F8FF}ÒÚÛÙıˆ˜¯˘˙˚¸˝˛ˇ");
        assert_eq!(mlit.as_bytes(), expected.as_slice());
        // Byte to character: each byte of the literal reads back as its character.
        let back: String = lit.as_bytes().iter().map(|&b| macroman_char(b)).collect();
        assert_eq!(back, HIGH);
        // The run-time table's own pairs, each way.
        for &(ch, byte) in UNICODE_TO_MACROMAN {
            assert_eq!(macroman_byte(ch), Some(byte));
            assert_eq!(mac_toolbox_rsrc::encoding::char_to_macroman(ch), Some(byte), "{ch:?}");
        }
        for byte in 0x80..=0xFFu8 {
            let ch = MACROMAN_TO_UNICODE[byte as usize];
            assert_eq!(mac_toolbox_rsrc::encoding::char_to_macroman(ch), Some(byte), "{ch:?}");
        }
        assert_eq!(mac_toolbox_rsrc::encoding::UNICODE_TO_MACROMAN, UNICODE_TO_MACROMAN);
    }

    /// The left double quote: the literal equals the run-time conversion
    /// (the macros' old table had ASCII '"' there, and no U+201C at all).
    #[test]
    fn left_quote_literal_equals_run_time() {
        assert_eq!(p!("“"), &*Pstr255::try_from("“").unwrap());
        assert_eq!(p!("“").as_bytes(), &[0xD2]);
        assert_eq!(p!("”€ ı π ﬁ").as_bytes(), Pstr255::try_from("”€ ı π ﬁ").unwrap().as_bytes());
        assert_eq!(m!("‚„“”").as_bytes(), &[0xE2, 0xE3, 0xD2, 0xD3]);
        // A const lookup works at compile time.
        const QUOTE: Option<u8> = mac_toolbox_rsrc::encoding::char_to_macroman('“');
        assert_eq!(QUOTE, Some(0xD2));
    }
}

/// The opt-in line-end conversions (std).
#[cfg(all(test, feature = "std"))]
mod line_ends {
    use crate::strings::*;
    use std::borrow::Cow;

    #[test]
    fn to_the_mac() {
        assert!(matches!(to_mac_line_ends("one line"), Cow::Borrowed("one line")));
        assert_eq!(to_mac_line_ends("a\nb\r\nc\n"), "a\rb\rc\r");
        assert_eq!(to_mac_line_ends("\n\n"), "\r\r");
        assert_eq!(to_mac_line_ends("\r\n"), "\r");
        assert_eq!(to_mac_line_ends("lone\rcr\nend"), "lone\rcr\rend");
        assert_eq!(to_mac_line_ends("caf\u{e9}\n\u{20ac}"), "caf\u{e9}\r\u{20ac}");
        // Not by itself: the conversions keep "\n".
        assert_eq!(to_macroman("a\nb").unwrap(), b"a\nb");
        assert_eq!(to_macroman(&to_mac_line_ends("a\nb")).unwrap(), b"a\rb");
    }

    #[test]
    fn from_the_mac() {
        assert!(matches!(from_mac_line_ends("one line"), Cow::Borrowed("one line")));
        assert_eq!(from_mac_line_ends("a\rb\r\nc\r"), "a\nb\nc\n");
        assert_eq!(from_mac_line_ends("\r\r\n\n"), "\n\n\n");
        assert_eq!(from_macroman(b"x\ry"), "x\ry");
        assert_eq!(from_mac_line_ends(&from_macroman(b"x\ry\r")), "x\ny\n");
        for text in ["", "a", "a\nb", "\n", "a\n\nb\n", "\u{e9}\n\u{fc}"] {
            assert_eq!(from_mac_line_ends(&to_mac_line_ends(text)), text);
        }
    }
}

/// Calendar dates (`os::DateTime`) and the time zone record (`os::Location`).
#[cfg(test)]
mod dates {
    use crate::date::*;

    fn dt(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8, day_of_week: u8) -> DateTime {
        DateTime { year, month, day, hour, minute, second, day_of_week }
    }

    #[test]
    fn known_moments() {
        assert_eq!(DateTime::from_unix_seconds(0), dt(1970, 1, 1, 0, 0, 0, 5));
        assert_eq!(DateTime::from_mac_seconds(0), dt(1904, 1, 1, 0, 0, 0, 6));
        assert_eq!(DateTime::from_mac_seconds(u32::MAX), dt(2040, 2, 6, 6, 28, 15, 2));
        // 2000-02-29 (a leap day of a 400th year), a Tuesday.
        assert_eq!(DateTime::from_unix_seconds(951_782_400 + 3_723), dt(2000, 2, 29, 1, 2, 3, 3));
        // 2026-12-17 12:34:56, a Thursday.
        assert_eq!(DateTime::from_unix_seconds(1_797_510_896), dt(2026, 12, 17, 12, 34, 56, 5));
        // 1900 is not a leap year: 1900-03-01 follows 1900-02-28.
        let feb28 = dt(1900, 2, 28, 0, 0, 0, 4).to_unix_seconds();
        assert_eq!(DateTime::from_unix_seconds(feb28 + 86_400), dt(1900, 3, 1, 0, 0, 0, 5));
        assert_eq!(DateTime::from_unix_seconds(-1), dt(1969, 12, 31, 23, 59, 59, 4));
        assert_eq!(MAC_EPOCH_TO_UNIX_EPOCH, dt(1904, 1, 1, 0, 0, 0, 0).to_unix_seconds().abs());
    }

    /// Every day from 1904 to 2040 (and some way around it): the inverse
    /// holds, days follow each other, and the weekday turns over by one.
    #[test]
    fn round_trip_every_day() {
        let mut prev = DateTime::from_unix_seconds(-MAC_EPOCH_TO_UNIX_EPOCH - 86_400 * 800);
        let mut secs = -MAC_EPOCH_TO_UNIX_EPOCH - 86_400 * 799 + 45_296;
        while secs < 2_500_000_000 {
            let d = DateTime::from_unix_seconds(secs);
            assert_eq!(d.to_unix_seconds(), secs, "{d:?}");
            assert_eq!((d.hour, d.minute, d.second), (12, 34, 56));
            assert_eq!(d.day_of_week, prev.day_of_week % 7 + 1);
            assert!(d > prev);
            assert!(d.day == prev.day + 1 || (d.day == 1 && (d.month == prev.month % 12 + 1)));
            prev = d;
            secs += 86_400;
        }
    }

    /// The local reading is the UTC count plus the offset: a non-zero zone,
    /// either side of UTC, across a day and a year end.
    #[test]
    fn offsets() {
        let utc = dt(2026, 12, 31, 23, 30, 0, 5).to_unix_seconds();
        assert_eq!(DateTime::from_unix_seconds(utc + 3_600), dt(2027, 1, 1, 0, 30, 0, 6));
        assert_eq!(DateTime::from_unix_seconds(utc - 5 * 3_600), dt(2026, 12, 31, 18, 30, 0, 5));
        assert_eq!(DateTime::from_unix_seconds(utc + 19_800), dt(2027, 1, 1, 5, 0, 0, 6));
    }

    #[test]
    fn location_record() {
        // UTC+1 with daylight saving on (+2 h): 7200 in the low 24 bits, 0x80 above.
        let l = Location::from_raw(1, 2, (0x80u32 << 24 | 7_200) as i32);
        assert_eq!(l, Location { latitude: 1, longitude: 2, gmt_offset: 7_200, dst: true });
        // UTC-5 without: 24-bit two's complement, sign-extended.
        let l = Location::from_raw(0, 0, (-18_000i32) & 0x00FF_FFFF);
        assert_eq!((l.gmt_offset, l.dst), (-18_000, false));
        // UTC-4 (EDT): -14400 with the high byte 0x80 (not 0xFF).
        let l = Location::from_raw(0, 0, ((0x80u32 << 24) | ((-14_400i32) as u32 & 0x00FF_FFFF)) as i32);
        assert_eq!((l.gmt_offset, l.dst), (-14_400, true));
        // A high byte of 0xFF (a negative offset written as a whole long) is DST on too.
        let l = Location::from_raw(0, 0, -18_000);
        assert_eq!((l.gmt_offset, l.dst), (-18_000, true));
        assert_eq!(Location::from_raw(0, 0, 0), Location::default());
    }
}

/// Which volume a path names (`files::volume_stats_of`).
#[cfg(test)]
mod volume_paths {
    use crate::volume_path::*;

    fn name(path: &str) -> Option<String> {
        let mut out = [0u8; 255];
        let n = volume_part(path.as_bytes()).write_name(&mut out)?;
        Some(String::from_utf8(out[..n].to_vec()).unwrap())
    }

    #[test]
    fn posix_and_mac_paths() {
        assert_eq!(name("/Macintosh HD/System Folder/Finder").as_deref(), Some("Macintosh HD:"));
        assert_eq!(name("//std-test//x").as_deref(), Some("std-test:"));
        assert_eq!(name("/Disk").as_deref(), Some("Disk:"));
        assert_eq!(name("/a:b/c").as_deref(), Some("a/b:"));
        assert_eq!(name("Macintosh HD:System Folder").as_deref(), Some("Macintosh HD:"));
        assert_eq!(name("Disk:").as_deref(), Some("Disk:"));
        for relative in ["", "file", ":folder:file", "folder/file", "./x", "../x", ":"] {
            assert_eq!(volume_part(relative.as_bytes()), VolumePart::Current, "{relative:?}");
        }
        assert_eq!(volume_part(b"/"), VolumePart::None);
        assert_eq!(volume_part(b"///"), VolumePart::None);
        let mut small = [0u8; 4];
        assert_eq!(volume_part(b"/Disk/x").write_name(&mut small), None);
    }
}
