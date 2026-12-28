//! The look of controls as the Mac draws them, for a program that draws its
//! own: tabs like those of the control panel Appearance (Appearance Manager
//! 1.1, Mac OS 8.5 and later, in PowerPC programs).
//!
//! Every call draws in the current port and gives `false` without having
//! drawn where the Mac can't do it. The colors of the pen are other ones
//! after it.

use crate::quickdraw::{GraphicsPen, Rect};

mac_toolbox_base::__shared_calls! { Calls from b"\x0DAppearanceLib" {
    tab = b"\x0CDrawThemeTab": fn(*const crate::sys::Rect, u32, u32, *mut u8, u32) -> i32;
    pane = b"\x10DrawThemeTabPane": fn(*const crate::sys::Rect, u32) -> i32;
    background = b"\x12SetThemeBackground": fn(i32, i32, u32) -> i32;
}}

/// How far a small tab stands out of its pane, and a large one.
pub const SMALL_TAB: i16 = 16;
pub const LARGE_TAB: i16 = 21;
/// A tab's rectangle reaches so far into the pane.
pub const TAB_OVERLAP: i16 = 3;

/// `ThemeTabStyle`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TabState {
    Behind = 0,
    Pressed = 1,
    BehindInactive = 2,
    Front = 3,
    FrontInactive = 4,
}

/// Draws a tab above its pane, without its title (`DrawThemeTab`). The height
/// of `bounds` says whether it is a small or a large one: [`SMALL_TAB`] or
/// [`LARGE_TAB`] and [`TAB_OVERLAP`]. Draw the pane first, and the front tab
/// last.
pub fn draw_tab(_pen: &GraphicsPen, bounds: &Rect, state: TabState) -> bool {
    // SAFETY: a rectangle; kThemeTabNorth; there may be no title's routine.
    Calls::get().is_some_and(|calls| unsafe { (calls.tab)(bounds.as_ptr(), state as u32, 0, core::ptr::null_mut(), 0) } == 0)
}

/// Draws the edge and the inside of what belongs to the tabs
/// (`DrawThemeTabPane`).
pub fn draw_tab_pane(_pen: &GraphicsPen, bounds: &Rect, is_active: bool) -> bool {
    // SAFETY: a rectangle.
    Calls::get().is_some_and(|calls| unsafe { (calls.pane)(bounds.as_ptr(), is_active as u32) } == 0)
}

/// Fills a rectangle like the background of a dialog (`SetThemeBackground`).
pub fn erase_as_dialog(pen: &GraphicsPen, bounds: &Rect, is_active: bool) -> bool {
    // kThemeBrushDialogBackgroundActive, or the inactive one after it.
    let brush = if is_active { 1 } else { 2 };
    // SAFETY: a brush of the system's, for a screen with colors.
    let is_set = Calls::get().is_some_and(|calls| unsafe { (calls.background)(brush, 32, 1) } == 0);
    if is_set {
        pen.erase_rect(bounds);
    }
    is_set
}
