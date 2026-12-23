//! dialog_items: a dialog with items that the program draws, on the theme's
//! background (no std, no `unsafe`).
//!
//! Runs from the Macintosh 128K on; a Mac with color needs a screen that
//! shows 16 of them. Needs someone at the keyboard: press
//! Return now and then until the dialog goes away; a click on one of the two
//! boxes ends the wait too. The checks go to the window and to the file
//! "Dialog Items Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::dialogs::DialogBox;
use mac_toolbox_core::quickdraw::{self, Point, RGBColor};
use mac_toolbox_core::{compat, os, p};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::{button, dialog, dlog, edit_text, resource, user_item, DialogItemList, DialogResource};

const OK: i16 = 1;
const FIRST: i16 = 2;

#[resource(DLOG, id = 302)]
const BOXES: DialogResource = dlog! {
    bounds: [60, 100, 170, 400],
    title: "",
    proc_id: 1,
    visible: true,
    go_away: false,
    ditl: BOX_ITEMS,
};

#[resource(DITL, id = 302)]
const BOX_ITEMS: DialogItemList = dialog! {
    items: [
        button!(bounds: [76, 210, 96, 286], "OK"),
        user_item!(bounds: [10, 10, 60, 140], enabled: true),
        user_item!(bounds: [10, 150, 60, 290], enabled: true),
        edit_text!(bounds: [78, 14, 94, 190], "a field"),
    ]
};

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Dialog Items"), p!("Dialog Items Result"));
    // The other way first: System 7.5.3 changes the resource in memory then.
    drop(DialogBox::from_resource(BOXES));
    match DialogBox::from_resource_themed(BOXES) {
        Some(dialog) => run(&dialog, &mut report),
        None => report.check(false, "dialog", format_args!("not made")),
    }
    let _ = report.finish();
    early_report::pause(60);
}

fn run(dialog: &DialogBox, report: &mut Report) {
    // gestaltAppearanceExists
    let themed = os::gestalt(*b"appr").is_some_and(|has| has & 1 != 0);
    const FIELD: i16 = 4;
    let before = dialog.item_text(FIELD);
    let set = dialog.set_item_text(FIELD, p!("changed"));
    let after = dialog.item_text(FIELD);
    report.check(
        before.as_bytes() == b"a field" && set && after.as_bytes() == b"changed",
        "a field's text",
        format_args!("{} and {} characters", before.len(), after.len()),
    );
    report.check(dialog.item_control(OK).is_some() && dialog.item_kind(FIELD) & 0x7F == 16, "item_control", format_args!("kind {}", dialog.item_kind(FIELD)));
    dialog.select_item_text(FIELD);
    let color = compat::has_color_quickdraw();
    report.check(dialog.item_count() == 4, "item_count", format_args!("{}", dialog.item_count()));
    let mut drawn = [0u32; 2];
    let mut widths = [0i16; 2];
    let mut seen = [RGBColor::WHITE; 2];
    let mut corner = Point::new(0, 0);
    loop {
        let hit = dialog.wait_and_draw(OK, None, &mut |pen, item, bounds| {
            let at = (item - FIRST) as usize;
            drawn[at] += 1;
            widths[at] = bounds.width();
            corner = Point::new(0, 0).to_global();
            // Beside the box, then inside it.
            seen[0] = quickdraw::pixel_color(bounds.left() - 4, bounds.top());
            pen.rgb_fore_color(&RGBColor::new(0xCCCC, 0xCCCC, 0xFFFF));
            pen.paint_rect(bounds);
            seen[1] = quickdraw::pixel_color(bounds.left() + 4, bounds.top() + 4);
            pen.rgb_fore_color(&RGBColor::BLACK);
            pen.frame_rect(bounds);
            pen.move_to(bounds.left() + 10, bounds.top() + 20);
            pen.draw_string(if at == 0 { p!("One") } else { p!("Two") });
        });
        if hit == OK {
            break;
        }
    }
    report.check(drawn[0] > 0 && drawn[1] > 0, "drawn", format_args!("{} and {} times", drawn[0], drawn[1]));
    let is_gray = seen[0].red() < 0xF000 && seen[0].red() > 0x8000;
    report.check(is_gray == themed, "background", format_args!("{:x}", seen[0].red()));
    let is_blue = seen[1].blue() > seen[1].red();
    report.check(is_blue == color, "color", format_args!("{:x} {:x}", seen[1].red(), seen[1].blue()));
    // Its resource says to center it, as one does that says nothing; the
    // Systems before 7 do not know that.
    let centered = corner.h() > 100 && corner.v() > 60;
    report.check(centered || os::gestalt(*b"sysv").is_none_or(|version| version < 0x700), "centered", format_args!("at {} {}", corner.h(), corner.v()));
    report.check(widths == [130, 140], "their bounds", format_args!("{} and {} wide", widths[0], widths[1]));
}
