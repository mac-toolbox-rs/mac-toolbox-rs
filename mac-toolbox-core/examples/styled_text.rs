//! styled_text: text with several styles put in at once and read back, where
//! its lines and characters are, and gaps between the lines that the
//! selection keeps out of (no std, no `unsafe`).
//!
//! Runs from the Macintosh 128K on; before System 4.1 there are no styles,
//! and it must say so. The checks go to the window and to the file "Styled
//! Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::quickdraw::{highlight_color, pixel_color, set_port, RGBColor, Rect};
use mac_toolbox_core::strings::mstr;
use mac_toolbox_core::textedit::{FaceStyle, Fold, Gap, StyleRun, TextEditHandle, TextStyle};
use mac_toolbox_core::{compat, fonts, m, p};
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Styled Text"), p!("Styled Result"));
    let area = report.scratch_area();
    let place = Rect::new(area.top(), area.left(), area.bottom(), area.right());
    plain(&place, &mut report);
    match TextEditHandle::create_styled(report.window(), &place, &place) {
        Some(field) => {
            styles(&field, &mut report);
            lines(&field, &place, &mut report);
            // Dropped with its hooks.
        }
        None => report.check(!compat::has_styled_text(), "create_styled", format_args!("no styles on this Mac")),
    }
    let _ = report.finish();
    early_report::pause(60);
}

/// A field without styles has lines too.
fn plain(place: &Rect, report: &mut Report) {
    let Some(field) = TextEditHandle::create(report.window(), place, place) else {
        report.check(false, "plain", format_args!("not made"));
        return;
    };
    let text = m!("one\rtwo\rthree");
    let put = field.insert(text);
    let refused = !field.insert_styled(text, &[]) && !field.set_gaps(&[], &[]) && field.style_runs().count() == 0;
    let height = field.line_height();
    let second = field.line_box(1).map_or(0, |line| line.top - place.top() as i32);
    report.check(
        put && refused && field.line_of(5) == 1 && second == height as i32 && field.line_box(3).is_none(),
        "plain",
        format_args!("line height {} text height {}", height, field.text_height()),
    );
}

const TEXT: &[u8] = b"Heading\rSome bold words\rThe end";

fn styles(field: &TextEditHandle, report: &mut Report) {
    let geneva = fonts::font_number(p!("Geneva")).unwrap_or(1);
    let run = |start, size, face, color| StyleRun {
        start,
        style: TextStyle::new().with_font(geneva).with_size(size).with_face(face).with_color(color),
        ascent: size,
        height: size + 4,
    };
    let black = RGBColor::new(0, 0, 0);
    let runs = [
        run(0, 14, FaceStyle::BOLD, black),
        run(8, 10, FaceStyle::NORMAL, black),
        run(13, 10, FaceStyle::BOLD | FaceStyle::ITALIC, RGBColor::new(0xDDDD, 0, 0)),
        run(17, 10, FaceStyle::NORMAL, black),
    ];
    let put = field.insert_styled(mstr::from_bytes(TEXT), &runs);
    let same = |(ours, its): (&StyleRun, StyleRun)| {
        ours.start == its.start
            && ours.style.font == its.style.font
            && ours.style.size == its.style.size
            && ours.style.face == its.style.face
            && ours.style.color == its.style.color
    };
    let back = field.style_runs().count() == runs.len() && runs.iter().zip(field.style_runs()).all(same);
    report.check(put && back && field.len() == TEXT.len(), "insert_styled", format_args!("{} runs", field.style_runs().count()));

    // What TextEdit cannot take is refused; without runs it is plain text.
    let mixed = [run(0, 10, FaceStyle::NORMAL, black), run(3, 10, FaceStyle::BOLD, black), run(1, 10, FaceStyle::NORMAL, black)];
    let refused = !field.insert_styled(m!("mixed"), &mixed) && !field.insert_styled(m!("late"), &mixed[1..2]);
    let same = field.len() == TEXT.len();
    let end = TEXT.len() as i32;
    field.set_selection(end, end);
    let plain = field.insert_styled(m!("!"), &[]) && field.len() == TEXT.len() + 1 && field.style_runs().count() == runs.len();
    field.set_selection(end, end + 1);
    field.delete();
    report.check(refused && same && plain && field.len() == TEXT.len(), "runs", format_args!("{} characters", field.len()));

    field.set_selection(2, 5);
    let scrap = field.style_scrap();
    let bytes = scrap.as_ref().map_or(0, |scrap| scrap.size());
    let count = scrap.map_or(0, |scrap| scrap.with_bytes(|bytes| bytes.get(1).copied().unwrap_or(0)));
    report.check(
        count as usize == runs.len() && bytes >= 2 + 20 * runs.len() && field.selection() == (2, 5),
        "style_scrap",
        format_args!("{} styles in {} bytes", count, bytes),
    );
}

fn lines(field: &TextEditHandle, place: &Rect, report: &mut Report) {
    let boxes = [0, 1, 2].map(|line| field.line_box(line).unwrap_or_default());
    let follow = (1..3).all(|line| boxes[line].top == boxes[line - 1].top + boxes[line - 1].height as i32);
    let (first, second) = (field.point_of(8), field.point_of(12));
    let points = matches!((first, second), (Some(a), Some(b))
        if a.h() <= place.left() + 1 && b.h() > a.h() && a.v() == b.v() && b.v() as i32 <= boxes[2].top + 1);
    report.check(
        follow && points && field.line_of(0) == 0 && field.line_of(12) == 1 && field.line_box(9).is_none(),
        "lines",
        format_args!("tops {} {} {}", boxes[0].top, boxes[1].top, boxes[2].top),
    );

    let before = field.text_height();
    let gap = Gap { line: 1, above: 0, below: 30 };
    let set = field.set_gaps(&[], &[gap]);
    let moved = field.line_box(2).unwrap_or_default().top - boxes[2].top;
    report.check(set && field.text_height() == before + 30 && moved == 30, "set_gaps",
        format_args!("height {} then {}", before, field.text_height()));

    field.set_gaps(&[Fold { first: 0, last: 1, height: 50 }], &[]);
    let folded = field.line_box(2).unwrap_or_default().top - boxes[0].top;
    report.check(folded == 50, "fold", format_args!("two lines are {} high", folded));

    // The selection is as high as its line: into the gap, or not.
    field.set_gaps(&[], &[Gap { line: 1, above: 30, below: 0 }]);
    let line = field.line_box(1).unwrap_or_default();
    let (text_row, gap_row) = (line.top as i16 + 31, line.top as i16 + 15);
    field.set_selection(8, 24);
    field.activate();
    let into = shown(field, report, place, text_row, gap_row);
    let kept = field.keep_out(&[Rect::new(gap_row - 15, place.left(), gap_row + 15, place.right())]);
    let out = shown(field, report, place, text_row, gap_row);
    field.deactivate();
    report.check(
        into == (true, true) && out == (true, !kept) && kept == cfg!(target_arch = "powerpc"),
        "keep_out",
        format_args!("kept {}, highlight in the text and the gap {:?} then {:?}", kept, into, out),
    );
    field.keep_out(&[]);
}

/// Whether the selection shows in these two rows.
fn shown(field: &TextEditHandle, report: &Report, place: &Rect, text: i16, gap: i16) -> (bool, bool) {
    let pen = set_port(report.window());
    pen.erase_rect(place);
    field.update(place);
    let color = highlight_color();
    let there = |row| (place.left()..place.left() + 40).any(|h| pixel_color(h, row) == color);
    (there(text), there(gap))
}
