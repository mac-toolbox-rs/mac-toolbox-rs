//! Text for resources: the Mac's own character set, MacRoman.

/// Convert a Unicode character to MacRoman encoding.
pub fn char_to_macroman(c: char) -> Option<u8> {
    let code = c as u32;
    if code < 0x80 {
        return Some(code as u8);
    }

    const UNICODE_TO_MACROMAN: &[(char, u8)] = &[
        ('\u{00A0}', 0xCA),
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
        ('°', 0xA1),
        ('±', 0xB1),
        ('µ', 0xB5),
        ('¶', 0xA6),
        ('»', 0xC8),
        ('¿', 0xC0),
        ('Ä', 0x80),
        ('Å', 0x81),
        ('Æ', 0xAE),
        ('Ç', 0x82),
        ('É', 0x83),
        ('Ñ', 0x84),
        ('Ö', 0x85),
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
        ('ù', 0x9D),
        ('ú', 0x9C),
        ('û', 0x9E),
        ('ü', 0x9F),
        ('†', 0xA0),
        ('•', 0xA5),
        ('™', 0xAA),
        ('…', 0xC9),
        ('–', 0xD0),
        ('—', 0xD1),
        ('"', 0xD2),
        ('"', 0xD3),
        ('\u{2018}', 0xD4),
        ('\u{2019}', 0xD5),
        ('\u{F8FF}', 0xF0), // Apple logo
    ];

    for &(ch, byte) in UNICODE_TO_MACROMAN {
        if ch == c {
            return Some(byte);
        }
    }
    None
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

