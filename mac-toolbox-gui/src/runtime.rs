//! The run-time side of the windows.
//!
//! `#[window]` and `#[menu_bar]` read a function written as for egui. What they
//! leave of it calls the small functions here, each of which either tests the
//! event in hand or compares a value with what its item last showed and calls
//! the Toolbox only on a difference. A program names few of these itself:
//! `Ui`, `Menus`, `Shell`, `Window` and `App`.
use crate::toolbox::{self, Event};
pub use crate::toolbox::{Dialog, Item};
pub use crate::{Picture, Rect, Str, Words};

/// Something `ui.buttons` can make a button of.
pub trait Titled {
    fn title(&self) -> Words;
}

/// A value that can be compared with the one last shown, as 32 bits.
pub trait Key: Copy {
    fn key(self) -> i32;
}
/// A value a label can show: a number, or text from a resource.
pub trait Shows: Key {
    fn show(self, it: Item);
}
macro_rules! numbers {
    ($($ty:ty)*) => { $(
        impl Key for $ty { #[inline(always)] fn key(self) -> i32 { self as i32 } }
        impl Shows for $ty { #[inline(always)] fn show(self, it: Item) { toolbox::set_item_number(it, self as i32) } }
    )* };
}
numbers!(i16 u16 i32 u32);
impl Key for Words { #[inline(always)] fn key(self) -> i32 { self.id() as i32 } }
impl Shows for Words { #[inline(always)] fn show(self, it: Item) { toolbox::set_item_words(it, self) } }
/// Text the program holds: compared by its stamp, so an unchanged one costs one comparison.
impl<const N: usize> Key for &Str<N> { #[inline(always)] fn key(self) -> i32 { self.stamp() as i32 } }
impl<const N: usize> Shows for &Str<N> { #[inline(always)] fn show(self, it: Item) { toolbox::set_item_text(it, self) } }

// ---------------------------------------------------------------------------
// A window and its `ui` function
// ---------------------------------------------------------------------------

/// What `#[window]` makes of an `impl` block with a `ui` function.
pub trait Window: Sized {
    const ID: i16;
    /// What each item last showed, each at its own size.
    type Shown;
    const SHOWN: Self::Shown;
    /// The handle of each item, once it has been looked up.
    type Handles;
    const HANDLES: Self::Handles;
    /// The `DLOG`, `DITL` and `CNTL`s.
    const RESOURCES: ();
    /// The user items that outline default buttons.
    const OUTLINES: &'static [i16];
    /// The text field that starts out selected, or 0.
    const FIRST_FIELD: i16;
    /// For the pretend Toolbox of the development computer, which has no resource fork.
    const HOST_TITLE: &'static str;
    const HOST_ITEMS: &'static [u8];
    /// The button Return presses now, or 0.
    fn default_item(&self) -> i16;
    fn ui(&mut self, ui: &mut Ui<Self>);
}

/// What `#[menu_bar]` makes of a `menus` function.
pub trait App: Window {
    type MenuShown;
    const MENU_SHOWN: Self::MenuShown;
    const MENU_RESOURCES: ();
    const HOST_MENUS: &'static [(&'static str, &'static [&'static str])];
    /// The Apple menu's ID and how many of its items are the program's own
    /// (the desk accessories come after them), or 0 for no Apple menu.
    const APPLE_MENU: i16;
    const APPLE_ITEMS: i16;
    /// The ID of the standard Edit menu, or 0.
    const EDIT_MENU: i16;
    fn new() -> Self;
    fn menus(&mut self, ui: &mut Menus<Self>);
    /// Once, when the window is up and before the first event: start what
    /// the program does from the beginning (with the feature `async`,
    /// `cx.spawn(..)`). Nothing by default.
    #[inline(always)]
    fn start(&mut self, cx: &mut Start<'_>) { let _ = cx; }
}

/// What `App::start` may do: what `ui` may do besides showing things (`Shell`).
pub struct Start<'a> { cx: &'a mut Cx }
impl Shell for Start<'_> { fn cx(&mut self) -> &mut Cx { self.cx } }

/// What a run of `ui` asked for: nothing (0), or some of these.
const CLOSE: u8 = 1;
const QUIT: u8 = 2;
/// The window has just been made and has not had its first run of `ui`.
const OPENING: u8 = 4;
pub struct Cx { state: u8, wake: i16, _main_only: core::marker::PhantomData<*const ()> }

/// The item `$n` of the window `$ui` is for.
#[macro_export]
macro_rules! item {
    ($ui:ident, $n:expr) => { $crate::__rt::Item { dialog: $ui.dialog, number: $n, handle: &mut $ui.handles[($n - 1) as usize] } };
}

pub struct Response { clicked: bool }
impl Response {
    #[inline(always)] pub fn clicked(&self) -> bool { self.clicked }
}

const TICKED: u8 = 1;
const UPDATING: u8 = 4;

/// The event in hand, and the window it is for.
pub struct Ui<'a, V: Window> {
    pub dialog: Dialog,
    /// The item the user clicked, or 0.
    pub hit: i16,
    key: u8,
    what: u8,
    pub shown: &'a mut V::Shown,
    pub handles: &'a mut V::Handles,
    cx: &'a mut Cx,
}
impl<V: Window> Ui<'_, V> {
    #[inline(always)] pub fn button(&self, item: i16) -> Response { Response { clicked: self.hit == item } }
    /// Which of `count` items starting at `first` was clicked.
    #[inline(always)] pub fn hit_among(&self, first: i16, count: i16) -> Option<usize> {
        let index = self.hit - first;
        if self.hit != 0 && index >= 0 && index < count { Some(index as usize) } else { None }
    }
    /// The key just pressed, when no text field took it.
    #[inline(always)] pub fn key_pressed(&self) -> Option<u8> { if self.key != 0 { Some(self.key) } else { None } }
    #[inline(always)] pub fn ticked(&self) -> bool { self.what & TICKED != 0 }
    #[inline(always)] pub fn updating(&self) -> bool { self.what & UPDATING != 0 }
    /// Ask for a `Tick` event after this many ticks (sixtieths of a second).
    #[inline(always)] pub fn wake_every(&mut self, ticks: i16) { self.cx.wake = ticks }
    /// Close this dialog.
    #[inline(always)] pub fn close(&mut self) { self.cx.state |= CLOSE }
}

/// The menu command in hand.
pub struct Menus<'a, A: App> {
    menu: i16,
    item: i16,
    pub shown: &'a mut A::MenuShown,
    cx: &'a mut Cx,
}
impl<A: App> Menus<'_, A> {
    #[inline(always)] pub fn chosen(&self, menu: i16, item: i16) -> Response { Response { clicked: self.menu == menu && self.item == item } }
}

/// What a `ui` or `menus` function may do besides showing things.
pub trait Shell {
    #[doc(hidden)] fn cx(&mut self) -> &mut Cx;
    fn quit(&mut self) { self.cx().state |= QUIT }
    fn beep(&mut self) { toolbox::beep() }
    fn alert(&mut self, words: Words) { toolbox::alert(words) }
    fn confirm(&mut self, words: Words) -> bool { toolbox::confirm(words) }
    fn random(&mut self) -> i16 { toolbox::random() }
    /// Start an async task (feature `async`): it runs on the event loop's
    /// passes, and `ui` runs again when it changes a [`Shared`](crate::Shared)
    /// value `ui` shows, and when it ends. Dropping the
    /// [`Task`](crate::Task) ends it.
    #[cfg(feature = "async")]
    fn spawn<F: core::future::Future + 'static>(&mut self, future: F) -> crate::Task<F::Output> {
        crate::tasks::spawn(future)
    }
    /// Show a dialog and stay in it until its `ui` calls `close`.
    fn run_dialog<D: Window>(&mut self, dialog: &mut D) {
        if run_modal(dialog, true) { self.quit() }
    }
    /// Ask where to save, with `prompt` over the file's name, and write
    /// `record` there. `false` if the user cancelled or the disk refused.
    fn save_record<const N: usize, T: Record<N>>(&mut self, prompt: Words, record: &T) -> bool {
        match toolbox::save_prompt(prompt, u32::from_be_bytes(T::FILE_TYPE), u32::from_be_bytes(T::CREATOR)) {
            Some(file) => toolbox::write_file(&file, &record.to_bytes()),
            None => false,
        }
    }
    /// Ask for a file of `T`'s type and read a `T` from it. `None` if the
    /// user cancelled, or the file is not one `T::from_bytes` accepts.
    fn open_record<const N: usize, T: Record<N>>(&mut self) -> Option<T> {
        let file = toolbox::open_prompt(u32::from_be_bytes(T::FILE_TYPE))?;
        let mut bytes = [0; N];
        if toolbox::read_file(&file, &mut bytes) { T::from_bytes(&bytes) } else { None }
    }
}

/// Something that is saved to a file as `N` bytes. The program says how: a file
/// can come from anywhere, so reading one checks what it finds.
pub trait Record<const N: usize>: Sized {
    /// The file's type, four characters.
    const FILE_TYPE: [u8; 4];
    /// The creator of the files: the application's signature.
    const CREATOR: [u8; 4] = *b"????";
    fn to_bytes(&self) -> [u8; N];
    fn from_bytes(bytes: &[u8; N]) -> Option<Self>;
}
impl<V: Window> Shell for Ui<'_, V> { fn cx(&mut self) -> &mut Cx { self.cx } }
impl<A: App> Shell for Menus<'_, A> { fn cx(&mut self) -> &mut Cx { self.cx } }

// ---------------------------------------------------------------------------
// What the macros' output calls
// ---------------------------------------------------------------------------

#[inline(always)] pub fn toggle(value: &mut bool) { *value = !*value }
/// A click on a check box whose value nothing else decides: change it and show it, with no comparing.
#[inline(always)] pub fn toggle_shown(it: Item, shown: &mut bool, value: &mut bool) {
    let now = !*value;
    *value = now;
    *shown = now;
    toolbox::set_item_value(it, now as i16);
}
/// Set a check box or radio button that is known to show the other value.
#[inline(always)] pub fn set_bool(it: Item, shown: &mut bool, value: bool) {
    *shown = value;
    toolbox::set_item_value(it, value as i16);
}
/// In place of the stamp a field last showed: the user has typed in it since.
pub const TYPED_IN: u32 = u32::MAX;
/// Fetch a field's text if the user has typed in it since it was last fetched.
#[inline(always)] pub fn read_late<const N: usize>(it: Item, shown: &mut u32, value: &mut Str<N>) {
    if *shown == TYPED_IN { read_text(it, shown, value) }
}
#[inline(always)] pub fn set<T>(value: &mut T, to: T) { *value = to }

/// A slider the user dragged already shows its value, so that is remembered too.
#[inline(always)] pub fn drag(it: Item, shown: &mut i16, value: &mut i16) {
    *value = toolbox::item_value(it);
    *shown = *value;
}
#[inline(always)] pub fn show_label<T: Shows>(it: Item, shown: &mut i32, value: T) {
    let key = value.key();
    if *shown != key { *shown = key; value.show(it) }
}
#[inline(always)] pub fn show_bool(it: Item, shown: &mut bool, value: bool) {
    // Two tests and no comparison of truth values, which costs more on a 68000.
    if value { if !*shown { *shown = true; toolbox::set_item_value(it, 1) } }
    else if *shown { *shown = false; toolbox::set_item_value(it, 0) }
}
#[inline(always)] pub fn show_i16(it: Item, shown: &mut i16, value: i16) {
    if *shown != value { *shown = value; toolbox::set_item_value(it, value) }
}
#[inline(always)] pub fn show_enabled(it: Item, shown: &mut bool, on: bool) {
    if *shown != on { *shown = on; toolbox::set_item_enabled(it, on) }
}
#[inline(always)] pub fn show_picture(it: Item, shown: &mut i16, picture: Picture) {
    if *shown != picture.0 { *shown = picture.0; toolbox::set_item_picture(it.dialog, it.number, picture.0) }
}
/// The user typed: take the field's text into the program's value. The field
/// already shows it, so its stamp is remembered as shown.
#[inline(always)] pub fn read_text<const N: usize>(it: Item, shown: &mut u32, value: &mut Str<N>) {
    toolbox::item_text(it, value);
    *shown = value.stamp();
}
#[inline(always)] pub fn show_text<const N: usize>(it: Item, shown: &mut u32, value: &Str<N>) {
    if *shown != value.stamp() { *shown = value.stamp(); toolbox::set_item_text(it, value) }
}
/// One arm of a `match` takes the place of another. `true` if it just appeared.
#[inline(always)] pub fn show_arm(dialog: Dialog, shown: &mut (i16, i16), first: i16, count: i16) -> bool {
    if *shown == (first, count) { return false }
    toolbox::switch_items(dialog, shown.0, shown.1, first, count);
    *shown = (first, count);
    true
}
/// Up to `max` buttons, one for each thing in `list`.
#[inline(always)] pub fn show_buttons<T: Titled>(dialog: Dialog, first: i16, max: i16, shown: &mut usize, fresh: bool, list: &[T]) {
    let key = list.as_ptr() as usize ^ list.len();
    if fresh || *shown != key { *shown = key; title_buttons(dialog, first, max, list) }
}
fn title_buttons<T: Titled>(dialog: Dialog, first: i16, max: i16, list: &[T]) {
    for index in 0..max {
        match list.get(index as usize) {
            Some(button) => { toolbox::set_item_title(dialog, first + index, button.title()); toolbox::show_items(dialog, first + index, 1) }
            None => toolbox::hide_items(dialog, first + index, 1),
        }
    }
}
/// An area is drawn when the window asks for it, when it appears, and when `key` changes.
#[inline(always)] pub fn needs_paint(updating: bool, fresh: bool, shown: &mut i32, key: i32) -> bool {
    let changed = *shown != key;
    *shown = key;
    changed || updating || fresh
}
#[inline(always)] pub fn show_menu_enabled(menu: i16, item: i16, shown: &mut bool, on: bool) {
    if *shown != on { *shown = on; toolbox::enable_menu_item(menu, item, on) }
}
#[inline(always)] pub fn show_menu_check(menu: i16, item: i16, shown: &mut bool, on: bool) {
    if *shown != on { *shown = on; toolbox::check_menu_item(menu, item, on) }
}

/// QuickDraw, into one area of a window. Drawing is kept to the area, which
/// starts out wiped.
pub struct Port { dialog: Dialog, saved: usize, _main_only: core::marker::PhantomData<*const ()> }
impl Port {
    #[doc(hidden)] pub fn begin(dialog: Dialog, item: i16) -> Port { toolbox::assert_main("Port::begin"); Port { dialog, saved: toolbox::begin_paint(dialog, item), _main_only: core::marker::PhantomData } }
    #[doc(hidden)] pub fn end(self) { toolbox::end_paint(self.dialog, self.saved) }
    pub fn move_to(&mut self, x: i16, y: i16) { toolbox::move_to(x, y) }
    pub fn line_to(&mut self, x: i16, y: i16) { toolbox::line_to(x, y) }
    pub fn frame_rect(&mut self, rect: Rect) { toolbox::frame_rect(rect) }
    pub fn paint_rect(&mut self, rect: Rect) { toolbox::paint_rect(rect) }
    pub fn frame_oval(&mut self, rect: Rect) { toolbox::frame_oval(rect) }
    pub fn paint_oval(&mut self, rect: Rect) { toolbox::paint_oval(rect) }
    pub fn draw_text<const N: usize>(&mut self, text: &Str<N>) { toolbox::draw_text(text) }
    pub fn draw_number(&mut self, number: i16) { toolbox::draw_number(number) }
}

// ---------------------------------------------------------------------------
// Running
// ---------------------------------------------------------------------------

/// A window that is open: what the program holds of it.
struct Open<V: Window> { dialog: Dialog, shown: V::Shown, handles: V::Handles }

/// Make the window from its resources. Nothing is shown in it yet. `None` when the heap has no room for it.
fn new_record<V: Window>() -> Option<Open<V>> {
    #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
    toolbox::register_dialog(V::ID, V::HOST_TITLE, V::HOST_ITEMS);
    let record = Open { dialog: toolbox::get_new_dialog(V::ID), shown: V::SHOWN, handles: V::HANDLES };
    if record.dialog == 0 { return None } for item in V::OUTLINES { toolbox::install_outline(record.dialog, *item) }
    Some(record)
}
fn open<V: Window>(window: &mut V, cx: &mut Cx) -> Open<V> {
    let Some(mut record) = new_record::<V>() else { no_room() };
    deliver(window, &mut record, cx, 0, 0, 0);
    if V::FIRST_FIELD != 0 { toolbox::select_item_text(record.dialog, V::FIRST_FIELD) }
    record
}

/// One run of `ui`: the whole of an event.
#[inline]
fn deliver<V: Window>(window: &mut V, record: &mut Open<V>, cx: &mut Cx, hit: i16, key: u8, what: u8) {
    cx.wake = 0;
    #[cfg(feature = "async")]
    crate::tasks::ui_starts();
    window.ui(&mut Ui { dialog: record.dialog, hit, key, what, shown: &mut record.shown, handles: &mut record.handles, cx });
    #[cfg(feature = "async")]
    crate::tasks::ui_ends();
}

/// An event for a window. One that is not for it is handed back.
fn handle<V: Window>(window: &mut V, record: &mut Open<V>, cx: &mut Cx, event: Event) -> Option<Event> {
    match event {
        Event::Hit(item) => deliver(window, record, cx, item, 0, 0),
        Event::Key(13) | Event::Key(3) => {
            let item = window.default_item();
            if item != 0 && toolbox::item_enabled(record.dialog, item) { deliver(window, record, cx, item, 0, 0) }
        }
        Event::Key(key) => deliver(window, record, cx, 0, key, 0),
        Event::Tick => deliver(window, record, cx, 0, 0, TICKED),
        #[cfg(feature = "std")]
        Event::Pass => deliver(window, record, cx, 0, 0, 0),
        // The tasks ran (polled in `next_event`): `ui` shows what they changed.
        #[cfg(feature = "async")]
        Event::Tasks => deliver(window, record, cx, 0, 0, 0),
        Event::Update => deliver(window, record, cx, 0, 0, UPDATING),
        other => return Some(other),
    }
    None
}

/// The next item of a modal dialog that the user used. On a Mac the Dialog
/// Manager does everything else (Return for the default button included).
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
#[inline(always)]
fn modal_hit<D: Window>(_: &mut D, _: &mut Open<D>, _: &mut Cx) -> i16 { toolbox::modal_hit() }
#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn modal_hit<D: Window>(dialog: &mut D, record: &mut Open<D>, cx: &mut Cx) -> i16 {
    loop {
        match toolbox::modal_event() {
            Event::Hit(item) => return item,
            Event::Key(13) | Event::Key(3) => {
                let item = dialog.default_item();
                if item != 0 && toolbox::item_enabled(record.dialog, item) { return item }
            }
            other => {
                match handle(dialog, record, cx, other) {
                    Some(Event::Quit) => cx.state |= QUIT,
                    // The menus are not for a modal dialog.
                    Some(_) => {}
                    None => {}
                }
                if cx.state != 0 { return 0 }
            }
        }
    }
}

/// After the first run of `ui`: select the first text field. `false` if the
/// window is to close. Kept out of the loop, which tests one byte for it.
#[cold]
#[inline(never)]
fn opened<D: Window>(cx: &mut Cx, dialog: Dialog) -> bool {
    if cx.state != OPENING { return false }
    cx.state = 0;
    if D::FIRST_FIELD != 0 { toolbox::select_item_text(dialog, D::FIRST_FIELD) }
    true
}

/// Show a modal dialog and stay in it until its `ui` closes it. `true` if the
/// program is to quit. The loop has the one call of `ui` there is, so the
/// compiler puts the function's code here and nothing is called. No room for it: `no_room_modal`.
fn run_modal<D: Window>(dialog: &mut D, dispose: bool) -> bool {
    let mut cx = Cx { state: OPENING, wake: 0, _main_only: core::marker::PhantomData };
    let Some(mut record) = new_record::<D>() else { return no_room_modal(dispose) };
    let mut hit = 0;
    loop {
        // With std, item 0 after the first run is also a pass of the loop made
        // for the program's threads (see `toolbox::modal_hit`).
        deliver(dialog, &mut record, &mut cx, hit, 0, 0);
        if cx.state != 0 && !opened::<D>(&mut cx, record.dialog) { break }
        hit = modal_hit(dialog, &mut record, &mut cx);
    }
    // A program that is about to end leaves the window to ExitToShell, as C programs do.
    if dispose { toolbox::dispose_dialog(record.dialog) }
    cx.state & QUIT != 0
}

/// Run a program that is one modal dialog and nothing else.
pub fn run_one_dialog<D: Window>(dialog: &mut D) {
    toolbox::assert_main("mac_toolbox_gui::run_dialog");
    toolbox::init();
    #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
    toolbox::load_script();
    run_modal(dialog, false);
    #[cfg(feature = "async")]
    crate::tasks::shutdown();
    toolbox::flush_events();
    #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
    toolbox::finish();
}

/// Run an application whose one window is itself.
pub fn run<A: App>() {
    toolbox::assert_main("mac_toolbox_gui::run_app");
    toolbox::init();
    #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
    { toolbox::load_script(); toolbox::register_menus(A::HOST_MENUS); }
    toolbox::install_menus(A::APPLE_MENU);
    let mut app = A::new();
    let mut cx = Cx { state: 0, wake: 0, _main_only: core::marker::PhantomData };
    let mut menu_shown = A::MENU_SHOWN;
    let mut record = open(&mut app, &mut cx);
    app.start(&mut Start { cx: &mut cx });
    while cx.state & QUIT == 0 {
        let event = toolbox::next_event(cx.wake);
        match handle(&mut app, &mut record, &mut cx, event) {
            Some(Event::MenuDown(how)) => {
                // As Mac programs do: bring the menus up to date, then let the user choose.
                app.menus(&mut Menus { menu: 0, item: 0, shown: &mut menu_shown, cx: &mut cx });
                let (menu, item) = toolbox::menu_select(how);
                if menu != 0 {
                    if menu == A::APPLE_MENU && item > A::APPLE_ITEMS {
                        toolbox::open_desk_accessory(menu, item);
                    } else if menu == A::EDIT_MENU {
                        // Cut, Paste and Clear change a field as typing does.
                        let field = toolbox::edit_command(record.dialog, item);
                        if field != 0 { deliver(&mut app, &mut record, &mut cx, field, 0, 0) }
                    } else {
                        app.menus(&mut Menus { menu, item, shown: &mut menu_shown, cx: &mut cx });
                        deliver(&mut app, &mut record, &mut cx, 0, 0, 0);
                    }
                }
                toolbox::menu_done();
            }
            Some(_) => cx.state |= QUIT,
            None => {}
        }
    }
    // Quit: every task's future is dropped (timers come off the queue, open
    // files are closed) and the calls still in flight are waited for, before
    // the window's state (and the `Task`s in it) goes.
    #[cfg(feature = "async")]
    crate::tasks::shutdown();
    drop(app);
    #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
    toolbox::finish();
}


// ---------------------------------------------------------------------------
// No room for a window (at the end: panic locations above stay where they are)
// ---------------------------------------------------------------------------

/// The program's own window could not be made (the heap has no room for it,
/// `toolbox::get_new_dialog`): there is nothing to run.
#[cold]
#[inline(never)]
fn no_room() -> ! { panic!("no memory for the window") }

/// A modal dialog could not be made: a beep, and `false` (not quitting; the
/// program carries on without it). For a program that is only this dialog
/// (`dispose` false: `run_dialog`) there is nothing to run: [`no_room`].
#[cold]
#[inline(never)]
fn no_room_modal(dispose: bool) -> bool {
    if !dispose { no_room() }
    toolbox::beep();
    false
}
