//! html_page: a page of HTML in a window, drawn by Apple's HTML Rendering
//! Library (no std, no `unsafe`).
//!
//! What it draws it reads back pixel by pixel. A Mac without the library
//! (before Mac OS 8.5, and every 68k program) must say so. The checks go to
//! the window and to the file "HTML Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::html::HtmlPage;
use mac_toolbox_core::p;
use mac_toolbox_core::quickdraw::{get_pixel, set_port, with_clip, Rect};
use mac_toolbox_core::windows::{close_window, new_color_window};
use mac_toolbox_macros::mac_main;

const PAGE: &[u8] = b"<html><body bgcolor=white><h1>Heading</h1><p>Some text with <b>bold</b> words.\
    <table border=1><tr><td>One</td><td>Two</td></tr></table><ul><li>A list</li><li>of two</li></ul></body></html>";

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("HTML Page"), p!("HTML Result"));
    clipping(&mut report);
    page(&mut report);
    let _ = report.finish();
    early_report::pause(60);
}

/// The black pixels in `area` of the current port.
fn black(area: &Rect) -> usize {
    (area.top()..area.bottom())
        .flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)))
        .filter(|&(x, y)| get_pixel(x, y))
        .count()
}

fn clipping(report: &mut Report) {
    let area = report.scratch_area();
    let (inside, all, after) = {
        let pen = set_port(report.window());
        pen.erase_rect(&area);
        let small = Rect::new(area.top(), area.left(), area.top() + 10, area.left() + 10);
        let inside = with_clip(&small, || {
            pen.paint_rect(&area);
            black(&small)
        });
        let all = black(&area);
        pen.paint_rect(&area);
        let after = black(&area);
        pen.erase_rect(&area);
        (inside, all, after)
    };
    report.check(inside == 100 && all == 100 && after == area.width() as usize * area.height() as usize, "with_clip",
        format_args!("{} inside, {} in all, then {}", inside, all, after));
}

fn page(report: &mut Report) {
    let bounds = Rect::new(60, 260, 260, 500);
    let window = new_color_window(&bounds, p!("Page"), false).expect("window");
    window.show();
    let local = bounds.to_local();
    let place = local.inset_by(20, 20);
    let page = HtmlPage::new(&window, &place);
    if !HtmlPage::is_available() {
        close_window(window);
        report.check(page.is_none(), "html", format_args!("not on this Mac"));
        return;
    }
    let Some(mut page) = page else {
        close_window(window);
        report.check(false, "html", format_args!("no page"));
        return;
    };

    set_port(&window).erase_rect(&local);
    let shown = page.show(PAGE);
    let early = black(&local);
    report.check(shown && early == 0, "show", format_args!("{} pixels before draw", early));

    page.draw(0);
    set_port(&window);
    let (drawn, everywhere) = (black(&place), black(&local));
    report.check(drawn > 100 && everywhere == drawn, "draw", format_args!("{} pixels, {} outside", drawn, everywhere - drawn));

    let tall = page.height();
    report.check(tall > 100 && tall < 1000, "height", format_args!("{}", tall));
    // The same page in a lower place, so that it can be scrolled: each of its
    // lines of pixels is 30 higher then.
    let low = Rect::new(20, 20, 80, 220);
    page.set_place(&low);
    let row = |y: i16| black(&Rect::new(y, low.left(), y + 1, low.right()));
    let rows = |from: i16| -> [usize; 30] { core::array::from_fn(|n| row(low.top() + from + n as i16)) };
    page.draw(0);
    set_port(&window);
    let before = rows(30);
    page.draw(30);
    set_port(&window);
    let after = rows(0);
    report.check(before == after && before.iter().sum::<usize>() > 0, "scroll", format_args!("{} pixels moved", before.iter().sum::<usize>()));

    page.set_place(&Rect::new(20, 20, 180, 90));
    let narrow = page.height();
    report.check(narrow > tall, "set_place", format_args!("height {} when narrow", narrow));

    let short = page.show(b"<p>Short");
    let height = page.height();
    report.check(short && height < tall, "another page", format_args!("height {}", height));

    // The page outlives its window: nothing is done, and nothing breaks.
    close_window(window);
    page.draw(0);
    page.set_place(&place);
    let nothing = page.height() == 0 && !page.show(PAGE);
    drop(page);
    report.check(nothing, "window closed", format_args!("the page does nothing"));
}
