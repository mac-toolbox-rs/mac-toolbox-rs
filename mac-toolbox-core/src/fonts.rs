//! Font Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for Font Manager functions.
//! Note: Font Manager initialization is handled by [`mac_toolbox_app::MacApp`].

use crate::strings::{pstr, Pstr255};
use crate::sys;

/// The number of the font named `name`, for `GraphicsPen::text_font` and
/// TextEdit's styles (`GetFNum`), or `None` when this Mac does not have it.
/// Capitals do not matter. The numbers of most fonts differ between Macs, so
/// save a font's name and not its number.
#[inline]
pub fn font_number(name: &pstr) -> Option<i16> {
    crate::main_thread::assert_main("fonts::font_number");
    let mut number = 0;
    unsafe { sys::GetFNum(name.as_ptr(), &mut number) };
    if number != 0 {
        return Some(number);
    }
    // 0 is the system font's number and also means that there is no such font.
    let mut system = Pstr255::new();
    unsafe { sys::GetFontName(0, system.as_mut_ptr()) };
    if name.as_bytes().eq_ignore_ascii_case(system.as_bytes()) { Some(0) } else { None }
}

/// The name of a font's number (`GetFontName`), empty when there is no such
/// font.
#[inline]
pub fn font_name(number: i16) -> Pstr255 {
    crate::main_thread::assert_main("fonts::font_name");
    let mut name = Pstr255::new();
    unsafe { sys::GetFontName(number, name.as_mut_ptr()) };
    name
}

/// Whether the font has a bitmap of its own in this size, or an outline
/// (`RealFont`): other sizes are drawn from a scaled bitmap, which is hard to
/// read.
#[inline]
pub fn is_real(number: i16, size: i16) -> bool {
    crate::main_thread::assert_main("fonts::is_real");
    unsafe { sys::RealFont(number, size) != 0 }
}

/// A use of text for which the user chooses the font in the control panel
/// Appearance (`ThemeFontID`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum ThemeFont {
    /// Menus and headings (Large System Font).
    System = 0,
    /// Explanations and labels (Small System Font).
    SmallSystem = 1,
    /// Lists and icons (Views Font), whose size the user sets too.
    Views = 3,
}

/// The font that the user has chosen for this use, its size and its style
/// (`GetThemeFont`); `None` without Appearance 1.0.
pub fn theme_font(font: ThemeFont) -> Option<(Pstr255, i16, u8)> {
    mac_toolbox_base::__shared_calls! { Calls from b"\x0DAppearanceLib" {
        get = b"\x0CGetThemeFont": fn(u32, i32, *mut u8, *mut i16, *mut u8) -> i32;
    }}
    crate::main_thread::assert_main("fonts::theme_font");
    const SYSTEM_SCRIPT: i32 = -1;
    let calls = Calls::get()?;
    let (mut name, mut size, mut style) = (Pstr255::new(), 0, 0);
    // SAFETY: places for the results.
    let error = unsafe { (calls.get)(font as u32, SYSTEM_SCRIPT, name.as_mut_ptr(), &mut size, &mut style) };
    if error == 0 { Some((name, size, style)) } else { None }
}
