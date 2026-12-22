//! offscreen_text: a picture drawn off the screen and copied to a window,
//! text styles and measures, fonts by name, and a grow box alone (no std,
//! no `unsafe`).
//!
//! What it draws it reads back pixel by pixel (`GetPixel`). A Mac without
//! the off-screen calls (before System 7 and 32-Bit QuickDraw) must say so;
//! the rest runs from the Macintosh 128K on. The checks go to the window
//! and to the file "Offscreen Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::fonts::font_number;
use mac_toolbox_core::p;
use mac_toolbox_core::quickdraw::{get_pixel, set_port, Offscreen, RGBColor, Rect};
use mac_toolbox_core::textedit::FaceStyle;
use mac_toolbox_core::windows::{close_window, new_color_window};
use mac_toolbox_macros::mac_main;

const BLACK: RGBColor = RGBColor::new(0, 0, 0);

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Offscreen Text"), p!("Offscreen Result"));
    fonts(&mut report);
    offscreen(&mut report);
    grow_box(&mut report);
    let _ = report.finish();
    early_report::pause(60);
}

fn fonts(report: &mut Report) {
    let geneva = font_number(p!("Geneva"));
    let lower = font_number(p!("geneva"));
    let none = font_number(p!("No Such Font"));
    report.check(geneva == Some(3) && lower == geneva && none.is_none(), "font_number",
        format_args!("Geneva {} no such font {}", geneva.unwrap_or(-1), none.unwrap_or(-1)));

    let text = b"Measures";
    let (plain, bold, sum, info, bigger) = {
        let pen = set_port(report.window());
        pen.text_font(3);
        pen.text_size(12);
        let plain = pen.text_width(text);
        let widths = pen.char_widths();
        let sum: i16 = text.iter().map(|&c| widths[c as usize] as i16).sum();
        let info = pen.font_info();
        pen.text_face(FaceStyle::BOLD);
        let bold = pen.text_width(text);
        pen.text_face(FaceStyle::NORMAL);
        pen.text_size(24);
        let bigger = pen.font_info();
        pen.text_font(4); // the report's
        pen.text_size(9);
        (plain, bold, sum, info, bigger)
    };
    report.check(plain > 0 && sum == plain && bold > plain, "widths",
        format_args!("text {} characters {} bold {}", plain, sum, bold));
    report.check(info.ascent > 0 && info.widest > 0 && info.line_height() >= 12 && bigger.line_height() > info.line_height(),
        "font_info", format_args!("12 point {} 24 point {}", info.line_height(), bigger.line_height()));
}

fn offscreen(report: &mut Report) {
    let area = report.scratch_area();
    let Some(mut canvas) = Offscreen::new(60, 40) else {
        report.check(!Offscreen::is_available(), "offscreen", format_args!("not on this Mac"));
        return;
    };
    let (left, top) = (area.left() + 10, area.top() + 10);
    let black = |x: i16, y: i16| get_pixel(left + x, top + y);

    let (before, drawn, copied, port_back) = {
        let pen = set_port(report.window());
        pen.erase_rect(&area);
        // The left half black; the window shows nothing of it yet.
        let drawn = canvas.draw(|off| {
            off.paint_rect(&Rect::new(0, 0, 40, 30));
            get_pixel(5, 5) && !get_pixel(50, 5)
        });
        let before = black(5, 5);
        // The pen's color must not tint the picture, and must stay.
        pen.rgb_fore_color(&RGBColor::new(0xFFFF, 0xFFFF, 0xFFFF));
        canvas.copy_to(&pen, left, top);
        let copied = black(5, 5) && black(29, 39) && !black(30, 5) && !black(59, 39) && !black(65, 5);
        // The port is the window's again: its white pen wipes a corner.
        pen.paint_rect(&Rect::new(top, left, top + 10, left + 10));
        let port_back = !black(5, 5) && black(15, 15);
        pen.rgb_fore_color(&BLACK);
        (before, drawn == Some(true), copied, port_back)
    };
    report.check(drawn && !before, "draw", format_args!("in the picture {} on the screen {}", drawn, before));
    report.check(copied, "copy_to", format_args!("black left, white right"));
    report.check(port_back, "port and color", format_args!("as they were"));

    // Its drawing is kept; a second picture can be copied into it.
    let kept = match Offscreen::new(8, 8) {
        Some(mut small) => {
            small.draw(|pen| pen.paint_rect(&small_bounds()));
            canvas.draw(|pen| {
                small.copy_to(pen, 40, 10);
                get_pixel(5, 5) && get_pixel(41, 11) && !get_pixel(50, 11)
            })
        }
        None => None,
    };
    report.check(kept == Some(true), "picture in picture", format_args!("bounds {} by {}",
        canvas.bounds().width(), canvas.bounds().height()));

    // The window that was current is closed inside `draw`: its port must not
    // become current again.
    let closed = new_color_window(&Rect::new(60, 300, 120, 400), p!("Closed"), false).and_then(|window| {
        window.show();
        set_port(&window);
        canvas.draw(|_| close_window(window))
    });
    let redrawn = {
        let pen = set_port(report.window());
        canvas.copy_to(&pen, left, top);
        black(5, 5) && !black(35, 5)
    };
    report.check(closed.is_some() && redrawn, "window closed in draw", format_args!("drawing goes on"));

    let too_big = Offscreen::new(i16::MAX, i16::MAX).is_none();
    report.check(too_big, "too big", format_args!("refused"));
    drop(canvas);
}

fn small_bounds() -> Rect {
    Rect::from_size(8, 8)
}

fn grow_box(report: &mut Report) {
    let content = report.window().port_rect();
    let (right, bottom) = (content.right(), content.bottom());
    let count = |left: i16, top: i16, width: i16, height: i16| {
        (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).filter(|&(x, y)| get_pixel(left + x, top + y)).count()
    };
    let (in_box, line) = {
        let pen = set_port(report.window());
        pen.erase_rect(&Rect::new(bottom - 60, right - 60, bottom, right));
        report.window().draw_grow_box();
        // The box, and where the scroll bars' lines would be.
        let seen = (count(right - 15, bottom - 15, 15, 15), count(right - 16, bottom - 60, 1, 44) + count(right - 60, bottom - 16, 44, 1));
        // The clipping is as it was: this draws outside the box.
        pen.paint_rect(&Rect::new(bottom - 60, right - 60, bottom - 50, right - 50));
        seen
    };
    let clip_back = get_pixel(right - 55, bottom - 55);
    report.check(in_box > 0 && line == 0 && clip_back, "grow box",
        format_args!("pixels in it {} in the lines' place {}", in_box, line));
}
