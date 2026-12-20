//! The report of the `early_*` test programs (a module, included with
//! `#[path = "common/early_report.rs"] mod early_report;`): each check is a
//! line "PASS name" or "FAIL name: detail", drawn in a window as it is made
//! and written at the end, with "RESULT passed/checks", to a text file on
//! the default volume (or the test runner's volume `std-test` when there is
//! one), which a test runner reads back from the disk image.
//! No `unsafe`; no allocator; works on the Macintosh 128K.

#![allow(dead_code)]
use core::fmt::Write;
use mac_toolbox_core::files::{self, File};
use mac_toolbox_core::mem;
use mac_toolbox_core::quickdraw::{set_port, Rect};
use mac_toolbox_core::strings::{pstr, Pstr255};
use mac_toolbox_core::windows::{new_color_window, WindowHandle};
use mac_toolbox_core::p;

/// Bytes of report text kept for the file.
const TEXT: usize = 2048;
/// Lines per column, and the columns' left edges.
const ROWS: i16 = 25;
const COLUMNS: [i16; 2] = [4, 256];

pub struct Report {
    window: WindowHandle,
    text: [u8; TEXT],
    len: usize,
    lines: i16,
    pub checks: u16,
    pub passed: u16,
    file: &'static pstr,
    /// Free memory plus the heap's growth room at the start, and the least
    /// seen at a `mark` since.
    start_room: usize,
    least_room: usize,
}

/// Free memory as the program can have it: free blocks plus growth room.
pub fn room() -> usize {
    mem::free_mem() + mem::heap_growth_room()
}

impl Report {
    /// Opens the report's window (Monaco 9) and remembers the result file's
    /// name. Call after `init::init_all()`.
    pub fn new(title: &pstr, file: &'static pstr) -> Report {
        let window = new_color_window(&Rect::new(40, 2, 338, 510), title, false).expect("report window");
        window.show();
        let pen = set_port(&window);
        pen.text_font(4);
        pen.text_size(9);
        let start = room();
        Report {
            window,
            text: [0; TEXT],
            len: 0,
            lines: 0,
            checks: 0,
            passed: 0,
            file,
            start_room: start,
            least_room: start,
        }
    }

    /// The report's window (to draw in, or to put controls in).
    pub fn window(&self) -> &WindowHandle {
        &self.window
    }

    /// The area under the report's lines, for drawing tests: the right
    /// column's bottom part.
    pub fn scratch_area(&self) -> Rect {
        Rect::new(200, 256, 296, 504)
    }

    /// Records the memory in use now for the peak.
    pub fn mark(&mut self) {
        let now = room();
        if now < self.least_room {
            self.least_room = now;
        }
    }

    /// The most memory the program had taken at a `mark` (bytes).
    pub fn peak_use(&self) -> usize {
        self.start_room.saturating_sub(self.least_room)
    }

    /// One line of text, drawn and kept.
    pub fn line(&mut self, args: core::fmt::Arguments<'_>) {
        let mut line = Pstr255::new();
        let _ = line.write_fmt(args);
        let bytes = line.as_bytes();
        let room = TEXT - self.len;
        let n = bytes.len().min(room.saturating_sub(1));
        self.text[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        if self.len < TEXT {
            self.text[self.len] = b'\r';
            self.len += 1;
        }
        let column = (self.lines / ROWS) as usize;
        if column < COLUMNS.len() {
            let pen = set_port(&self.window);
            pen.move_to(COLUMNS[column], 11 + (self.lines % ROWS) * 11);
            let mut shown = Pstr255::new();
            shown.push_bytes(&bytes[..bytes.len().min(41)]);
            pen.draw_string(&shown);
        }
        self.lines += 1;
        self.mark();
    }

    /// A check: "PASS name" or "FAIL name: detail".
    pub fn check(&mut self, ok: bool, name: &str, detail: core::fmt::Arguments<'_>) {
        self.checks += 1;
        if ok {
            self.passed += 1;
            self.line(format_args!("PASS {} {}", name, detail));
        } else {
            self.line(format_args!("FAIL {}: {}", name, detail));
        }
    }

    /// Asks for a click or a key within `seconds` and gives whether one
    /// came (it is taken). Runs with no one at the Mac (an emulator with no
    /// input) skip their interactive checks: see [`Report::skip`].
    pub fn user_present(&mut self, seconds: u32) -> bool {
        use mac_toolbox_core::events::{event_mask, wait_next_event, EventRecord};
        self.line(format_args!("click or press a key within {} s", seconds));
        let start = mac_toolbox_core::os::tick_count();
        let mut event = EventRecord::new();
        while mac_toolbox_core::os::tick_count().wrapping_sub(start) < seconds * 60 {
            if wait_next_event(event_mask::MOUSE_DOWN_MASK | event_mask::KEY_DOWN_MASK, &mut event, 5) {
                self.line(format_args!("someone is there: interactive checks on"));
                return true;
            }
        }
        self.line(format_args!("no one: interactive checks skipped"));
        false
    }

    /// A check that was not made (no one at the Mac): "SKIP name: why".
    /// Not counted in the result.
    pub fn skip(&mut self, name: &str, why: &str) {
        self.line(format_args!("SKIP {}: {}", name, why));
    }

    /// Writes the report file (replacing an older one) and the last line.
    /// Gives the file's error, if any.
    pub fn finish(&mut self) -> Result<(), i16> {
        let peak = self.peak_use();
        let (checks, passed) = (self.checks, self.passed);
        self.line(format_args!("heap peak {} bytes; free now {}", peak, room()));
        self.line(format_args!("RESULT {}/{} {}", passed, checks, if passed == checks { "PASS" } else { "FAIL" }));
        // A test runner's writable volume `std-test` (Mac OS 9 in QEMU, where the
        // program itself runs from a read-only CD) takes the file when it is there.
        let mut on_std_test = Pstr255::new();
        let name: &pstr = if !self.file.as_bytes().contains(&b':')
            && files::file_info(p!("std-test:"), 0).map_or_else(|e| e.code() != -35, |_| true)
        {
            on_std_test.push_bytes(b"std-test:");
            on_std_test.push_bytes(self.file.as_bytes());
            on_std_test.as_pstr()
        } else {
            self.file
        };
        let _ = files::delete(name, 0);
        files::create(name, 0, *b"ttxt", *b"TEXT").map_err(|e| e.code())?;
        let mut file = File::open(name, 0).map_err(|e| e.code())?;
        file.write(&self.text[..self.len]).map_err(|e| e.code())?;
        file.close().map_err(|e| e.code())?;
        files::flush_volume(0).map_err(|e| e.code())?;
        Ok(())
    }

    /// Clears an area of the window (for drawing tests).
    pub fn erase(&self, area: &Rect) {
        let pen = set_port(&self.window);
        pen.erase_rect(area);
    }
}

/// Waits about `ticks` sixtieths of a second, calling `SystemTask`.
pub fn pause(ticks: u32) {
    mac_toolbox_core::os::delay(ticks);
}
