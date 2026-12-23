//! palettes: floating windows above a document, a notification, the user's
//! highlight color, a default button in a window, and a menu whose items
//! change (no std, no `unsafe`).
//!
//! Runs from the Macintosh 128K on; what an old System does not have must
//! say so (floating windows need Mac OS 8.5 and a PowerPC program). The
//! checks go to the window and to the file "Palettes Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::controls::ControlHandle;
use mac_toolbox_core::menus::{Menu, MenuBar};
use mac_toolbox_core::notification::Notification;
use mac_toolbox_core::quickdraw::{get_pixel, highlight_color, highlight_rect, pixel_color, set_port, Rect};
use mac_toolbox_core::windows::floating::{self, Boxes};
use mac_toolbox_core::windows::{close_window, front_window, new_color_window};
use mac_toolbox_core::{init, os, p, processes};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::menu_rsrc;

#[menu_rsrc(id = 129, title = "Window")]
pub enum WindowMenu {
    #[item("Palette")]
    Palette,
}

#[mac_main]
fn main() {
    // This starts QuickDraw, the fonts and the windows.
    floating::init();
    init::init_menus();
    init::te_init();
    init::init_dialogs();
    init::init_cursor();
    let mut report = Report::new(p!("Palettes"), p!("Palettes Result"));
    highlight(&mut report);
    menu(&mut report);
    button(&mut report);
    palettes(&mut report);
    attention(&mut report);
    let _ = report.finish();
    early_report::pause(60);
}

fn highlight(report: &mut Report) {
    let area = report.scratch_area();
    let small = Rect::new(area.top(), area.left(), area.top() + 10, area.left() + 10);
    let (marked, back) = {
        let pen = set_port(report.window());
        pen.erase_rect(&area);
        highlight_rect(&small);
        let marked = pixel_color(small.left() + 5, small.top() + 5);
        highlight_rect(&small);
        (marked, !get_pixel(small.left() + 5, small.top() + 5))
    };
    let color = highlight_color();
    report.check(marked == color && back, "highlight", format_args!("color {:x} {:x} {:x}", color.red(), color.green(), color.blue()));
}

fn menu(report: &mut Report) {
    let bar = MenuBar::new();
    let Some(menu) = bar.append(WINDOW_MENU) else {
        report.check(false, "menu", format_args!("not made"));
        return;
    };
    // Characters that are an item's properties elsewhere are text here.
    let added = menu.append_item(p!("-")) && menu.append_item(p!("One/1;(two")) && menu.append_item(p!("Three"));
    let text = menu.item_text(3);
    report.check(added && menu.item_count() == 4 && text.as_bytes() == b"One/1;(two", "append_item",
        format_args!("{} items, the third \"{}\"", menu.item_count(), &*text));
    menu.set_mark(4, Menu::DIAMOND);
    let marked = menu.is_checked(4);
    menu.set_mark(4, 0);
    report.check(marked && !menu.is_checked(4), "set_mark", format_args!("on and off"));
    let removed = menu.remove_item(3);
    let none = menu.remove_item(9);
    let left = menu.item_text(3);
    report.check(!none && (!removed || left.as_bytes() == b"Three"), "remove_item",
        format_args!("{} items, removed {}", menu.item_count(), removed));
}

fn button(report: &mut Report) {
    let area = report.scratch_area();
    let bounds = Rect::new(area.top() + 30, area.left() + 20, area.top() + 50, area.left() + 90);
    let Some(button) = ControlHandle::create(report.window(), &bounds, p!("OK"), true, 0, 0, 1, 0) else {
        report.check(false, "button", format_args!("not made"));
        return;
    };
    let there = os::gestalt(*b"appr").is_some_and(|attributes| attributes & 1 != 0);
    let set = button.set_default(true);
    report.check(set == there, "set_default", format_args!("Appearance {} outline {}", there, set));
    button.hide();
}

fn palettes(report: &mut Report) {
    let bounds = Rect::new(80, 300, 180, 420);
    let Some(palette) = floating::new_window(&bounds, p!("Tools"), Boxes::ALL) else {
        report.check(!floating::is_available(), "palette", format_args!("not on this Mac"));
        // The rest does for ordinary windows what it says.
        let front = floating::front_document();
        report.check(front == front_window() && front.is_some(), "front_document", format_args!("the front window"));
        return;
    };
    let active = |id| floating::front_document().is_some_and(|front| front == id);
    let document = report.window().id();
    let hidden = front_window().is_some_and(|front| front == document);
    floating::show(palette.id());
    let above = front_window().is_some_and(|front| palette == front);
    report.check(hidden && above && active(document), "palette", format_args!("hidden {} above {} active {}", hidden, above, active(document)));

    // A second document goes in front of the first, and under the palette.
    let Some(second) = new_color_window(&Rect::new(100, 200, 200, 400), p!("Second"), true) else {
        report.check(false, "second document", format_args!("not made"));
        return;
    };
    second.show();
    second.select();
    let second_id = second.id();
    report.check(active(second_id) && front_window().is_some_and(|front| palette == front), "second document",
        format_args!("under the palette"));

    // Hidden, the palette may fall behind; shown, it is above again.
    floating::hide(palette.id());
    second.bring_to_front();
    floating::show(palette.id());
    report.check(front_window().is_some_and(|front| palette == front) && active(second_id), "shown again",
        format_args!("above, and the document is active"));

    close_window(second);
    floating::activate_front_document();
    floating::keep_active(palette.id());
    report.check(active(document), "second closed", format_args!("the first is active"));
    let id = palette.id();
    close_window(palette);
    // A copied id does nothing now.
    floating::show(id);
    floating::keep_active(id);
    report.check(front_window().is_some_and(|front| front == document), "palette closed", format_args!("nothing floats"));
}

fn attention(report: &mut Report) {
    let front = processes::is_in_front();
    let first = Notification::post(128, false);
    let second = Notification::post(-1, false);
    let there = first.is_some();
    let same = second.is_some() == there;
    drop(first);
    drop(second);
    report.check(front && same, "notification", format_args!("in front {} posted {}", front, there));
}
