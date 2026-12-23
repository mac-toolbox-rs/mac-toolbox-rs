//! Pages of HTML in a window, drawn by Apple's HTML Rendering Library: the
//! one Help Viewer uses. It has come with the system since Mac OS 8.5
//! (PowerPC) and knows HTML 3.2: no style sheets and no scripts.

use crate::handle::RawHandle;
use crate::quickdraw::{set_port, with_clip, Rect};
use crate::sys;
use crate::windows::{Window, WindowId};
use core::ffi::c_char;
use core::ptr;

crate::__shared_calls! {
    Calls from b"\x10HTMLRenderingLib" {
        new = b"\x0EHRNewReference": fn(*mut sys::HRReference, u32, sys::GrafPtr) -> i32;
        dispose = b"\x12HRDisposeReference": fn(sys::HRReference) -> i32;
        set_port = b"\x0CHRSetGrafPtr": fn(sys::HRReference, sys::GrafPtr) -> i32;
        set_rect = b"\x12HRSetRenderingRect": fn(sys::HRReference, *const sys::Rect) -> i32;
        set_bars = b"\x13HRSetScrollbarState": fn(sys::HRReference, i16, i16) -> i32;
        set_border = b"\x0FHRSetDrawBorder": fn(sys::HRReference, u8) -> i32;
        go = b"\x09HRGoToPtr": fn(sys::HRReference, *mut c_char, u32, u8, u8) -> i32;
        size = b"\x16HRGetRenderedImageSize": fn(sys::HRReference, *mut sys::Point) -> i32;
        scroll = b"\x12HRScrollToLocation": fn(sys::HRReference, *mut sys::Point) -> i32;
        draw = b"\x06HRDraw": fn(sys::HRReference, sys::RgnHandle) -> i32;
    }
}

/// A page of HTML in a part of a window.
///
/// ```rust,ignore
/// let Some(mut page) = HtmlPage::new(&window, &place) else { /* show the text */ };
/// page.show(b"<h1>Hello</h1><p>A page.");
/// // On an update event, and when the window is scrolled to `top`:
/// page.draw(top);
/// // For the window's scroll bar:
/// let most = page.height() - place.height() as i32;
/// ```
///
/// The page gets no events: its links lead nowhere, and scrolling is the
/// window's business. The text is MacRoman unless it says otherwise. When the
/// window has been closed, the methods do nothing.
pub struct HtmlPage {
    calls: Calls,
    page: sys::HRReference,
    window: WindowId,
    place: Rect,
    /// What is shown: the library goes on reading it, so it is locked.
    text: Option<RawHandle>,
}

impl HtmlPage {
    /// Whether this Mac can show pages of HTML.
    pub fn is_available() -> bool {
        crate::main_thread::assert_main("html::HtmlPage::is_available");
        Calls::get().is_some()
    }

    /// An empty page in `place` of a color window. `None` where it is not
    /// [available](Self::is_available), and when there is too little memory.
    pub fn new(window: &impl Window, place: &Rect) -> Option<Self> {
        crate::main_thread::assert_main("html::HtmlPage::new");
        // SAFETY: only used while `is_open` says that it is a window.
        let window = unsafe { WindowId::from_ptr(window.as_ptr()) };
        if !window.is_open() {
            return None;
        }
        let calls = Calls::get()?;
        let mut page: sys::HRReference = ptr::null_mut();
        // kHRRendererHTML32Type
        // SAFETY: the window is open.
        let error = unsafe { (calls.new)(&mut page, u32::from_be_bytes(*b"ht32"), window.as_ptr() as sys::GrafPtr) };
        if error != 0 || page.is_null() {
            return None;
        }
        let mut this = Self { calls, page, window, place: *place, text: None };
        const OFF: i16 = 1; // eHRScrollbarOff
        // SAFETY: the page was just made.
        unsafe {
            (calls.set_bars)(page, OFF, OFF);
            (calls.set_border)(page, 0);
        }
        this.set_place(place);
        Some(this)
    }

    /// Runs `f`, which may draw, where nothing of it shows.
    fn unseen<R>(&self, f: impl FnOnce() -> R) -> R {
        set_port(&self.window);
        with_clip(&Rect::new(0, 0, 0, 0), f)
    }

    /// Lays out `html`, from its top; [`draw`](Self::draw) it after that.
    /// `false` when there is no memory for the text (the page is then as it
    /// was), and when the library cannot show it (the page is then empty).
    pub fn show(&mut self, html: &[u8]) -> bool {
        crate::main_thread::assert_main("html::HtmlPage::show");
        if !self.window.is_open() {
            return false;
        }
        let Ok(text) = RawHandle::try_from_bytes(html) else { return false };
        let go = |bytes: *const u8, len: usize| {
            // SAFETY: the page is live and its window open. The library only
            // reads the bytes, which stay where they are for as long as it
            // has them (below).
            self.unseen(|| unsafe { (self.calls.go)(self.page, bytes as *mut c_char, len as u32, 0, 1) }) == 0
        };
        // SAFETY: nothing unlocks the block before it is disposed of.
        let shown = go(unsafe { text.lock_high_raw() }, html.len());
        // The page before this one is let go of only when the library has
        // another for certain.
        let let_go = shown || {
            static EMPTY: [u8; 1] = *b" ";
            go(EMPTY.as_ptr(), EMPTY.len())
        };
        let before = core::mem::replace(&mut self.text, Some(text));
        if !let_go {
            core::mem::forget(before);
        }
        shown
    }

    /// Gives the page another place in the window. It is laid out again.
    pub fn set_place(&mut self, place: &Rect) {
        crate::main_thread::assert_main("html::HtmlPage::set_place");
        self.place = *place;
        if self.window.is_open() {
            // SAFETY: the page is live and its window open.
            self.unseen(|| unsafe { (self.calls.set_rect)(self.page, place.as_ptr()) });
        }
    }

    /// The page's place in the window.
    pub fn place(&self) -> Rect {
        self.place
    }

    /// The height of the whole page, in pixels.
    pub fn height(&self) -> i32 {
        crate::main_thread::assert_main("html::HtmlPage::height");
        let mut size: sys::Point = 0;
        // SAFETY: the page is live and its window open.
        if self.window.is_open() && unsafe { (self.calls.size)(self.page, &mut size) } == 0 {
            crate::quickdraw::Point::from_sys(size).v().max(0) as i32
        } else {
            0
        }
    }

    /// Draws the page in its place, with its line of pixels `top` uppermost.
    pub fn draw(&self, top: i16) {
        crate::main_thread::assert_main("html::HtmlPage::draw");
        if !self.window.is_open() {
            return;
        }
        // SAFETY: the page is live and its window open; the region is ours.
        unsafe {
            let mut at = crate::quickdraw::Point::new(0, top).to_sys();
            self.unseen(|| (self.calls.scroll)(self.page, &mut at));
            let area = crate::mem::guarded(|| sys::NewRgn());
            if !area.is_null() {
                sys::RectRgn(area, self.place.as_ptr());
                with_clip(&self.place, || (self.calls.draw)(self.page, area));
                sys::DisposeRgn(area);
            }
        }
    }
}

impl Drop for HtmlPage {
    fn drop(&mut self) {
        // SAFETY: the page is live. If its window is gone, the page is given
        // the desktop's port, which is always there.
        unsafe {
            if self.window.is_open() {
                set_port(&self.window);
            } else {
                let mut desktop: sys::GrafPtr = ptr::null_mut();
                sys::GetWMgrPort(&mut desktop);
                (self.calls.set_port)(self.page, desktop);
            }
            (self.calls.dispose)(self.page);
        }
    }
}
