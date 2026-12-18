//! interop_window: std's types on a worker thread, the Toolbox's on the main
//! thread, converted on the main thread ("Toolbox interop" in the crate docs).
//!
//! The one rule: std types (`String`, `Vec<u8>`, `std::fs`) on any thread;
//! Toolbox types (`Pstr255`, `MacString`, `HVec`, `RawHandle`, windows, menus,
//! TextEdit) on the main thread only; convert on the main thread.
//!
//! A worker thread makes plain std data: a title and lines of text with
//! characters outside ASCII (é ü ß — €), a line with a character that Mac OS
//! Roman lacks (✓), a 300-character line, 256 bytes in a `Vec<u8>`, and a
//! text file it writes with `std::fs` and reads back (in the program's folder,
//! or on `/std-test` when that is read-only). It sends all of it through a
//! `std::sync::mpsc` channel. The main thread then uses it in the Toolbox:
//!
//! - the window's title: `Pstr255::try_from(&str)` (all or nothing)
//! - lines drawn with `draw_string`: `Pstr255::from_str_lossy` (a missing
//!   character becomes `?`, a long line is cut at 255), and the `TextError`
//!   that `try_from` gives for the line too long and the one it cannot map
//! - a menu item's text: `Menu::set_item_text`, read back with `item_text`
//! - a TextEdit insert: `strings::to_macroman(&str)` and `TextEditHandle::insert`
//!   (with `strings::to_mac_line_ends` first: each `\n` becomes the Mac's `\r`)
//! - an `HVec<u8>` and a `RawHandle` filled from the `Vec<u8>`, compared back
//!   with `Vec::from`
//! - the other way: a `STR#` resource read into a `Pstr255` and made a
//!   `String` (`String::from(&*pstr)`), sent to the worker, which compares it
//!   with the text it was built from
//! - `dialogs::param_text` for a note alert's `^0` and `^1`
//!
//! `std-test interop: P/T` (P checks of T passed) goes to the console and
//! RAM for the test runner, and a line per check to `std-result.txt`. Then the
//! note alert shows the worker's file text through `^0`.
//!
//! Where the Mac has no threads (a Macintosh Plus) the "worker" runs on the
//! main thread, before the window opens.
//!
//! Build (PowerPC): cargo build -p mac-toolbox --features std --example interop_window --release
//!        --target powerpc-unknown-macos9 -Zbuild-std=std,panic_abort
//!        (68k: --target m68k-unknown-macosclassic)
#![forbid(unsafe_code)]

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
fn main() {
    program::main()
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod program {
    use std::hint::black_box;
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
    use std::thread;

    use mac_toolbox::collections::HVec;
    use mac_toolbox::dialogs;
    use mac_toolbox::handle::RawHandle;
    use mac_toolbox::menus::MenuBar;
    use mac_toolbox::prelude::*;
    use mac_toolbox::strings::{self, mstr, Pstr255, TextError};
    use mac_toolbox::textedit::TextEditHandle;

    #[menu_rsrc(id = 128, title = "\x14")]
    pub enum AppleMenu {
        #[item("About interop_window")]
        About,
    }

    #[menu_rsrc(id = 129, title = "File")]
    pub enum FileMenu {
        #[item("Show Alert", cmd = 'A')]
        ShowAlert,
        #[item("Quit", cmd = 'Q')]
        Quit,
    }

    /// "Show Alert", the first item of the File menu.
    const SHOW_ALERT_ITEM: i16 = 1;

    #[menu_bar_rsrc]
    pub enum MenuSelection {
        Apple(AppleMenu),
        File(FileMenu),
    }

    /// Text that the program carries as a resource; the main thread reads it
    /// and the worker compares it with `GREETING`.
    #[string_list_rsrc(id = 130)]
    pub enum Texts {
        #[string("Grüße aus der Ressource — 5 ¢")]
        Greeting,
    }
    const GREETING: &str = "Grüße aus der Ressource — 5 ¢";

    #[alert_rsrc(
        id = 131,
        bounds = [0, 0, 130, 400],
        style = Note,
        position = AlertPositionMainScreen,
        items = [
            static_text(bounds = [10, 60, 90, 390], "^0\r^1"),
        ]
    )]
    pub enum WorkerAlert {
        #[button(bounds = [96, 310, 120, 390], text = "OK")]
        Ok,
    }

    /// Fits a Macintosh Plus (512 by 342), above the console window.
    const BOUNDS: Rect = Rect::new(44, 8, 236, 504);
    /// Where the TextEdit text goes, in the window.
    const TEXT_BOX: Rect = Rect::new(120, 10, 186, 486);

    /// What the worker makes: std data only.
    struct Made {
        title: String,
        lines: Vec<String>,
        unmappable: String,
        long: String,
        bytes: Vec<u8>,
        /// The file's text, as `std::fs` read it back, or why not.
        file: Result<(PathBuf, String), String>,
        /// The resource's text, as the main thread sent it, equal to `GREETING`.
        resource_ok: bool,
    }

    /// The worker: plain std, no Toolbox. `resource` is the text the main
    /// thread read from the `STR#` resource.
    fn make(resource: String) -> Made {
        let text = "Datei: Grüße, café, naïve — 12 € (UTF-8 on disk)\nzweite Zeile";
        let file = (|| -> std::io::Result<(PathBuf, String)> {
            let mut path = std::env::current_dir()?.join("interop-test.txt");
            if std::fs::write(&path, text).is_err() {
                path = PathBuf::from("/std-test/interop-test.txt");
                std::fs::write(&path, text)?;
            }
            let back = std::fs::read_to_string(&path)?;
            let _ = std::fs::remove_file(&path);
            Ok((path, back))
        })()
        .map_err(|e| format!("{:?}: {e}", e.kind()));
        Made {
            title: "Grüße — interop".to_string(),
            lines: vec![
                "std on a worker: é ü ß — € (Mac OS Roman)".to_string(),
                format!("{} bytes made, {} chars of file text", 256, text.chars().count()),
            ],
            unmappable: "done \u{2713} (a check mark)".to_string(),
            long: "x".repeat(300),
            bytes: (0..=255u8).collect(),
            file,
            resource_ok: resource == GREETING,
        }
    }

    struct Check {
        passed: usize,
        total: usize,
        lines: Vec<String>,
    }

    impl Check {
        fn new() -> Self {
            Self { passed: 0, total: 0, lines: Vec::new() }
        }
        fn check(&mut self, name: &str, ok: bool, detail: String) {
            self.total += 1;
            if ok {
                self.passed += 1;
            }
            let line = format!("{} {name}: {detail}", if ok { "ok  " } else { "FAIL" });
            println!("interop: {line}");
            self.lines.push(line);
        }
    }

    struct InteropWindow {
        window: Option<WindowHandle>,
        text: Option<TextEditHandle>,
        rx: Option<Receiver<Made>>,
        how: String,
        /// The lines to draw: converted on the main thread.
        shown: Vec<Pstr255>,
        /// The texts for the alert's ^0 and ^1.
        alert: (Pstr255, Pstr255),
        alert_due: bool,
    }

    impl InteropWindow {
        /// The worker's data is in: convert it here, on the main thread, and
        /// use it in the Toolbox.
        fn finish(&mut self, made: Made) {
            let mut c = Check::new();

            // The window's title: all or nothing.
            match Pstr255::try_from(made.title.as_str()) {
                Ok(title) => {
                    if let Some(ref w) = self.window {
                        w.set_title(&title);
                    }
                    c.check("title", title.len() == made.title.chars().count() && String::from(&*title) == made.title,
                        format!("{:?} as {} Mac OS Roman bytes", made.title, title.len()));
                }
                Err(e) => c.check("title", false, e.to_string()),
            }

            // Lines to draw: lossy, so that something always shows.
            self.shown.clear();
            for line in &made.lines {
                self.shown.push(Pstr255::from_str_lossy(line));
            }
            let first = String::from(&*self.shown[0]);
            c.check("draw_string text", first == made.lines[0], format!("{first:?}"));

            // The errors try_from gives, and what lossy does instead.
            let unmappable = Pstr255::try_from(made.unmappable.as_str());
            let lossy = Pstr255::from_str_lossy(&made.unmappable);
            c.check("unmappable", matches!(unmappable, Err(TextError::Unmappable { ch: '\u{2713}', at: 5 }))
                && lossy.as_bytes() == b"done ? (a check mark)",
                format!("{:?}, lossy {:?}", unmappable.err(), String::from(&*lossy)));
            self.shown.push(lossy);
            let long = Pstr255::try_from(made.long.as_str());
            c.check("too long", long == Err(TextError::TooLong { len: 300, max: 255 })
                && Pstr255::from_str_lossy(&made.long).len() == 255,
                format!("{}", long.err().map(|e| e.to_string()).unwrap_or_default()));

            // A menu item's text, and back.
            let item = Pstr255::try_from("Zeige den Hinweis …").unwrap_or_default();
            match MenuBar::new().menu(FILE_MENU) {
                Some(menu) => {
                    menu.set_item_text(SHOW_ALERT_ITEM, &item);
                    let back = String::from(&*menu.item_text(SHOW_ALERT_ITEM));
                    c.check("menu item", back == "Zeige den Hinweis …", format!("{back:?}"));
                }
                None => c.check("menu item", false, "File menu not in the menu bar".into()),
            }

            // The file text, read with std::fs on the worker, into TextEdit.
            match &made.file {
                // Rust's line end is "\n", the Toolbox's "\r": TextEdit breaks
                // a line at "\r" and draws "\n" as a box. Nothing converts
                // line ends by itself; `to_mac_line_ends` does, by choice.
                Ok((path, text)) => match (strings::to_macroman(&strings::to_mac_line_ends(text)), &self.text) {
                    (Ok(bytes), Some(te)) => {
                        let before = te.len();
                        let ok = te.insert(mstr::from_bytes(&bytes));
                        c.check("TextEdit insert", ok && te.len() == before + bytes.len(),
                            format!("{} bytes from {}", bytes.len(), path.display()));
                    }
                    (Err(e), _) => c.check("TextEdit insert", false, e.to_string()),
                    (_, None) => c.check("TextEdit insert", false, "no TextEdit record".into()),
                },
                Err(e) => c.check("TextEdit insert", false, format!("std::fs on the worker: {e}")),
            }

            // The Vec<u8> into Memory Manager handles, and back.
            match HVec::<u8>::try_from(made.bytes.as_slice()) {
                Ok(v) => c.check("HVec from Vec<u8>", Vec::from(&v) == made.bytes, format!("{} bytes", v.len())),
                Err(e) => c.check("HVec from Vec<u8>", false, e.to_string()),
            }
            match RawHandle::try_from_bytes(&made.bytes) {
                Ok(h) => c.check("RawHandle from Vec<u8>", Vec::from(&h) == made.bytes && h.size() == 256,
                    format!("{} bytes", h.size())),
                Err(e) => c.check("RawHandle from Vec<u8>", false, e.to_string()),
            }

            // The other way: the STR# resource, read here, compared there.
            c.check("resource to String", made.resource_ok, format!("the worker got {GREETING:?}"));

            // The alert's ^0 and ^1.
            let file_line = match &made.file {
                Ok((_, text)) => text.lines().next().unwrap_or("").to_string(),
                Err(e) => e.clone(),
            };
            self.alert = (Pstr255::from_str_lossy(&file_line), Pstr255::from_str_lossy(&made.title));
            c.check("param_text text", String::from(&*self.alert.0) == file_line, format!("{file_line:?}"));

            let mut result = format!("interop_window ({})\n", self.how);
            for line in &c.lines {
                result.push_str(line);
                result.push('\n');
            }
            result.push_str(&format!("interop: {}/{}\n", c.passed, c.total));
            let at = if std::path::Path::new("/std-test").is_dir() { "/std-test/std-result.txt" } else { "std-result.txt" };
            if let Err(e) = std::fs::write(at, &result) {
                println!("interop: no result file at {at}: {e}");
            }
            // Built at run time, for the test runner (it looks for it in RAM).
            println!("std-test {}: {}/{}", black_box("interop"), c.passed, c.total);
            self.alert_due = true;
            if let Some(ref w) = self.window {
                w.inval_rect(&BOUNDS.to_local());
            }
        }

        fn draw(&mut self, ctx: &mut Ctx) {
            let Some(ref window) = self.window else { return };
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(window);
            port.erase_rect(&BOUNDS.to_local());
            port.move_to(10, 18);
            port.draw_string(&Pstr255::from_str_lossy(&format!("std data made {}", self.how)));
            let mut v = 36;
            for line in &self.shown {
                port.move_to(10, v);
                port.draw_string(line);
                v += 16;
            }
            if self.shown.is_empty() {
                port.move_to(10, v);
                port.draw_string(p!("waiting for the worker ..."));
            }
            if let Some(ref te) = self.text {
                te.update(&TEXT_BOX);
            }
        }

        fn show_alert(&mut self, ctx: &mut Ctx) {
            dialogs::param_text(&[&self.alert.0, &self.alert.1]);
            let _ = ctx.get::<DialogManager>().note::<WorkerAlert>();
        }
    }

    /// Start the worker: on a thread, or (no threads) here.
    fn start(resource: String, tx: Sender<Made>) -> Result<(), Made> {
        match thread::Builder::new().name("interop".into()).spawn(move || {
            let _ = tx.send(make(resource));
        }) {
            Ok(_) => Ok(()),
            Err(_) => Err(make(GREETING.to_string())),
        }
    }

    impl Application for InteropWindow {
        fn new() -> Self {
            Self {
                window: None,
                text: None,
                rx: None,
                how: String::new(),
                shown: Vec::new(),
                alert: (Pstr255::new(), Pstr255::new()),
                alert_due: false,
            }
        }

        fn init(&mut self, ctx: &mut Ctx) {
            ctx.get::<MenuManager>().setup::<MenuSelection>();
            let w = ctx.get::<WindowManager>().create(&BOUNDS, p!("interop"), true);
            if let Some(ref w) = w {
                w.show();
                self.text = ctx.get::<TextEdit>().create_rich_field(w, &TEXT_BOX, mstr::from_bytes(b""));
            }
            self.window = w;

            // A resource read here, on the main thread, sent to the worker as
            // a String.
            let mut buf = Pstr255::new();
            let resource = String::from(Texts::Greeting.load_into(&mut buf));
            let (tx, rx) = mpsc::channel();
            match start(resource.clone(), tx) {
                Ok(()) => {
                    self.how = "on a worker thread".into();
                    self.rx = Some(rx);
                }
                Err(mut made) => {
                    self.how = "here (no threads)".into();
                    made.resource_ok = resource == GREETING;
                    self.finish(made);
                }
            }
        }

        fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
            match event {
                Event::MenuSelect(raw) => match raw.as_menu::<MenuSelection>() {
                    Some(MenuSelection::Apple(AppleMenu::About)) => {
                        println!("interop_window: std data from a worker, used in the Toolbox");
                        Command::None
                    }
                    Some(MenuSelection::File(FileMenu::ShowAlert)) => {
                        self.show_alert(ctx);
                        Command::None
                    }
                    Some(MenuSelection::File(FileMenu::Quit)) => Command::Quit,
                    None => Command::None,
                },
                Event::KeyDown(key) if key.modifiers().command() && matches!(key.char_code(), b'q' | b'Q') => {
                    Command::Quit
                }
                Event::Update(id) if self.window.as_ref().map(|w| w.id()) == Some(id) => {
                    self.draw(ctx);
                    Command::None
                }
                Event::MouseDown(e) => {
                    let _ = e.find_window().default_behavior(&e, &ctx.drag_bounds());
                    Command::None
                }
                _ => Command::None,
            }
        }

        /// The main thread takes the worker's data here.
        fn idle(&mut self, ctx: &mut Ctx) {
            if let Some(ref rx) = self.rx {
                match rx.try_recv() {
                    Ok(made) => {
                        self.rx = None;
                        self.finish(made);
                        return;
                    }
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Disconnected) => {
                        self.rx = None;
                        println!("std-test {}: 0/1 (the worker ended without data)", black_box("interop"));
                    }
                }
            }
            // After the window has drawn once with the data.
            if self.alert_due && self.rx.is_none() {
                self.alert_due = false;
                self.show_alert(ctx);
            }
        }
    }

    pub fn main() {
        AppBuilder::new().standard().run::<InteropWindow>();
    }
}
