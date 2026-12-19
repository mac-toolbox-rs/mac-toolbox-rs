//! What the test programs share: a report (lines in a window and in the
//! result file) and the place to write files (the volume `std-test` under
//! Mac OS 9 in the runner, else the default volume).

#![allow(dead_code)]

use core::fmt::Write;

use mac_toolbox_core::files::{self, File};
use mac_toolbox_core::quickdraw::{set_port, Rect};
use mac_toolbox_core::strings::{pstr, Pstr255};
use mac_toolbox_core::windows::{new_color_window, WindowHandle};
use mac_toolbox_core::{mem, os, p};

const TEXT: usize = 5000;

/// Lines of `PASS name detail` / `FAIL name detail`.
pub struct Report {
    window: Option<WindowHandle>,
    text: [u8; TEXT],
    len: usize,
    lines: i16,
    pub checks: u16,
    pub passed: u16,
    /// Files go to `std-test:` (Mac OS 9 in the runner).
    pub std_test: bool,
}

impl Report {
    pub fn new(title: &pstr) -> Report {
        let window = new_color_window(&Rect::new(40, 2, 338, 510), title, false);
        if let Some(w) = &window {
            w.show();
            let pen = set_port(w);
            pen.text_font(4);
            pen.text_size(9);
        }
        let std_test = files::file_info(p!("std-test:"), 0).map_or_else(|e| e.code() != -35, |_| true);
        let mut r = Report { window, text: [0; TEXT], len: 0, lines: 0, checks: 0, passed: 0, std_test };
        r.line(format_args!(
            "free {} rom64 {} vol {}",
            mem::free_mem(),
            mac_toolbox_core::compat::is_64k_rom() as u8,
            if std_test { "std-test" } else { "default" }
        ));
        r
    }

    /// A file name in the test's folder: `std-test:NAME` or `NAME`.
    pub fn path<'a>(&self, name: &'a str, buf: &'a mut [u8; 64]) -> &'a str {
        if !self.std_test {
            return name;
        }
        let pre = b"std-test:";
        buf[..pre.len()].copy_from_slice(pre);
        let n = name.len().min(64 - pre.len());
        buf[pre.len()..pre.len() + n].copy_from_slice(&name.as_bytes()[..n]);
        core::str::from_utf8(&buf[..pre.len() + n]).unwrap_or(name)
    }

    pub fn line(&mut self, args: core::fmt::Arguments<'_>) {
        let mut line = Pstr255::new();
        let _ = line.write_fmt(args);
        let bytes = line.as_bytes();
        let n = bytes.len().min((TEXT - self.len).saturating_sub(1));
        self.text[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        if self.len < TEXT {
            self.text[self.len] = b'\r';
            self.len += 1;
        }
        if let Some(w) = &self.window {
            let pen = set_port(w);
            let y = 11 + (self.lines % 26) * 11;
            pen.erase_rect(&Rect::new(y - 9, 4, y + 2, 506));
            pen.move_to(4, y);
            let mut shown = Pstr255::new();
            shown.push_bytes(&bytes[..bytes.len().min(84)]);
            pen.draw_string(&shown);
        }
        self.lines += 1;
    }

    pub fn check(&mut self, ok: bool, name: &str, detail: core::fmt::Arguments<'_>) {
        self.checks += 1;
        if ok {
            self.passed += 1;
        }
        self.line(format_args!("{} {} {}", if ok { "PASS" } else { "FAIL" }, name, detail));
    }

    /// Writes the result file (`std-result.txt`), then the marker line
    /// `TAG passed/checks PASS` (built here, at run time), then waits two
    /// seconds so a screenshot shows the window.
    pub fn finish(&mut self, tag: &str) {
        let (p, c) = (self.passed, self.checks);
        let verdict = if p == c && c > 0 { "PASS" } else { "FAIL" };
        let name: &pstr = if self.std_test { p!("std-test:std-result.txt") } else { p!("std-result.txt") };
        let mut tail = Pstr255::new();
        let _ = write!(tail, "{} {}/{} {}\r", tag, p, c, verdict);
        let _ = files::delete(name, 0);
        let mut ok = files::create(name, 0, *b"ttxt", *b"TEXT").is_ok();
        match File::open(name, 0) {
            Ok(mut f) => {
                ok &= f.write(&self.text[..self.len]).is_ok();
                ok &= f.write(tail.as_bytes()).is_ok();
                ok &= f.close().is_ok();
            }
            Err(_) => ok = false,
        }
        ok &= files::flush_volume(0).is_ok();
        if !ok {
            self.line(format_args!("result file NOT written"));
        }
        // The marker: in the text buffer (RAM) and on the screen.
        self.line(format_args!("{} {}/{} {}", tag, p, c, verdict));
        os::delay(120);
    }
}

/// `Ticks`.
pub fn ticks() -> u32 {
    os::tick_count()
}
