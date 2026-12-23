//! Palettes: small windows with a slim frame that float above a program's
//! documents, as tools and lists do. The document in front stays the active
//! window under them. For Mac OS 8.5 and later, in PowerPC programs.
//!
//! ```rust,ignore
//! // First of all, before the managers are started:
//! floating::init();
//! // ...
//! let palette = floating::new_window(&bounds, p!("Tools"), Boxes { close: true, ..Boxes::NONE });
//! floating::show(palette.id());
//! // The Window Manager's front window is the palette now. The document is:
//! if let Some(document) = floating::front_document() { /* ... */ }
//! // After closing a document:
//! floating::activate_front_document();
//! ```
//!
//! Without floating windows on this Mac, or without [`init`], `new_window`
//! gives `None` (a program can use an ordinary window then), and the other
//! functions do for ordinary windows what they say.

use super::{is_open, WindowHandle, WindowId};
use crate::quickdraw::Rect;
use crate::strings::pstr;
use crate::sys;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// kFloatingWindowClass
const FLOATING: u32 = 5;

crate::__shared_calls! {
    Calls from b"\x0AWindowsLib" {
        init = b"\x13InitFloatingWindows": fn() -> i32;
        create = b"\x0FCreateNewWindow": fn(u32, u32, *const sys::Rect, *mut sys::WindowRef) -> i32;
        class = b"\x0EGetWindowClass": fn(sys::WindowRef, *mut u32) -> i32;
        front_document = b"\x16FrontNonFloatingWindow": fn() -> sys::WindowRef;
    }
}

/// What a palette's frame has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Boxes {
    /// A close box.
    pub close: bool,
    /// A box that rolls the window up into its title bar.
    pub collapse: bool,
    /// A grow box: the program draws it (`draw_grow_box`).
    pub grow: bool,
}

impl Boxes {
    /// A title bar only.
    pub const NONE: Self = Self { close: false, collapse: false, grow: false };
    /// All three.
    pub const ALL: Self = Self { close: true, collapse: true, grow: true };
}

/// `InitFloatingWindows` was called, and not `InitWindows`: only then does the
/// Window Manager keep some windows above the others.
static STARTED: AtomicBool = AtomicBool::new(false);

/// Starts QuickDraw, the Font Manager and the Window Manager, the last with
/// floating windows if this Mac has them: that has to be chosen before the
/// Window Manager runs. `true` when it has floating windows.
///
/// With std, call this first in `main`, before `init_all` or the
/// `AppBuilder`, which then start the rest, and before anything is printed:
/// the console's window starts the Window Manager too, and this is too late
/// then (`false`). Without std, it stands for `init_graf`, `init_fonts` and
/// `init_windows`; call the others one by one after it.
pub fn init() -> bool {
    crate::main_thread::assert_main("windows::floating::init");
    crate::init::init_graf();
    crate::init::init_fonts();
    let start = Calls::get().map(|calls| calls.init);
    let started = crate::init::init_windows_with(|| match start {
        // SAFETY: in the place of `InitWindows`.
        Some(start) => unsafe { start() == 0 },
        None => {
            // SAFETY: QuickDraw and the Font Manager have been started.
            unsafe { sys::InitWindows() };
            false
        }
    });
    if started {
        STARTED.store(true, Relaxed);
    }
    is_available()
}

/// Whether there are floating windows: on this Mac, and after [`init`].
pub fn is_available() -> bool {
    STARTED.load(Relaxed)
}

/// The calls, while the Window Manager keeps floating windows above others.
fn calls() -> Option<Calls> {
    if is_available() { Calls::get() } else { None }
}

/// A new palette, hidden: [`show`] it. `bounds` is the place of its content
/// on the screen. `None` when there is no memory, or where floating windows
/// are not [available](is_available).
pub fn new_window(bounds: &Rect, title: &pstr, boxes: Boxes) -> Option<WindowHandle> {
    crate::main_thread::assert_main("windows::floating::new_window");
    let calls = calls()?;
    if !crate::mem::has_room_for_window(0, title.len()) {
        return None;
    }
    let attributes = boxes.close as u32 | (boxes.collapse as u32) << 3 | (boxes.grow as u32) << 4;
    let mut window: sys::WindowRef = core::ptr::null_mut();
    // SAFETY: the window is new; the handle owns it.
    unsafe {
        if (calls.create)(FLOATING, attributes, bounds.as_ptr(), &mut window) != 0 || window.is_null() {
            return None;
        }
        sys::SetWTitle(window, title.as_ptr());
        Some(WindowHandle::new(window))
    }
}

/// The front window of those that do not float: the active document.
pub fn front_document() -> Option<WindowId> {
    crate::main_thread::assert_main("windows::floating::front_document");
    let Some(calls) = calls() else { return super::front_window() };
    // SAFETY: a window of the window list, or null.
    unsafe {
        let window = (calls.front_document)();
        if window.is_null() { None } else { Some(WindowId::from_ptr(window)) }
    }
}

/// Makes the front document the active window if it is not. Closing or
/// hiding the active one leaves that to the program when it has palettes.
pub fn activate_front_document() {
    if let Some(front) = front_document() {
        if !is_active(front.0) {
            front.select();
        }
    }
}

/// Shows a palette in front of all documents. The active document stays so.
pub fn show(palette: WindowId) {
    set_visible(palette.0, true);
}

/// Hides a palette.
pub fn hide(palette: WindowId) {
    set_visible(palette.0, false);
}

/// Gives a palette the look of an active window if it has lost it, as when
/// the program was in the background or a dialog was up.
pub fn keep_active(palette: WindowId) {
    crate::main_thread::assert_main("windows::floating::keep_active");
    let window = palette.0;
    if is_open(window) && !is_active(window) {
        // SAFETY: the window is open.
        unsafe { sys::HiliteWindow(window, 1) };
    }
}

fn is_active(window: sys::WindowRef) -> bool {
    // SAFETY: the record of a window that the caller knows to be open.
    is_open(window) && unsafe { (*(window as sys::WindowPeek)).hilited != 0 }
}

fn set_visible(window: sys::WindowRef, shows: bool) {
    crate::main_thread::assert_main("windows::floating::show");
    if !is_open(window) {
        return;
    }
    // SAFETY: the window is open.
    unsafe {
        if ((*(window as sys::WindowPeek)).visible != 0) == shows {
            return;
        }
        // While it was hidden, it can have come to be behind the documents.
        if shows && is_under_document(window) {
            let front = front_document();
            sys::BringToFront(window);
            if let Some(front) = front {
                // The call before took this from it.
                front.select();
            }
        }
        sys::ShowHide(window, shows as sys::Boolean);
    }
}

/// Whether a window that does not float is in front of this one.
fn is_under_document(window: sys::WindowRef) -> bool {
    let Some(calls) = calls() else { return false };
    // SAFETY: the list's records are the Window Manager's live windows.
    unsafe {
        let mut next = sys::LMGetWindowList();
        while !next.is_null() && next as sys::WindowRef != window {
            let mut class = 0;
            if (calls.class)(next as sys::WindowRef, &mut class) == 0 && class != FLOATING {
                return true;
            }
            next = (*next).nextWindow;
        }
    }
    false
}
