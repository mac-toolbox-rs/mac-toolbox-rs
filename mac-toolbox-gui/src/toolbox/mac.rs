//! The Toolbox, for real: what each of the run-time side's calls does on a Mac.
//!
//! This is the framework's side, so the `unsafe` is here and not in a program.
//! Everything is written for the oldest system the crates run on (a Macintosh
//! Plus with System 3): the calls are those of the original Toolbox, and
//! `WaitNextEvent` is used where the system has it.
use super::{Dialog, Event, Item};
use crate::{Rect, Str, Words};
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::null_mut;
use mac_toolbox_sys as sys;

#[inline(always)]
fn ptr(dialog: Dialog) -> sys::DialogPtr { dialog as usize as sys::DialogPtr }
#[inline(always)]
fn rect(r: Rect) -> sys::Rect { sys::Rect { top: r.top, left: r.left, bottom: r.bottom, right: r.right } }
/// An empty Toolbox string.
const NOTHING: *const u8 = &0;

/// With std: panic when the caller is not the main thread (see mac-toolbox-base's
/// `main_thread`). Nothing without std.
#[inline(always)]
#[cfg_attr(feature = "std", track_caller)]
pub fn assert_main(what: &'static str) {
    mac_toolbox_core::main_thread::assert_main(what)
}

/// What a program does first: InitGraf, InitFonts, InitWindows, InitMenus,
/// TEInit, InitDialogs and InitCursor.
#[inline]
pub fn init() {
    mac_toolbox_core::init::init_all();
}
#[inline]
pub fn flush_events() {
    unsafe { sys::FlushEvents(-1, -1) }
}

// ---------------------------------------------------------------------------
// Dialogs and their items
// ---------------------------------------------------------------------------

#[inline]
pub fn get_new_dialog(id: i16) -> Dialog { // 0 when the heap has no room for it (`mem::has_room_for_dialog`): the Dialog Manager does not check
    if !mac_toolbox_core::mem::has_room_for_dialog(id) { 0 } else { unsafe { sys::GetNewDialog(id, null_mut(), usize::MAX as sys::WindowPtr) as usize as Dialog } }
}
#[inline]
pub fn dispose_dialog(dialog: Dialog) {
    mac_toolbox_core::mem::__before_dispose();
    unsafe { sys::DisposeDialog(ptr(dialog)) }
}

/// One item of a dialog's list: its kind, its handle (a control's
/// `ControlHandle`, the text of a text item, a picture's `PicHandle`) and where it is.
#[inline(never)]
fn find_item(dialog: Dialog, item: i16) -> (i16, sys::Handle, sys::Rect) {
    let mut kind = MaybeUninit::<i16>::uninit();
    let mut handle = MaybeUninit::<sys::Handle>::uninit();
    let mut bounds = MaybeUninit::<sys::Rect>::uninit();
    unsafe {
        sys::GetDialogItem(ptr(dialog), item, kind.as_mut_ptr(), handle.as_mut_ptr(), bounds.as_mut_ptr());
        (kind.assume_init(), handle.assume_init(), bounds.assume_init())
    }
}
/// Search the dialog's item list for an item's handle. Apart from `find_item`,
/// which the rarer calls use, the one place that does.
#[inline(never)]
fn find_handle(dialog: Dialog, item: i16) -> usize {
    let mut kind = MaybeUninit::<i16>::uninit();
    let mut handle = MaybeUninit::<sys::Handle>::uninit();
    let mut bounds = MaybeUninit::<sys::Rect>::uninit();
    unsafe {
        sys::GetDialogItem(ptr(dialog), item, kind.as_mut_ptr(), handle.as_mut_ptr(), bounds.as_mut_ptr());
        handle.assume_init() as usize
    }
}
/// An item's handle: looked up the first time, remembered after that.
#[inline(always)]
fn handle_of(it: Item) -> sys::Handle {
    if *it.handle == 0 { *it.handle = find_handle(it.dialog, it.number) }
    *it.handle as sys::Handle
}
#[inline(always)]
pub fn set_item_value(it: Item, value: i16) {
    unsafe { sys::SetControlValue(handle_of(it) as sys::ControlHandle, value) }
}
#[inline(always)]
pub fn item_value(it: Item) -> i16 {
    unsafe { sys::GetControlValue(handle_of(it) as sys::ControlHandle) }
}
#[inline(always)]
pub fn set_item_enabled(it: Item, on: bool) {
    unsafe { sys::HiliteControl(handle_of(it) as sys::ControlHandle, if on { 0 } else { 255 }) }
}
/// Whether a button can be pressed now (it is not dimmed).
pub fn item_enabled(dialog: Dialog, item: i16) -> bool {
    let (_, handle, _) = find_item(dialog, item);
    unsafe { (**(handle as sys::ControlHandle)).contrlHilite != 255 }
}
/// Room for an item's new text and for drawing it (`TextBox` makes a
/// TextEdit record): the Dialog Manager does not check.
#[inline(never)]
fn text_room(len: usize) -> bool {
    mac_toolbox_core::mem::has_room(len + mac_toolbox_core::mem::ROOM_TEXT_EDIT)
}
pub fn set_item_number(it: Item, number: i32) {
    if !text_room(12) { return }
    let mut text = MaybeUninit::<[u8; 256]>::uninit();
    unsafe {
        sys::NumToString(number, text.as_mut_ptr() as *mut u8);
        sys::SetDialogItemText(handle_of(it), text.as_ptr() as *const u8);
    }
}
/// A `Str` is already a Toolbox string, so nothing is copied.
#[inline(always)]
pub fn set_item_text<const N: usize>(it: Item, text: &Str<N>) {
    if !text_room(N) { return }
    unsafe { sys::SetDialogItemText(handle_of(it), text.as_pascal()) }
}
/// The Dialog Manager gives up to 255 characters; `into` keeps the first `N`.
pub fn item_text<const N: usize>(it: Item, into: &mut Str<N>) {
    let mut pascal = MaybeUninit::<[u8; 256]>::uninit();
    unsafe {
        let from = pascal.as_mut_ptr() as *mut u8;
        sys::GetDialogItemText(handle_of(it), from);
        into.fill(|bytes| {
            let len = (*from as usize).min(N);
            core::ptr::copy_nonoverlapping(from.add(1), bytes.as_mut_ptr(), len);
            len as u8
        });
    }
}
#[inline]
pub fn select_item_text(dialog: Dialog, item: i16) {
    unsafe { sys::SelectDialogItemText(ptr(dialog), item, 0, 32767) }
}

/// Call `with` on the text of a `STR ` resource. The resource can be purged
/// and the Toolbox call can move memory, so it is locked for the call.
fn with_words(words: Words, with: impl FnOnce(*const u8)) {
    unsafe {
        // Loading the STR is the program's allocation: refused in the
        // low-space state, never the memory reserve.
        let handle = mac_toolbox_core::mem::program_alloc(null_mut(), || sys::GetString(words.id())) as sys::Handle;
        if handle.is_null() { return with(NOTHING) }
        sys::HLock(handle);
        with(*handle as *const u8);
        sys::HUnlock(handle);
    }
}
/// Show the text of a `STR ` resource in a text item.
pub fn set_item_words(it: Item, words: Words) {
    let handle = handle_of(it);
    if !text_room(255) { return }
    with_words(words, |text| unsafe { sys::SetDialogItemText(handle, text) });
}
/// Give a button the text of a `STR ` resource as its title.
pub fn set_item_title(dialog: Dialog, item: i16, words: Words) {
    let (_, handle, _) = find_item(dialog, item);
    if !text_room(255) { return }
    with_words(words, |text| unsafe { sys::SetControlTitle(handle as sys::ControlHandle, text) });
}
/// Show another `PICT` resource in a picture item. The Dialog Manager draws it
/// when it next draws the window, which is asked for here.
pub fn set_item_picture(dialog: Dialog, item: i16, picture: i16) {
    let (kind, _, bounds) = find_item(dialog, item);
    unsafe {
        let handle = mac_toolbox_core::mem::program_alloc(null_mut(), || sys::GetPicture(picture)) as sys::Handle;
        if handle.is_null() { return }
        sys::SetDialogItem(ptr(dialog), item, kind, handle, &bounds);
        let mut saved = MaybeUninit::<sys::GrafPtr>::uninit();
        sys::GetPort(saved.as_mut_ptr());
        sys::SetPort(ptr(dialog));
        sys::InvalRect(&bounds);
        sys::SetPort(saved.assume_init());
    }
}

/// The heavy outline of a default button: a user item around the button, drawn
/// by the Dialog Manager whenever the window is.
unsafe extern "pascal" fn draw_outline(dialog: sys::DialogPtr, item: i16) {
    let mut kind = MaybeUninit::<i16>::uninit();
    let mut handle = MaybeUninit::<sys::Handle>::uninit();
    let mut bounds = MaybeUninit::<sys::Rect>::uninit();
    sys::GetDialogItem(dialog, item, kind.as_mut_ptr(), handle.as_mut_ptr(), bounds.as_mut_ptr());
    sys::PenSize(3, 3);
    sys::FrameRoundRect(bounds.as_ptr(), 16, 16);
    sys::PenSize(1, 1);
}
/// What a user item's handle is for the Dialog Manager: the procedure itself
/// on 68k, a routine descriptor on PowerPC (the Dialog Manager is 68k code
/// there and would run a bare PowerPC address as 68k instructions: "error
/// type 7" when the window was first drawn, Mac OS 9.2.1, found by the async
/// probe). Made once and kept.
fn outline_proc() -> sys::Handle {
    #[cfg(target_arch = "m68k")]
    {
        draw_outline as *const () as usize as sys::Handle
    }
    #[cfg(target_arch = "powerpc")]
    {
        static UPP: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
        use core::sync::atomic::Ordering::Relaxed;
        if UPP.load(Relaxed) == 0 {
            // SAFETY: the main thread (a window is being made); the descriptor
            // is never disposed of, as it is used for as long as the program runs.
            UPP.store(unsafe { sys::NewUserItemUPP(Some(draw_outline)) } as usize, Relaxed);
        }
        UPP.load(Relaxed) as sys::Handle
    }
}
pub fn install_outline(dialog: Dialog, item: i16) {
    // Written out, not through `find_item`: every program with a default button
    // does this when it opens, and the values need not be copied about.
    let mut kind = MaybeUninit::<i16>::uninit();
    let mut handle = MaybeUninit::<sys::Handle>::uninit();
    let mut bounds = MaybeUninit::<sys::Rect>::uninit();
    unsafe {
        let dialog = ptr(dialog);
        sys::GetDialogItem(dialog, item, kind.as_mut_ptr(), handle.as_mut_ptr(), bounds.as_mut_ptr());
        sys::SetDialogItem(dialog, item, kind.assume_init(), outline_proc(), bounds.as_ptr());
    }
}

/// What a user item's handle holds: the procedure the Dialog Manager calls. On 68k
/// that is the function itself. On PowerPC the Dialog Manager calls it through the
/// Mixed Mode Manager, which runs anything but a routine descriptor as 68k code, so
/// the function's address (a transition vector) would be run as 68k instructions and
/// end at a wild address; the descriptor is made once and kept.
#[cfg(target_arch = "m68k")]
#[inline(always)]
unsafe fn outline_proc() -> sys::Handle {
    draw_outline as *const () as usize as sys::Handle
}
#[cfg(not(target_arch = "m68k"))]
unsafe fn outline_proc() -> sys::Handle {
    static mut OUTLINE: sys::UserItemUPP = null_mut();
    let upp = core::ptr::addr_of_mut!(OUTLINE);
    if (*upp).is_null() {
        *upp = sys::NewUserItemUPP(Some(draw_outline));
    }
    *upp as sys::Handle
}

#[inline]
pub fn show_items(dialog: Dialog, first: i16, count: i16) {
    for item in first..first + count {
        if mac_toolbox_core::compat::is_64k_rom() {
            move_item_64k(dialog, item, false);
        } else {
            unsafe { sys::ShowDialogItem(ptr(dialog), item) }
        }
    }
}
#[inline]
pub fn hide_items(dialog: Dialog, first: i16, count: i16) {
    for item in first..first + count {
        if mac_toolbox_core::compat::is_64k_rom() {
            move_item_64k(dialog, item, true);
        } else {
            unsafe { sys::HideDialogItem(ptr(dialog), item) }
        }
    }
}
/// `HideDItem`/`ShowDItem` (A827, A828) as the 128K ROM does them, for the
/// 64K ROM, which lacks them: a hidden item's rectangle is moved 16,384
/// pixels to the right (and its control hidden), and its old place erased
/// and redrawn.
#[cold]
fn move_item_64k(dialog: Dialog, item: i16, hide: bool) {
    let mut kind = 0i16;
    let mut handle: sys::Handle = null_mut();
    let mut bounds = sys::Rect::default();
    unsafe {
        let d = ptr(dialog);
        sys::GetDialogItem(d, item, &mut kind, &mut handle, &mut bounds);
        if (bounds.left < 8192) != hide {
            return; // already where it should be
        }
        let dh: i16 = if hide { 16384 } else { -16384 };
        // InvalRect works in the current port, which must be the dialog's
        // window (ShowDItem and HideDItem set it themselves).
        let mut saved = MaybeUninit::<sys::GrafPtr>::uninit();
        sys::GetPort(saved.as_mut_ptr());
        sys::SetPort(d);
        if hide {
            sys::EraseRect(&bounds);
            sys::InvalRect(&bounds);
        }
        bounds.left += dh;
        bounds.right += dh;
        sys::SetDialogItem(d, item, kind, handle, &bounds);
        if kind & 0x7F >= 4 && kind & 0x7F <= 7 && !handle.is_null() {
            // ctrlItem + btnCtrl/chkCtrl/radCtrl/resCtrl: the control itself
            let control = handle as sys::ControlHandle;
            if hide {
                sys::HideControl(control);
            }
            sys::MoveControl(control, bounds.left, bounds.top);
            if !hide {
                sys::ShowControl(control);
            }
        }
        if !hide {
            sys::InvalRect(&bounds);
        }
        sys::SetPort(saved.assume_init());
    }
}
pub fn switch_items(dialog: Dialog, hide_first: i16, hide_count: i16, show_first: i16, show_count: i16) {
    hide_items(dialog, hide_first, hide_count);
    show_items(dialog, show_first, show_count);
}

/// One event of a modal dialog, which is always an item: the Dialog Manager does the rest.
#[inline(always)]
pub fn modal_hit() -> i16 {
    // With std: the console window's text has been seen (see mac-toolbox-base's `console`).
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    mac_toolbox_core::console::mark_seen();
    let mut item = MaybeUninit::<i16>::uninit();
    // With std, while threads run: a filter that lets them run and ends with
    // item 0 when the dialog's `ui` should read what they sent.
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    let filter = mac_toolbox_core::main_thread::modal_filter(true);
    #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
    let filter = null_mut();
    // With tasks: they keep running, and a pass that polled one ends with
    // item 0, so the dialog's `ui` shows what they changed.
    #[cfg(feature = "async")]
    let filter = { let f = crate::tasks::modal::filter(true); if f.is_null() { filter } else { f } };
    mac_toolbox_core::mem::restore_reserve();
    unsafe { sys::ModalDialog(filter, item.as_mut_ptr()); item.assume_init() }
}

// ---------------------------------------------------------------------------
// What a program draws itself
// ---------------------------------------------------------------------------

/// Start drawing in a user item: the window becomes the port, drawing is kept
/// to the item, and the item is wiped. What it gives back is for `end_paint`.
pub fn begin_paint(dialog: Dialog, item: i16) -> usize {
    let (_, _, mut bounds) = find_item(dialog, item);
    let mut saved = MaybeUninit::<sys::GrafPtr>::uninit();
    unsafe {
        sys::GetPort(saved.as_mut_ptr());
        sys::SetPort(ptr(dialog));
        sys::ClipRect(&mut bounds);
        sys::EraseRect(&bounds);
        saved.assume_init() as usize
    }
}
pub fn end_paint(dialog: Dialog, saved: usize) {
    unsafe {
        // A window's clip is everything, until a program narrows it.
        let mut all = sys::Rect { top: -32767, left: -32767, bottom: 32767, right: 32767 };
        sys::ClipRect(&mut all);
        let _ = dialog;
        sys::SetPort(saved as sys::GrafPtr);
    }
}
#[inline] pub fn move_to(x: i16, y: i16) { unsafe { sys::MoveTo(x, y) } }
#[inline] pub fn line_to(x: i16, y: i16) { unsafe { sys::LineTo(x, y) } }
#[inline] pub fn frame_rect(r: Rect) { unsafe { sys::FrameRect(&rect(r)) } }
#[inline] pub fn paint_rect(r: Rect) { unsafe { sys::PaintRect(&rect(r)) } }
#[inline] pub fn frame_oval(r: Rect) { unsafe { sys::FrameOval(&rect(r)) } }
#[inline] pub fn paint_oval(r: Rect) { unsafe { sys::PaintOval(&rect(r)) } }
#[inline] pub fn draw_text<const N: usize>(text: &Str<N>) { unsafe { sys::DrawString(text.as_pascal()) } }
pub fn draw_number(number: i16) {
    let mut text = MaybeUninit::<[u8; 256]>::uninit();
    unsafe {
        sys::NumToString(number as i32, text.as_mut_ptr() as *mut u8);
        sys::DrawString(text.as_ptr() as *const u8);
    }
}

// ---------------------------------------------------------------------------
// Sound, chance, alerts
// ---------------------------------------------------------------------------

#[inline]
pub fn beep() {
    unsafe { sys::SysBeep(1) }
}
#[inline]
pub fn random() -> i16 {
    unsafe { sys::Random() }
}

/// The alerts this crate brings with it (`stock_resources!` in `lib.rs`): one
/// with OK, one with OK and Cancel. Each shows the text given to `ParamText`.
pub const ALERT_ID: i16 = 20000;
pub const CONFIRM_ID: i16 = 20001;

fn stock_alert(words: Words, id: i16) -> i16 {
    let mut item = 0;
    if !mac_toolbox_core::mem::has_room_for_alert(id, if id == ALERT_ID { 1 } else { 2 }) {
        return item;
    }
    with_words(words, |text| unsafe {
        sys::ParamText(text, NOTHING, NOTHING, NOTHING);
        #[cfg(all(feature = "std", not(target_os = "aux")))]
        let filter = mac_toolbox_core::main_thread::modal_filter(false);
        #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
        let filter = null_mut();
        // With tasks: they keep running while the alert is up.
        #[cfg(feature = "async")]
        let filter = { let f = crate::tasks::modal::filter(false); if f.is_null() { filter } else { f } };
        item = if id == ALERT_ID { sys::NoteAlert(id, filter) } else { sys::CautionAlert(id, filter) };
    });
    item
}
pub fn alert(words: Words) {
    stock_alert(words, ALERT_ID);
}
/// `true` if the user chose OK.
pub fn confirm(words: Words) -> bool {
    stock_alert(words, CONFIRM_ID) == 1
}

// ---------------------------------------------------------------------------
// Menus
// ---------------------------------------------------------------------------

/// Put up the menu bar from `MBAR` 128. `apple` is the Apple menu's ID (or 0):
/// the desk accessories are added to it.
pub fn install_menus(apple: i16) {
    unsafe {
        let bar = sys::GetNewMBar(128);
        if bar.is_null() { return }
        sys::SetMenuBar(bar);
        if apple != 0 {
            let menu = sys::GetMenuHandle(apple);
            if !menu.is_null() { sys::AppendResMenu(menu, u32::from_be_bytes(*b"DRVR")) }
        }
        sys::DrawMenuBar();
    }
}
pub fn enable_menu_item(menu: i16, item: i16, on: bool) {
    unsafe {
        let handle = sys::GetMenuHandle(menu);
        if on { sys::EnableItem(handle, item) } else { sys::DisableItem(handle, item) }
    }
}
pub fn check_menu_item(menu: i16, item: i16, on: bool) {
    unsafe { sys::CheckItem(sys::GetMenuHandle(menu), item, on as sys::Boolean) }
}

/// In an `Event::MenuDown`: a Command key (its character is the low byte). Without it, the mouse's place.
const BY_KEY: u32 = 0x8000_0000;

/// Let the user choose from the menus: (menu ID, item number), or (0, 0). The
/// title stays lit until `menu_done`.
pub fn menu_select(how: u32) -> (i16, i16) {
    let choice = unsafe { if how & BY_KEY != 0 { sys::MenuKey(how as u8 as i16) } else { sys::MenuSelect(how) } };
    ((choice >> 16) as i16, choice as i16)
}
pub fn menu_done() {
    unsafe { sys::HiliteMenu(0) }
}
/// Open the desk accessory that is an item of the Apple menu.
pub fn open_desk_accessory(menu: i16, item: i16) {
    let mut name = MaybeUninit::<[u8; 256]>::uninit();
    let mut saved = MaybeUninit::<sys::GrafPtr>::uninit();
    unsafe {
        sys::GetPort(saved.as_mut_ptr());
        sys::GetMenuItemText(sys::GetMenuHandle(menu), item, name.as_mut_ptr() as *mut u8);
        sys::OpenDeskAcc(name.as_ptr() as *const u8);
        sys::SetPort(saved.assume_init());
    }
}
/// An item of the standard Edit menu (Undo, a line, Cut, Copy, Paste, Clear).
/// A desk accessory in front takes it; if none does, it is for the dialog's
/// text field. The field's item number if its text may have changed, else 0.
pub fn edit_command(dialog: Dialog, item: i16) -> i16 {
    unsafe {
        if sys::SystemEdit(item - 1) != 0 { return 0 }
        let dialog = ptr(dialog);
        match item {
            3 => sys::DialogCut(dialog),
            4 => return { sys::DialogCopy(dialog); 0 },
            5 => sys::DialogPaste(dialog),
            6 => sys::DialogDelete(dialog),
            _ => return 0,
        }
        (*(dialog as sys::DialogPeek)).editField + 1
    }
}

// ---------------------------------------------------------------------------
// Events
// ---------------------------------------------------------------------------

#[cfg(feature = "std")]
const NULL: i16 = 0;
const MOUSE_DOWN: i16 = 1;
const KEY_DOWN: i16 = 3;
const AUTO_KEY: i16 = 5;
const UPDATE: i16 = 6;
const COMMAND_KEY: i16 = 0x0100;
// What `FindWindow` says of a place.
const IN_MENU_BAR: i16 = 1;
const IN_SYSTEM_WINDOW: i16 = 2;
const IN_CONTENT: i16 = 3;
const IN_DRAG: i16 = 4;

/// With std: whether a pass of the event loop with no event runs `ui`: after
/// a worker's `wake`, while any thread the program made is running, and
/// otherwise a quarter of a second after the last such pass. The last is for
/// a thread's final result, sent just before it ended (no thread is running
/// any more when the loop looks), and for threads that the C library does
/// not count.
#[cfg(feature = "std")]
fn threads_pass() -> bool {
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use mac_toolbox_core::main_thread;
    /// When the last pass was, in ticks. The main thread's only.
    static LAST_PASS: AtomicU32 = AtomicU32::new(0);
    let now = unsafe { sys::TickCount() };
    let pass = main_thread::take_wake()
        || main_thread::threads_running().is_some_and(|n| n > 0)
        || now.wrapping_sub(LAST_PASS.load(Relaxed)) >= 15;
    if pass {
        LAST_PASS.store(now, Relaxed);
    }
    pass
}

/// With std: the time the program's timer (`ui.wake_every`, `ui.every`) is
/// due, kept through the passes made for threads, which run `ui` without
/// ending the timer (0: none). The main thread's only.
#[cfg(feature = "std")]
static PASS_DEADLINE: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

/// Whether the system has `WaitNextEvent`: asked once.
fn has_wait_next_event() -> bool {
    static mut ANSWER: u8 = 0;
    unsafe {
        if ANSWER == 0 { ANSWER = if mac_toolbox_core::compat::has_wait_next_event() { 1 } else { 2 } }
        ANSWER == 1
    }
}

/// The next thing the user does that is for the program, or the timer:
/// `sleep` is how many ticks from now a `Tick` is wanted, 0 for none.
///
/// Everything else is seen to here: desk accessories, dragging the window,
/// bringing it to the front, the Dialog Manager's own work (drawing the
/// window, tracking its controls, typing in its text fields, the caret).
pub fn next_event(sleep: i16) -> Event {
    let mut record = MaybeUninit::<sys::EventRecord>::zeroed();
    let event = record.as_mut_ptr();
    unsafe {
        let wake = sys::TickCount().wrapping_add(sleep as u32);
        // With std: after a pass for the threads, the timer asked for before it.
        #[cfg(feature = "std")]
        let wake = {
            use core::sync::atomic::Ordering::Relaxed;
            let kept = PASS_DEADLINE.load(Relaxed);
            PASS_DEADLINE.store(0, Relaxed);
            if sleep != 0 && kept != 0 { kept } else { wake }
        };
        loop {
            // With std: std's threads run while this one waits.
            #[cfg(feature = "std")]
            mac_toolbox_core::events::yield_to_threads();
            // With tasks: one pass (completions wake their tasks, woken tasks
            // are polled). If it polled a task, `ui` runs after this event,
            // or after the null event if nothing else comes: the events are
            // still taken first, so a busy task cannot starve the window.
            #[cfg(feature = "async")]
            let (tasks_ran, ui_owed) = crate::tasks::pass();
            // The memory reserve back, when the heap has the room (mem).
            mac_toolbox_core::mem::restore_reserve();
            if has_wait_next_event() {
                // Up to a quarter of a second for other programs, less if the timer is sooner.
                let rest = if sleep != 0 { (wake.wrapping_sub(sys::TickCount()) as i32).clamp(0, 15) } else { 15 };
                // With std: a tick while threads are running, none after a `wake`.
                #[cfg(feature = "std")]
                let rest = mac_toolbox_core::main_thread::loop_sleep_ticks(rest as u32) as i32;
                // With tasks: no sleep after a pass that polled (the tasks
                // may be ready again), else no later than the next timer.
                #[cfg(feature = "async")]
                let rest = if tasks_ran { 0 } else { mac_toolbox_async::runtime::sleep_ticks(rest as u32) as i32 };
                #[cfg(feature = "async")]
                let before = sys::TickCount();
                sys::WaitNextEvent(-1, event, rest, null_mut());
                // With tasks: a wait that overslept shows in the runtime's
                // stats (a task's timer was late by that much).
                #[cfg(feature = "async")]
                if crate::tasks::started() {
                    mac_toolbox_async::runtime::note_wait(rest as u32, sys::TickCount().wrapping_sub(before));
                }
            } else {
                sys::SystemTask();
                sys::GetNextEvent(-1, event);
            }
            let what = (*event).what;
            let character = (*event).message as u8;
            // With std: the console window (println!) draws itself (not on
            // A/UX, where standard output is the UNIX one).
            #[cfg(all(feature = "std", not(target_os = "aux")))]
            if what == UPDATE {
                let window = mac_toolbox_core::windows::WindowId::from_ptr((*event).message as usize as sys::WindowPtr);
                if mac_toolbox_core::console::is_console_window(window) {
                    sys::BeginUpdate(window.as_ptr());
                    mac_toolbox_core::console::update(window);
                    sys::EndUpdate(window.as_ptr());
                    continue;
                }
            }
            match what {
                MOUSE_DOWN => {
                    let mut window = MaybeUninit::<sys::WindowPtr>::zeroed();
                    let part = sys::FindWindow((*event).where_, window.as_mut_ptr());
                    let window = window.assume_init();
                    match part {
                        IN_MENU_BAR => return Event::MenuDown((*event).where_ & !BY_KEY),
                        IN_SYSTEM_WINDOW => { sys::SystemClick(event, window); continue }
                        IN_DRAG => {
                            let anywhere = sys::Rect { top: -32000, left: -32000, bottom: 32000, right: 32000 };
                            sys::DragWindow(window, (*event).where_, &anywhere);
                            continue;
                        }
                        IN_CONTENT if window != sys::FrontWindow() => { sys::SelectWindow(window); continue }
                        IN_CONTENT => {}
                        _ => continue,
                    }
                }
                KEY_DOWN | AUTO_KEY => {
                    if (*event).modifiers & COMMAND_KEY != 0 {
                        if what == KEY_DOWN { return Event::MenuDown(BY_KEY | character as u32) }
                        continue;
                    }
                    // Return and Enter press the default button, which the caller knows.
                    if character == 13 || character == 3 { return Event::Key(character) }
                }
                _ => {}
            }
            if sys::IsDialogEvent(event) != 0 {
                let mut dialog = MaybeUninit::<sys::DialogPtr>::zeroed();
                let mut item = MaybeUninit::<i16>::zeroed();
                if sys::DialogSelect(event, dialog.as_mut_ptr(), item.as_mut_ptr()) != 0 {
                    return Event::Hit(item.assume_init());
                }
                if what == UPDATE { return Event::Update }
            }
            // A key no text field took.
            if what == KEY_DOWN || what == AUTO_KEY { return Event::Key(character) }
            if sleep != 0 && (sys::TickCount().wrapping_sub(wake) as i32) >= 0 { return Event::Tick }
            #[cfg(feature = "async")]
            if ui_owed { return Event::Tasks }
            // With std: a pass of the loop with nothing to do runs `ui`,
            // which reads what the program's threads sent: each pass while
            // any is running or after a `wake`, a quarter of a second apart
            // otherwise. A timer the program asked for stays due when it was.
            #[cfg(feature = "std")]
            if what == NULL && threads_pass() {
                if sleep != 0 { PASS_DEADLINE.store(wake, core::sync::atomic::Ordering::Relaxed) }
                return Event::Pass;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Files
// ---------------------------------------------------------------------------

/// The file a program's records go to, as the user chose it.
pub struct Chosen { volume: i16, name: [u8; 64] }

/// Ask where to save, with the text of a `STR ` resource as the prompt.
pub fn save_prompt(prompt: Words, kind: u32, creator: u32) -> Option<Chosen> {
    let mut reply = MaybeUninit::<sys::SFReply>::zeroed();
    with_words(prompt, |text| unsafe { sys::SFPutFile(PROMPT_AT, text, NOTHING, null_mut(), reply.as_mut_ptr()) });
    let reply = unsafe { reply.assume_init() };
    if reply.good == 0 { return None }
    unsafe {
        // A file that is there already is written over.
        let _ = sys::Create(reply.fName.as_ptr(), reply.vRefNum, creator, kind);
    }
    Some(Chosen { volume: reply.vRefNum, name: reply.fName })
}
/// Ask for a file of one type.
pub fn open_prompt(kind: u32) -> Option<Chosen> {
    let mut reply = MaybeUninit::<sys::SFReply>::zeroed();
    let mut kinds = [kind];
    unsafe { sys::SFGetFile(PROMPT_AT, NOTHING, null_mut(), 1, kinds.as_mut_ptr(), null_mut(), reply.as_mut_ptr()) }
    let reply = unsafe { reply.assume_init() };
    if reply.good == 0 { return None }
    Some(Chosen { volume: reply.vRefNum, name: reply.fName })
}
/// Where the file dialogs go: 80 down, 80 across.
const PROMPT_AT: sys::Point = (80 << 16) | 80;

/// Write `bytes` as the whole of the file. `false` if that failed.
pub fn write_file(file: &Chosen, bytes: &[u8]) -> bool {
    let mut number = 0i16;
    let mut count = bytes.len() as i32;
    unsafe {
        if sys::FSOpen(file.name.as_ptr(), file.volume, &mut number) != 0 { return false }
        let mut ok = sys::SetEOF(number, 0) == 0;
        ok = ok && sys::FSWrite(number, &mut count, bytes.as_ptr() as *const c_void) == 0;
        sys::FSClose(number);
        let _ = sys::FlushVol(null_mut(), file.volume);
        ok
    }
}
/// Fill `bytes` from the start of the file. `false` if the file is shorter, or that failed.
pub fn read_file(file: &Chosen, bytes: &mut [u8]) -> bool {
    let mut number = 0i16;
    let mut count = bytes.len() as i32;
    unsafe {
        if sys::FSOpen(file.name.as_ptr(), file.volume, &mut number) != 0 { return false }
        let ok = sys::FSRead(number, &mut count, bytes.as_mut_ptr() as *mut c_void) == 0 && count as usize == bytes.len();
        sys::FSClose(number);
        ok
    }
}
