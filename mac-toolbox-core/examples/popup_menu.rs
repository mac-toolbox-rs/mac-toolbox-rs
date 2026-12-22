//! popup_menu: a menu made without a resource, and shown where the mouse is
//! pressed (no std, no `unsafe`).
//!
//! Runs from the Macintosh 128K on. The checks go to the window and to the
//! file "Popup Result"; a user who holds the mouse button down in the window
//! at the end gets the menu.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::menus::Menu;
use mac_toolbox_core::quickdraw::Point;
use mac_toolbox_core::{events, p};
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Pop-up Menu"), p!("Popup Result"));
    let Some(menu) = Menu::create(200, p!("Speed")) else {
        report.check(false, "a new menu", format_args!("no memory"));
        let _ = report.finish();
        return;
    };
    // The third has characters that `AppendMenu` would take for properties.
    let added = [p!("28.8"), p!("-"), p!("56K; /V.90")].iter().all(|item| menu.append_item(item));
    report.check(added && menu.item_count() == 3, "a new menu", format_args!("{} items", menu.item_count()));
    let text = menu.item_text(3);
    report.check(text.as_bytes() == b"56K; /V.90", "an item's text", format_args!("{} characters", text.len()));
    menu.set_checked(3, true);
    report.check(menu.is_checked(3) && !menu.is_checked(1), "the mark", format_args!("on item 3"));
    let (width, height) = menu.size();
    report.check(width > 40 && height > 30, "its size", format_args!("{} by {}", width, height));
    if !Menu::can_pop_up() {
        report.check(menu.pop_up(Point::new(100, 100), 3).is_none(), "no pop-up menus", format_args!("this System has none"));
    } else if report.user_present(5) {
        while !events::button() {}
        let chosen = menu.pop_up(events::get_mouse().to_global(), 3);
        report.check(true, "chosen", format_args!("{:?}", chosen));
    } else {
        report.skip("showing it", "nobody to press the mouse");
    }
    let _ = report.finish();
    early_report::pause(60);
}
