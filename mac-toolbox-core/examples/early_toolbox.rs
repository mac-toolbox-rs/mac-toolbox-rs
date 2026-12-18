//! early_toolbox: QuickDraw, TextEdit, a dialog, an alert, controls and the
//! beep on every Mac from the Macintosh 128K on (no std, no allocator, no
//! `unsafe`).
//!
//! What it draws it reads back pixel by pixel (`GetPixel`); TextEdit's text
//! is read back after typing into it; a dialog's edit-text item is set and
//! read; a control's value, part code and drawing are checked; the note
//! alert waits for the test runner's Return. Calls the oldest Macs lack
//! (RGB colors, `Draw1Control`, `TEAutoView`, styled TextEdit) are made
//! anyway: the framework falls back. The checks go to the window and to the
//! file "Toolbox Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::controls::{proc_id, ControlHandle};
use mac_toolbox_core::dialogs::{note_alert_typed, DialogBox};
use mac_toolbox_core::quickdraw::{self, get_pixel, invert_rect, set_port, Pattern, RGBColor, Rect};
use mac_toolbox_core::sound::sys_beep;
use mac_toolbox_core::textedit::{StyleMode, TextEditHandle, TextStyle};
use mac_toolbox_core::{compat, m, p};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::{alert_rsrc, modal_dialog_rsrc, ResourceId};

#[alert_rsrc(
    id = 300,
    bounds = [100, 120, 190, 400],
    style = Note,
    items = [static_text(bounds = [10, 60, 50, 270], "Early Toolbox: press Return.")]
)]
enum ReturnAlert {
    #[button(bounds = [58, 200, 78, 260], text = "OK")]
    Ok,
}

#[modal_dialog_rsrc(
    id = 301,
    bounds = [60, 300, 160, 500],
    title = "",
    items = [
        static_text(bounds = [10, 10, 26, 190], "Name:"),
        edit_text(bounds = [32, 12, 48, 188], "initial"),
    ]
)]
enum NameDialog {
    #[button(bounds = [66, 120, 86, 186], text = "OK")]
    Ok,
}

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Early Toolbox"), p!("Toolbox Result"));
    report.line(format_args!("64K ROM {} color QD {} styled TE {}", compat::is_64k_rom() as u8,
        compat::has_color_quickdraw() as u8, compat::has_styled_text() as u8));
    let area = report.scratch_area();

    // --- QuickDraw, read back with GetPixel ---
    let (qd_ok, red_drawn, white_ok, qd_text) = {
        let pen = set_port(report.window());
        pen.erase_rect(&area);
        let block = Rect::new(area.top() + 4, area.left() + 4, area.top() + 24, area.left() + 44);
        pen.paint_rect(&block);
        let inside = get_pixel(area.left() + 10, area.top() + 10);
        let outside = get_pixel(area.left() + 60, area.top() + 10);
        invert_rect(&block);
        let inverted = !get_pixel(area.left() + 10, area.top() + 10);
        pen.frame_oval(&Rect::new(area.top() + 4, area.left() + 60, area.top() + 44, area.left() + 120));
        let oval_edge = get_pixel(area.left() + 90, area.top() + 4);
        let oval_middle = get_pixel(area.left() + 90, area.top() + 24);
        pen.move_to(area.left() + 130, area.top() + 4);
        pen.line_to(area.left() + 170, area.top() + 44);
        let on_line = get_pixel(area.left() + 150, area.top() + 24);
        let gray = Rect::new(area.top() + 50, area.left() + 4, area.top() + 70, area.left() + 44);
        quickdraw::fill_round_rect(&gray, 0, 0, &Pattern::GRAY);
        let (a, b) = (get_pixel(area.left() + 10, area.top() + 60), get_pixel(area.left() + 11, area.top() + 60));
        let width = pen.string_width(p!("Width"));
        let qd_ok = inside && !outside && inverted && oval_edge && !oval_middle && on_line && a != b && width > 0;
        let bits = [inside, outside, inverted, oval_edge, oval_middle, on_line, a, b].map(|x| b'0' + x as u8);

        // RGB colors: Color QuickDraw, or the nearest of the eight old ones.
        let red = RGBColor::new(0xFFFF, 0, 0);
        pen.rgb_fore_color(&red);
        let dot = Rect::new(area.top() + 50, area.left() + 60, area.top() + 60, area.left() + 70);
        pen.paint_rect(&dot);
        let red_drawn = get_pixel(area.left() + 64, area.top() + 54);
        pen.rgb_fore_color(&RGBColor::new(0, 0, 0));
        let inverted_white = RGBColor::new(0, 0, 0).inverted();
        (qd_ok, red_drawn, inverted_white == RGBColor::new(0xFFFF, 0xFFFF, 0xFFFF), (bits, width))
    };
    report.check(qd_ok, "QuickDraw", format_args!("pixels {} text {}px",
        core::str::from_utf8(&qd_text.0).unwrap_or("?"), qd_text.1));
    report.check(red_drawn && white_ok, "RGB color",
        format_args!("red painted {} (black on a 1-bit screen), black inverted is white {}", red_drawn as u8, white_ok));

    // --- TextEdit ---
    let te_rect = Rect::new(area.top() + 74, area.left() + 4, area.top() + 90, area.left() + 160);
    match TextEditHandle::create(report.window(), &te_rect, &te_rect) {
        Some(te) => {
            te.set_text(m!("Hello"));
            te.set_selection(5, 5);
            te.key(b',');
            te.key(b' ');
            te.key(b'M');
            te.key(b'a');
            te.key(b'c');
            te.set_auto_view(true);
            te.scroll(0, 0);
            te.set_style(StyleMode::FACE, &TextStyle::new(), false);
            te.update(&te_rect);
            let mut buf = [0u8; 32];
            let n = te.copy_text(&mut buf);
            report.check(&buf[..n] == b"Hello, Mac", "TextEdit", format_args!("{:?} ({} chars)",
                core::str::from_utf8(&buf[..n]).unwrap_or("?"), te.len()));
            te.dispose();
        }
        None => report.check(false, "TextEdit", format_args!("TENew gave nothing")),
    }

    // --- Controls ---
    let button_rect = Rect::new(area.top() + 4, area.left() + 180, area.top() + 24, area.left() + 240);
    let check_rect = Rect::new(area.top() + 30, area.left() + 180, area.top() + 46, area.left() + 246);
    let button = ControlHandle::create(report.window(), &button_rect, p!("OK"), true, 0, 0, 1, proc_id::PUSH_BUTTON);
    let check = ControlHandle::create(report.window(), &check_rect, p!("Box"), true, 0, 0, 1, proc_id::CHECK_BOX);
    match (button, check) {
        (Some(button), Some(check)) => {
            check.set_value(1);
            check.draw();
            let checked = check.value() == 1;
            let part = button.test(mac_toolbox_core::quickdraw::Point::new(area.left() + 200, area.top() + 14));
            button.hilite(0);
            button.draw();
            let frame = get_pixel(area.left() + 210, area.top() + 4);
            report.check(checked && part == 10 && frame, "controls",
                format_args!("check box value {}, button part {}, drawn {}", check.value(), part, frame as u8));
        }
        _ => report.check(false, "controls", format_args!("NewControl gave nothing")),
    }

    // --- A dialog's items ---
    match DialogBox::from_resource(ResourceId::new(301)) {
        Some(dialog) => {
            let first = dialog.item_text(3);
            dialog.set_item_text(3, p!("Macintosh"));
            dialog.draw();
            let second = dialog.item_text(3);
            report.check(first.as_bytes() == b"initial" && second.as_bytes() == b"Macintosh" && dialog.item_kind(3) & 0x7F == 16,
                "dialog", format_args!("edit text {:?} -> {:?}", core::str::from_utf8(first.as_bytes()).unwrap_or("?"),
                    core::str::from_utf8(second.as_bytes()).unwrap_or("?")));
            let _ = NameDialog::Ok;
        }
        None => report.check(false, "dialog", format_args!("GetNewDialog gave nothing")),
    }

    // --- An alert (the runner presses Return) and the beep ---
    sys_beep(2);
    report.line(format_args!("SysBeep called"));
    let answer = note_alert_typed::<ReturnAlert>();
    report.check(answer == Some(ReturnAlert::Ok), "alert", format_args!("note alert answered OK {}", answer.is_some()));

    let _ = report.finish();
    early_report::pause(60);
}
