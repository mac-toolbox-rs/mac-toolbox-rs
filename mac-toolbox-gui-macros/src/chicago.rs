//! How wide text is in the system font, Chicago 12, so that the items of a
//! window can be sized when the program is compiled.
//!
//! The widths are those of the system font in the Macintosh Plus ROM (the
//! font's own width table, characters 0 to 216). They are the same in every
//! later system that draws dialogs in Chicago 12. A character the font does
//! not have is drawn as its missing-character box, 10 wide.
use crate::macroman;

/// The width of each character, by its MacRoman code.
const WIDTHS: [u8; 256] = [
     0, 10, 10, 10, 10, 10, 10, 10, 10,  8, 10, 10, 10,  0, 10, 10,  // 00
    10, 11, 11,  9, 11, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10,  // 10
     4,  6,  7, 10,  7, 11, 10,  3,  5,  5,  7,  7,  4,  7,  4,  7,  // 20
     8,  8,  8,  8,  8,  8,  8,  8,  8,  8,  4,  4,  6,  8,  6,  8,  // 30
    11,  8,  8,  8,  8,  7,  7,  8,  8,  6,  7,  9,  7, 12,  9,  8,  // 40
     8,  8,  8,  7,  6,  8,  8, 12,  8,  8,  8,  5,  7,  5,  8,  8,  // 50
     6,  8,  8,  7,  8,  8,  6,  8,  8,  4,  6,  8,  4, 12,  8,  8,  // 60
     8,  8,  6,  7,  6,  8,  8, 12,  8,  8,  8,  5,  5,  5,  8,  8,  // 70
     8,  8,  8,  7,  9,  8,  8,  8,  8,  8,  8,  8,  8,  8,  8,  8,  // 80
     8,  8,  6,  6,  6,  6,  8,  8,  8,  8,  8,  8,  8,  8,  8,  8,  // 90
     5,  6,  7,  9,  7,  7,  9,  9, 10, 10, 11,  5,  6,  9, 11,  9,  // A0
    14,  7,  6,  6, 10, 10,  8,  9, 10, 11,  6,  7,  7, 10, 12,  8,  // B0
     8,  6,  7, 12,  6, 10,  9,  9,  9, 14,  8,  8,  8,  8, 11, 12,  // C0
     6, 10,  7,  7,  4,  4,  7,  9,  8, 10, 10, 10, 10, 10, 10, 10,  // D0
    10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10,  // E0
    10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10,  // F0
];

/// The width of `text` in pixels.
pub fn width(text: &str) -> i16 {
    match macroman::encode(text) {
        Ok(bytes) => bytes.iter().map(|b| WIDTHS[*b as usize] as i16).sum(),
        // The resource encoder reports the character; any width will do here.
        Err(_) => text.chars().count() as i16 * 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths() {
        assert_eq!(width(""), 0);
        assert_eq!(width("Name:"), 41);
        assert_eq!(width("Click Me"), 55);
        assert_eq!(width("WWW"), 36);
        assert_eq!(width("iii"), 12);
    }
}
