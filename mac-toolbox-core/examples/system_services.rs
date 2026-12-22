//! system_services: check marks in a menu, text on the clipboard, what the
//! system answers through Gestalt, the Appearance Manager, and how
//! fragmented the heap is (no std, no `unsafe`).
//!
//! Runs from the Macintosh 128K on; what an old System does not have must
//! say so. The checks go to the window and to the file "Services Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::handle::RawHandle;
use mac_toolbox_core::menus::{open_desk_accessory, MenuBar};
use mac_toolbox_core::quickdraw::{get_pixel, set_port, Rect};
use mac_toolbox_core::textedit::TextEditHandle;
use mac_toolbox_core::{mem, os, p, scrap};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::menu_rsrc;

#[menu_rsrc(id = 129, title = "View")]
pub enum ViewMenu {
    #[item("Toolbar")]
    Toolbar,
    #[item("Status Line")]
    StatusLine,
}

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    // Before the first window, as the Appearance Manager asks.
    let registered = os::register_appearance();
    let mut report = Report::new(p!("System Services"), p!("Services Result"));
    system(&mut report, registered);
    menu(&mut report);
    clipboard(&mut report);
    heap(&mut report);
    let _ = report.finish();
    early_report::pause(60);
}

fn system(report: &mut Report, registered: bool) {
    let version = os::gestalt(*b"sysv");
    let same = match version {
        Some(version) => version as u16 == os::sys_environs().map_or(0, |env| env.system_version()),
        None => true, // before System 6.0.4
    };
    let unknown = os::gestalt(*b"zzz?").is_none();
    report.check(same && unknown, "gestalt", format_args!("system {:x}", version.unwrap_or(0)));

    let there = os::gestalt(*b"appr").is_some_and(|attributes| attributes & 1 != 0);
    report.check(registered == there, "appearance", format_args!("there {} registered {}", there, registered));
}

fn menu(report: &mut Report) {
    let bar = MenuBar::new();
    let Some(view) = bar.append(VIEW_MENU) else {
        report.check(false, "menu", format_args!("not loaded"));
        return;
    };
    bar.draw();
    let before = view.is_checked(1) || view.is_checked(2);
    view.set_checked(2, true);
    let on = !view.is_checked(1) && view.is_checked(2);
    view.set_checked(2, false);
    let off = !view.is_checked(2);
    view.set_checked(1, true);
    report.check(!before && on && off && view.is_checked(1), "set_checked", format_args!("on {} off {}", on, off));

    // A name that nothing has: no harm, and the port stays the window's.
    let area = report.scratch_area();
    let drawn = {
        let pen = set_port(report.window());
        open_desk_accessory(p!("No Such Accessory"));
        pen.paint_rect(&Rect::new(area.top(), area.left(), area.top() + 8, area.left() + 8));
        get_pixel(area.left() + 3, area.top() + 3)
    };
    report.check(drawn, "open_desk_accessory", format_args!("the port was kept"));
}

fn clipboard(report: &mut Report) {
    let text = b"From the \x8Etoolbox\r";
    let put = scrap::put_text(b"Something before").is_ok() && scrap::put_text(text).is_ok();
    let area = report.scratch_area();
    let field = Rect::new(area.top() + 10, area.left(), area.bottom(), area.right());
    let mut read = [0u8; 40];
    let pasted = match TextEditHandle::create(report.window(), &field, &field) {
        Some(edit) => {
            edit.paste();
            edit.copy_text(&mut read)
        }
        None => 0,
    };
    report.check(put && &read[..pasted] == text, "put_text", format_args!("{} bytes pasted", pasted));
}

fn heap(report: &mut Report) {
    // Makes the heap grow, so that it does not while this measures.
    drop(RawHandle::new(8000));
    let Some(before) = mem::max_block() else {
        report.check(mac_toolbox_core::compat::is_64k_rom(), "max_block", format_args!("not on this Mac"));
        return;
    };
    let taken = before / 2;
    let block = RawHandle::new(taken);
    let during = mem::max_block().unwrap_or(0);
    drop(block);
    let after = mem::max_block().unwrap_or(0);
    let free = mem::free_mem();
    report.check(during + taken <= before && after == before && after <= free, "max_block",
        format_args!("{} with {} taken {} free {}", before, taken, during, free));
}
