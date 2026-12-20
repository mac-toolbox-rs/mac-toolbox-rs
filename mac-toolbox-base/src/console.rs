//! Where `println!` goes in a Toolbox application that uses std (feature `std`).
//!
//! On classic Mac OS, std writes standard output and standard error through the
//! clang-retro Mac SDK's C library, which hands the bytes to
//! `__mac_console_write`. The SDK's own console window (`libmacconsole.a`)
//! starts the Toolbox with QuickDraw globals of its own, draws into whatever
//! port is current and is not redrawn by anyone else's event loop, so in a
//! program that has windows of its own it breaks the program's QuickDraw
//! state (tried: on a Macintosh Plus the text landed on the menu bar, on a
//! Quadra 800 the program ended with a bus error). This module defines the
//! three functions instead (`__mac_console_write`, `__mac_console_read`,
//! `__mac_console_close`); the program's objects come before the C library
//! on the link line, so the SDK's are not linked.
//!
//! The program chooses with [`set_output`], before it prints anything:
//!
//! - [`Output::Window`] (the default): a window of its own, in Monaco 9 at the
//!   bottom of the screen, opened on the first output. It starts the Toolbox
//!   through [`crate::init`] (each manager once, with the program's QuickDraw
//!   globals), saves and restores the current port around each write, and is
//!   redrawn by the framework's event loop ([`update`]). The window is an
//!   ordinary document window (no close box): the program's event loop sees
//!   mouse-downs in it like in its own windows.
//!
//!   **At the end** the window may wait for a key or a click, with
//!   "[Finished: press a key or click]", so that the last lines can be read.
//!   The rule: it waits when text was written to it after the program last
//!   asked for an event, so that the user may not have seen it, and the
//!   program did not end through [`crate::processes::exit_to_shell`]
//!   (`Command::Quit`, `ui.quit()`, the panic alert), which never waits.
//!   "Asked for an event" is any of the framework's event calls
//!   (`events::wait_next_event`, `get_next_event`, `yield_to_threads`, the
//!   app framework's and mac-toolbox-gui's loops, the modal dialog calls),
//!   which call [`mark_seen`]; a program whose own loop calls the Toolbox
//!   directly calls it too. So a program that prints and ends (a "hello",
//!   std's panic message before `abort`, the C library's stack overflow
//!   report) waits, and one with windows of its own that returns from `main`
//!   or calls `std::process::exit` after its event loop does not, unless it
//!   printed after its last event.
//!
//!   The window shows text as MacRoman, the Mac's own: the UTF-8 that std
//!   writes is converted as it is drawn (a character MacRoman lacks shows as
//!   `?`; bytes that are not UTF-8 are drawn as they are), also when one write
//!   ends inside a character. The file below keeps the bytes as written.
//! - [`Output::File`]: a text file named after the program ("Demo Output" for
//!   Demo) in the program's folder, with each "\n" as the Mac's "\r", as the
//!   SDK's console file does.
//! - [`Output::Discard`]: nothing is shown or kept.
//!
//! Standard input is always at its end: a GUI program reads its input from
//! its own windows.

use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};

use crate::sys;

/// Where standard output and standard error go. See the module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    /// A console window beside the program's windows (the default).
    Window,
    /// The text file "<program name> Output" in the program's folder.
    File,
    /// Nowhere.
    Discard,
}

const MAXCOLS: usize = 80;
const MAXROWS: usize = 10;
const MARGIN: i16 = 4;

struct Console {
    output: Output,
    /// 0: not open yet; 1: open; -1: failed or closed.
    state: i8,
    /// Wait for a key at the end when the window is open (false after
    /// `exit_to_shell`).
    wait_at_exit: bool,
    /// Text was written to the window after the program last asked for an
    /// event (see the module: the rule for the wait at the end).
    unseen: bool,
    win: sys::WindowPtr,
    scrolled: sys::RgnHandle,
    cols: i16,
    rows: i16,
    row: i16,
    col: i16,
    height: i16,
    ascent: i16,
    width: i16,
    grid: [[u8; MAXCOLS]; MAXROWS],
    file: i16,
    /// The UTF-8 character that a write to the window left unfinished: its
    /// bytes so far, how many, and how many it has in all (0: none).
    u8: [u8; 4],
    u8have: u8,
    u8need: u8,
}

// One console; the program's threads are cooperative, and none of these
// functions waits for another thread, so they never interleave.
static mut CONSOLE: Console = Console {
    output: Output::Window,
    state: 0,
    wait_at_exit: true,
    unseen: false,
    win: null_mut(),
    scrolled: null_mut(),
    cols: 0,
    rows: 0,
    row: 0,
    col: 0,
    height: 11,
    ascent: 9,
    width: 6,
    grid: [[b' '; MAXCOLS]; MAXROWS],
    file: 0,
    u8: [0; 4],
    u8have: 0,
    u8need: 0,
};

fn console() -> &'static mut Console {
    // Safety: see CONSOLE.
    unsafe { &mut *addr_of_mut!(CONSOLE) }
}

/// Choose where standard output and standard error go. It has effect only
/// before the first output; after that it is ignored and `false` is the
/// answer.
pub fn set_output(output: Output) -> bool {
    crate::main_thread::assert_main("console::set_output");
    let c = console();
    if c.state != 0 {
        return false;
    }
    c.output = output;
    true
}

/// Where standard output and standard error go.
pub fn output() -> Output {
    crate::main_thread::assert_main("console::output");
    console().output
}

/// True when the console window is open.
pub fn window_is_open() -> bool {
    crate::main_thread::assert_main("console::window_is_open");
    let c = console();
    c.output == Output::Window && c.state > 0
}

/// Called by [`crate::processes::exit_to_shell`]: the program ends the way it
/// meant to, so the console window does not wait for a key.
pub(crate) fn ending_cleanly() {
    console().wait_at_exit = false;
}

/// The program asks for an event, so what the console window shows now has
/// been on the screen while the user could act: if nothing is written after
/// this, the window does not wait for a key when the program ends (see the
/// module). The framework's event calls do this; a program whose own event
/// loop calls the Toolbox directly calls it before each `WaitNextEvent`.
#[inline]
pub fn mark_seen() {
    crate::main_thread::assert_main("console::mark_seen");
    console().unseen = false;
    // Every wait of the framework comes through here: the handles that
    // workers gave back (dropped `Pinned` values) are disposed of now.
    crate::handle::reclaim_returned();
}

/// If `window` is the console window, redraw it between `BeginUpdate` and
/// `EndUpdate` (which the caller makes) and give `true`. The framework's
/// event loop calls this for every update event.
pub fn update(window: crate::windows::WindowId) -> bool {
    crate::main_thread::assert_main("console::update");
    let c = console();
    if c.state <= 0 || c.output != Output::Window || window.as_ptr() != c.win {
        return false;
    }
    let win = c.win;
    with_port(win, || draw_all(c));
    true
}

/// True if `window` is the console window.
pub fn is_console_window(window: crate::windows::WindowId) -> bool {
    crate::main_thread::assert_main("console::is_console_window");
    let c = console();
    c.state > 0 && c.output == Output::Window && window.as_ptr() == c.win
}

fn with_port(win: sys::WindowPtr, f: impl FnOnce()) {
    unsafe {
        let mut saved: sys::GrafPtr = null_mut();
        sys::GetPort(&mut saved);
        sys::SetPort(win);
        f();
        sys::SetPort(saved);
    }
}

fn rect(top: i16, left: i16, bottom: i16, right: i16) -> sys::Rect {
    sys::Rect { top, left, bottom, right }
}

fn draw_row(c: &mut Console, r: i16) {
    let bx = rect(MARGIN + r * c.height, 0, MARGIN + (r + 1) * c.height, MARGIN * 2 + c.cols * c.width);
    unsafe {
        sys::EraseRect(&bx);
        sys::MoveTo(MARGIN, MARGIN + r * c.height + c.ascent);
        sys::DrawText(c.grid[r as usize].as_mut_ptr() as sys::Ptr, 0, c.cols);
    }
}

fn draw_all(c: &mut Console) {
    for r in 0..c.rows {
        draw_row(c, r);
    }
}

fn open_window(c: &mut Console) {
    c.state = -1;
    // The Toolbox, each manager once: the program may have started it
    // already, or start it later, through the same functions.
    crate::init::init_graf_any_thread();
    crate::init::init_fonts_any_thread();
    crate::init::init_windows_any_thread();
    unsafe {
        let gray = sys::GetGrayRgn();
        let mut screen = if gray.is_null() { rect(0, 0, 342, 512) } else { (**gray).rgnBBox };
        if screen.right - screen.left < 200 || screen.bottom - screen.top < 150 {
            screen = rect(0, 0, 342, 512); // a Macintosh Plus
        }
        let bounds = rect(0, 0, 10, 10);
        let name = sys::LMGetCurApName();
        c.win = sys::NewWindow(null_mut(), &bounds, name, 0, 4 /* noGrowDocProc */,
                               -1isize as sys::WindowPtr, 0, 0);
        c.scrolled = sys::NewRgn();
        if c.win.is_null() || c.scrolled.is_null() {
            return;
        }
        let mut saved: sys::GrafPtr = null_mut();
        sys::GetPort(&mut saved);
        sys::SetPort(c.win);
        sys::TextFont(4); // Monaco
        sys::TextSize(9);
        let mut fi = sys::FontInfo { ascent: 0, descent: 0, widMax: 0, leading: 0 };
        sys::GetFontInfo(&mut fi);
        c.ascent = fi.ascent;
        c.height = fi.ascent + fi.descent + fi.leading;
        c.width = fi.widMax;
        if c.height <= 0 || c.width <= 0 {
            c.ascent = 9;
            c.height = 11;
            c.width = 6;
        }
        c.cols = ((screen.right - screen.left - 16 - 2 * MARGIN) / c.width).clamp(1, MAXCOLS as i16);
        // A third of the screen at most, so that it does not hide the program.
        c.rows = ((screen.bottom - screen.top) / 3 / c.height).clamp(2, MAXROWS as i16);
        let w = c.cols * c.width + 2 * MARGIN;
        let h = c.rows * c.height + 2 * MARGIN;
        sys::SizeWindow(c.win, w, h, 1);
        sys::MoveWindow(c.win, screen.left + 8, screen.bottom - h - 6, 1);
        sys::ShowWindow(c.win);
        sys::SetPort(saved);
    }
    c.state = 1;
}

fn newline(c: &mut Console) {
    c.col = 0;
    if c.row + 1 < c.rows {
        c.row += 1;
        return;
    }
    // Full: every row up one, on the screen too.
    let rows = c.rows as usize;
    c.grid.copy_within(1..rows, 0);
    c.grid[rows - 1] = [b' '; MAXCOLS];
    let mut bx = rect(MARGIN, 0, MARGIN + c.rows * c.height, MARGIN * 2 + c.cols * c.width);
    unsafe { sys::ScrollRect(&mut bx, 0, -c.height, c.scrolled) };
    draw_row(c, c.rows - 1);
}

/// Put the bytes on the screen; the current port is the console window.
fn put(c: &mut Console, mut bytes: &[u8]) {
    while let Some((&b, rest)) = bytes.split_first() {
        match b {
            b'\n' | b'\r' => newline(c),
            b'\t' => loop {
                c.grid[c.row as usize][c.col as usize] = b' ';
                c.col += 1;
                if c.col % 8 == 0 || c.col >= c.cols {
                    break;
                }
            },
            _ => {
                // A run on one row is drawn at once.
                let start = c.col;
                let mut n = 0;
                while n < bytes.len() && !matches!(bytes[n], b'\n' | b'\r' | b'\t') && c.col < c.cols {
                    c.grid[c.row as usize][c.col as usize] = bytes[n];
                    c.col += 1;
                    n += 1;
                }
                unsafe {
                    sys::MoveTo(MARGIN + start * c.width, MARGIN + c.row * c.height + c.ascent);
                    sys::DrawText(c.grid[c.row as usize].as_mut_ptr() as sys::Ptr, start, c.col - start);
                }
                bytes = &bytes[n..];
                if c.col >= c.cols {
                    newline(c);
                }
                continue;
            }
        }
        if c.col >= c.cols {
            newline(c);
        }
        bytes = rest;
    }
}

/// Put UTF-8 on the screen as MacRoman, the window's text: a character
/// MacRoman lacks is `?`, and bytes that are not UTF-8 are put as they are (so
/// MacRoman text still shows). A character may begin in one write and end in
/// the next. The current port is the console window.
fn put_utf8(c: &mut Console, bytes: &[u8]) {
    let mut out = [0u8; 64];
    let mut k = 0;
    let mut i = 0;
    while i < bytes.len() {
        if k > out.len() - 5 {
            put(c, &out[..k]);
            k = 0;
        }
        let b = bytes[i];
        if c.u8need != 0 {
            if b & 0xC0 == 0x80 {
                c.u8[c.u8have as usize] = b;
                c.u8have += 1;
                i += 1;
                if c.u8have == c.u8need {
                    let seq = &c.u8[..c.u8have as usize];
                    match core::str::from_utf8(seq).ok().and_then(|s| s.chars().next()) {
                        Some(ch) => {
                            out[k] = crate::encoding::char_to_macroman(ch).unwrap_or(b'?');
                            k += 1;
                        }
                        None => {
                            out[k..k + seq.len()].copy_from_slice(seq);
                            k += seq.len();
                        }
                    }
                    c.u8need = 0;
                }
                continue;
            }
            // Cut short: its bytes as they are, then this byte afresh.
            let n = c.u8have as usize;
            out[k..k + n].copy_from_slice(&c.u8[..n]);
            k += n;
            c.u8need = 0;
            continue;
        }
        i += 1;
        if (0xC2..=0xF4).contains(&b) {
            c.u8[0] = b;
            c.u8have = 1;
            c.u8need = if b < 0xE0 { 2 } else if b < 0xF0 { 3 } else { 4 };
        } else {
            out[k] = b; // ASCII, or a byte that cannot begin UTF-8
            k += 1;
        }
    }
    if k > 0 {
        put(c, &out[..k]);
    }
}

fn open_file(c: &mut Console) {
    c.state = -1;
    const SUFFIX: &[u8] = b" Output";
    let mut name = [0u8; 32];
    unsafe {
        let app = sys::LMGetCurApName();
        let n = (*app as usize).min(31 - SUFFIX.len());
        for i in 0..n {
            name[1 + i] = *app.add(1 + i);
        }
        name[1 + n..1 + n + SUFFIX.len()].copy_from_slice(SUFFIX);
        name[0] = (n + SUFFIX.len()) as u8;
        let err = sys::Create(name.as_ptr(), 0, u32::from_be_bytes(*b"ttxt"), u32::from_be_bytes(*b"TEXT"));
        if err != 0 && err != -48 {
            return; // dupFNErr is fine: the file is emptied
        }
        if sys::FSOpen(name.as_ptr(), 0, &mut c.file) != 0 {
            return;
        }
        if sys::SetEOF(c.file, 0) != 0 {
            sys::FSClose(c.file);
            return;
        }
    }
    c.state = 1;
}

fn write_file(c: &mut Console, bytes: &[u8]) {
    for chunk in bytes.chunks(128) {
        let mut buf = [0u8; 128];
        for (d, &s) in buf.iter_mut().zip(chunk) {
            *d = if s == b'\n' { b'\r' } else { s };
        }
        let mut count = chunk.len() as i32;
        if unsafe { sys::FSWrite(c.file, &mut count, buf.as_ptr().cast()) } != 0 {
            c.state = -1;
            return;
        }
    }
}

/// The C library's console output (standard output and standard error).
#[no_mangle]
pub extern "C" fn __mac_console_write(buf: *const c_void, n: usize) {
    if buf.is_null() || n == 0 {
        return;
    }
    // Safety: the C library passes n readable bytes.
    let bytes = unsafe { core::slice::from_raw_parts(buf.cast::<u8>(), n) };
    let c = console();
    match c.output {
        Output::Discard => {}
        Output::File => {
            if c.state == 0 {
                open_file(c);
            }
            if c.state > 0 {
                write_file(c, bytes);
            }
        }
        Output::Window => {
            if c.state == 0 {
                open_window(c);
            }
            if c.state > 0 {
                let win = c.win;
                with_port(win, || put_utf8(c, bytes));
                c.unseen = true;
            }
        }
    }
}

/// The C library's console input: always at its end.
#[no_mangle]
pub extern "C" fn __mac_console_read(_buf: *mut c_void, _n: usize) -> i32 {
    0
}

/// Wait for a key or a click (in any window), redrawing the console window.
fn wait_for_key(c: &mut Console) {
    let mut ev = sys::EventRecord { what: 0, message: 0, when: 0, where_: 0, modifiers: 0 };
    loop {
        unsafe {
            sys::SystemTask();
            if sys::GetNextEvent(-1, &mut ev) == 0 {
                continue;
            }
            match ev.what {
                3 | 1 => return, // keyDown, mouseDown
                6 => {
                    // updateEvt: the console redraws, any other window is
                    // only marked as drawn.
                    let w = ev.message as usize as sys::WindowPtr;
                    sys::BeginUpdate(w);
                    if w == c.win {
                        with_port(w, || draw_all(c));
                    }
                    sys::EndUpdate(w);
                }
                _ => {}
            }
        }
    }
}

/// The C library calls this from `_exit`, the program's last step.
#[no_mangle]
pub extern "C" fn __mac_console_close() {
    // Every std program links this function: it keeps the panic hook's
    // constructor in the program (see `panic_alert`).
    crate::panic_alert::keep_constructor();
    let c = console();
    if c.state > 0 {
        match c.output {
            Output::File => unsafe {
                sys::FSClose(c.file);
                sys::FlushVol(core::ptr::null(), 0);
            },
            Output::Window => {
                if c.u8need != 0 {
                    // An unfinished character: its bytes as they are.
                    let (seq, n) = (c.u8, c.u8have as usize);
                    c.u8need = 0;
                    let win = c.win;
                    with_port(win, || put(c, &seq[..n]));
                }
                if c.wait_at_exit && c.unseen {
                    let win = c.win;
                    with_port(win, || put(c, b"\n[Finished: press a key or click]"));
                    wait_for_key(c);
                }
            }
            Output::Discard => {}
        }
    }
    c.state = -1;
}
