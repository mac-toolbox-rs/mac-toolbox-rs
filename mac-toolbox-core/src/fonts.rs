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

// Future: Font enumeration, FMGetFontFamilyFromName, etc.
