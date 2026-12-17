//! std_demo: Rust's standard library and the Toolbox framework in one program.
//!
//! The window shows, each from std:
//!
//! - a line read back from a file that `std::fs` created and wrote in the
//!   program's folder (or, where that volume cannot be written, as on a CD,
//!   on the first writable one of `/std-test` and `/Macintosh HD`);
//! - the date and time from `std::time::SystemTime`;
//! - a list built with `BTreeMap`, `HashSet` and `format!`;
//! - a counter that a `std::thread` worker updates through a
//!   `std::sync::mpsc` channel, while the event loop waits for events (the
//!   framework's loop lets the worker run);
//! - a line fetched with `std::net::TcpStream` from the test runner's echo
//!   server at 10.0.2.2:47652 (QEMU's address for the host).
//!
//! Where the Mac has no Thread Manager (a Macintosh Plus) or no network, the
//! window says so and the program goes on. `println!` writes a log to the
//! console window beside the program's window; `File > Quit` (Command-Q)
//! ends the program without the console's "press a key" prompt.
//!
//! When every check has its answer the window shows a line
//! `std-tbx demo: N/N ...`, which the test runner looks for in RAM.
//!
//! Build-time choices, for the tests (environment variables at `cargo build`):
//! `STD_DEMO_CONSOLE` = `window` (default), `file` or `discard`, where
//! `println!` goes; `STD_DEMO_QUIT` = seconds after that line until the
//! program quits by itself, as `File > Quit` does (default: it does not);
//! `STD_DEMO_PANIC` = `1` to panic then instead (with the feature
//! `panic_alert` the panic alert shows); `STD_DEMO_OVERFLOW` = `1` to
//! overflow the main stack first thing, before any output, by a recursion
//! that allocates in every frame: the C library's "stack overflow" report is
//! then the program's first console output and is written with less than its
//! reserve of stack left (the test runner's marker, `std-tbx overflow:
//! recursing`, is made just before; the screenshot shows the report).
//!
//! Build: cargo build -p mac-toolbox-app --features std --example std_demo --release
//!        --target powerpc-unknown-macos9 -Zbuild-std=std,panic_abort
//!        (or m68k-unknown-macosclassic, with CARGO_PROFILE_RELEASE_LTO=fat)

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::console::{self, Output};
use mac_toolbox_core::events::post_app_event;
use mac_toolbox_core::strings::Pstr255;
use mac_toolbox_rsrc::{menu_bar_rsrc, menu_rsrc};

#[menu_rsrc(id = 128, title = "\x14")]
pub enum AppleMenu {
    #[item("About std_demo")]
    About,
}

#[menu_rsrc(id = 129, title = "File")]
pub enum FileMenu {
    #[item("Quit", cmd = 'Q')]
    Quit,
}

#[menu_bar_rsrc]
pub enum MenuSelection {
    Apple(AppleMenu),
    File(FileMenu),
}

/// The test runner's echo server, as a QEMU guest reaches the host.
const ECHO: ([u8; 4], u16) = ([10, 0, 2, 2], 47652);
/// The message of the application event that asks the program to quit.
const QUIT_REQUEST: u32 = 0x5155_4954; // 'QUIT'

/// What the worker threads send to the event loop.
enum Msg {
    /// The worker's n-th result: the n-th prime.
    Count(u32, u64),
    /// The network thread's line, or what went wrong.
    Net(Result<String, String>),
}

struct Demo {
    window: Option<WindowHandle>,
    rx: Option<Receiver<Msg>>,
    started: Instant,
    started_at: SystemTime,
    file: Result<(PathBuf, String), String>,
    list: String,
    list_ok: bool,
    /// The worker: Ok while it runs, Err(why) when there are no threads.
    worker: Result<(), String>,
    count: u32,
    prime: u64,
    /// None while the network thread is still at work.
    net: Option<Result<String, String>>,
    marker: String,
    marker_built: Option<Instant>,
    /// The seconds the window shows (it is redrawn when they change).
    shown_secs: u64,
}

fn window_bounds() -> Rect {
    // Fits a Macintosh Plus (512 by 342), above the console window.
    Rect::new(44, 8, 224, 504)
}

/// Write a file, read it back, and give its first line.
fn file_check() -> Result<(PathBuf, String), String> {
    let mut places: Vec<PathBuf> = Vec::new();
    if let Ok(here) = std::env::current_dir() {
        places.push(here);
    }
    places.push(PathBuf::from("/std-test"));
    places.push(PathBuf::from("/Macintosh HD"));
    let text = format!("Hello from std::fs, {} bytes of text\nsecond line\n", black_box(37));
    let mut tried = Vec::new();
    for place in places {
        let path = place.join("tbx-demo.txt");
        let written = fs::File::create(&path).and_then(|mut f| {
            f.write_all(text.as_bytes())?;
            f.sync_all()
        });
        if let Err(e) = written {
            tried.push(format!("{}: {e}", place.display()));
            continue;
        }
        let mut back = String::new();
        return match fs::File::open(&path).and_then(|mut f| f.read_to_string(&mut back)) {
            Ok(_) if back == text => Ok((path, back.lines().next().unwrap_or("").to_string())),
            Ok(n) => Err(format!("read back {n} bytes that differ")),
            Err(e) => Err(format!("read back: {e}")),
        };
    }
    Err(tried.join("; "))
}

/// A list from std's collections.
fn list_check() -> (String, bool) {
    let words = "the quick brown fox jumps over the lazy dog and the cat";
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for w in words.split(' ') {
        *counts.entry(w).or_default() += 1;
    }
    let letters: HashSet<char> = words.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    let top: Vec<String> = counts.iter().take(5).map(|(w, n)| format!("{w}x{n}")).collect();
    let text = format!("{}  ({} words, {} letters)", top.join(" "), counts.len(), letters.len());
    // "the" three times, 26 different letters, 10 different words.
    (text, counts["the"] == 3 && letters.len() == 26 && counts.len() == 10)
}

/// The worker: the primes, one every quarter of a second, until the event
/// loop stops listening.
fn worker(tx: Sender<Msg>) {
    let mut n = 0u32;
    let mut candidate = 1u64;
    loop {
        candidate += 1;
        if (2..candidate).take_while(|d| d * d <= candidate).any(|d| candidate % d == 0) {
            continue;
        }
        n += 1;
        if tx.send(Msg::Count(n, candidate)).is_err() {
            return;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

/// One exchange with the echo server: its greeting, then an echo.
fn fetch_line() -> Result<String, String> {
    let addr: SocketAddr = ECHO.into();
    let run = || -> std::io::Result<String> {
        let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(10))?;
        s.set_read_timeout(Some(Duration::from_secs(10)))?;
        let mut greeting = Vec::new();
        let mut byte = [0u8; 1];
        while !greeting.ends_with(b"\n") && s.read(&mut byte)? == 1 {
            greeting.push(byte[0]);
        }
        s.write_all(b"tbx-demo")?;
        let mut echo = [0u8; 8];
        s.read_exact(&mut echo)?;
        let _ = s.shutdown(Shutdown::Write);
        Ok(format!("{} / echo {}", String::from_utf8_lossy(&greeting).trim_end(), String::from_utf8_lossy(&echo)))
    };
    run().map_err(|e| format!("{:?}: {e}", e.kind()))
}

/// Seconds since 1970 as a date and time (UTC; the Mac's clock is local time).
fn date_time(t: SystemTime) -> String {
    let secs = match t.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    };
    let (days, rest) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", rest / 3600, rest / 60 % 60, rest % 60)
}

impl Demo {
    fn invalidate(&self) {
        if let Some(ref w) = self.window {
            w.inval_rect(&window_bounds().to_local());
        }
    }

    fn draw(&self, ctx: &mut Ctx) {
        let Some(ref window) = self.window else { return };
        let mut windows = ctx.get::<WindowManager>();
        let port = windows.set_port(window);
        port.erase_rect(&window_bounds().to_local());
        let mut v = 18;
        let mut line = Pstr255::new();
        let mut show = |text: &str| {
            line.clear();
            let _ = line.write_str(text);
            port.move_to(10, v);
            port.draw_string(&line);
            v += 16;
        };
        show(&format!("std + Toolbox on {}", if cfg!(target_arch = "m68k") { "68k" } else { "PowerPC" }));
        show(&match &self.file {
            // The name only: the whole path does not fit (on q800 it is
            // "/Mac OS 7.6.1/System Folder/Startup Items/tbx-demo.txt").
            Ok((path, first)) => format!("file {}: \"{first}\"", path.file_name().unwrap_or_default().display()),
            Err(e) => format!("file: none written ({e})"),
        });
        show(&format!("time: {}  (up {} s)", date_time(SystemTime::now()), self.started.elapsed().as_secs()));
        show(&format!("list: {}", self.list));
        show(&match &self.worker {
            Ok(()) => format!("thread: {} primes so far, the last {}", self.count, self.prime),
            Err(e) => format!("thread: none ({e})"),
        });
        show(&match &self.net {
            None => "net: asking 10.0.2.2:47652 ...".to_string(),
            Some(Ok(l)) => format!("net: {l}"),
            Some(Err(e)) => format!("net: none ({e})"),
        });
        show(if self.marker.is_empty() { "waiting for the checks ..." } else { &self.marker });
        show("File > Quit (Command-Q) quits.");
    }

    /// Take what the threads sent; true if anything came.
    fn poll(&mut self) -> bool {
        let Some(ref rx) = self.rx else { return false };
        let mut any = false;
        loop {
            match rx.try_recv() {
                Ok(Msg::Count(n, p)) => {
                    self.count = n;
                    self.prime = p;
                }
                Ok(Msg::Net(r)) => {
                    println!("net: {r:?}");
                    self.net = Some(r);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.rx = None;
                    break;
                }
            }
            any = true;
        }
        any
    }

    /// When every check has its answer: the line the test runner looks for.
    fn maybe_finish(&mut self) {
        if !self.marker.is_empty() || self.net.is_none() || self.started.elapsed() < Duration::from_secs(2) {
            return;
        }
        if self.worker.is_ok() && self.count < 3 {
            return;
        }
        let time_ok = SystemTime::now().duration_since(self.started_at).map_or(false, |d| d >= Duration::from_secs(1));
        let net_ok = matches!(self.net, Some(Ok(ref l)) if l.starts_with("hello from the host") && l.ends_with("tbx-demo"));
        let mut checks = vec![self.file.is_ok(), time_ok, self.list_ok];
        if self.worker.is_ok() {
            checks.push(self.count >= 3);
        }
        if net_ok {
            checks.push(true);
        }
        let passed = checks.iter().filter(|&&c| c).count();
        self.marker = format!(
            "std-tbx demo: {}/{} {} {}",
            black_box(passed),
            checks.len(),
            if self.worker.is_ok() { "thread ok" } else { "no threads" },
            if net_ok { "net ok" } else { "no net" }
        );
        println!("{}", self.marker);
        self.marker_built = Some(Instant::now());
    }

    fn menu(&mut self, sel: MenuSelection) -> Command {
        match sel {
            MenuSelection::Apple(AppleMenu::About) => {
                println!("std_demo: std and mac-toolbox-rs together");
                Command::None
            }
            MenuSelection::File(FileMenu::Quit) => {
                println!("quitting");
                Command::Quit
            }
        }
    }
}

impl Application for Demo {
    fn new() -> Self {
        let (list, list_ok) = list_check();
        Self {
            window: None,
            rx: None,
            started: Instant::now(),
            started_at: SystemTime::now(),
            file: Err("not tried".into()),
            list,
            list_ok,
            worker: Err("not started".into()),
            count: 0,
            prime: 0,
            net: None,
            marker: String::new(),
            marker_built: None,
            shown_secs: 0,
        }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        ctx.get::<MenuManager>().setup::<MenuSelection>();
        let w = ctx.get::<WindowManager>().create(&window_bounds(), p!("std + Toolbox"), true);
        if let Some(ref w) = w {
            w.show();
        }
        self.window = w;

        self.file = file_check();
        println!("file: {:?}", self.file);

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let net_tx = tx.clone();
        self.worker = thread::Builder::new()
            .name("primes".into())
            .spawn(move || worker(tx))
            .map(|_| ())
            .map_err(|e| format!("{:?}", e.kind()));
        println!("worker: {:?}", self.worker);
        // The network in a thread of its own, so the window stays live; with
        // no threads, here (it fails at once where there is no network).
        let spawned = thread::Builder::new().name("net".into()).spawn(move || {
            let _ = net_tx.send(Msg::Net(fetch_line()));
        });
        if spawned.is_err() {
            let r = fetch_line();
            println!("net: {r:?}");
            self.net = Some(r);
        }
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            Event::MenuSelect(raw) => raw.as_menu::<MenuSelection>().map_or(Command::None, |s| self.menu(s)),
            Event::KeyDown(key) if key.modifiers().command() && matches!(key.char_code(), b'q' | b'Q') => {
                self.menu(MenuSelection::File(FileMenu::Quit))
            }
            Event::Update(id) if self.window.as_ref().map(|w| w.id()) == Some(id) => {
                self.draw(ctx);
                Command::None
            }
            Event::MouseDown(e) => {
                let _ = e.find_window().default_behavior(&e, &ctx.drag_bounds());
                Command::None
            }
            // The timed quit (STD_DEMO_QUIT) takes the menu's way out.
            Event::Unknown { what: 12, message: QUIT_REQUEST } => self.menu(MenuSelection::File(FileMenu::Quit)),
            _ => Command::None,
        }
    }

    fn idle(&mut self, _ctx: &mut Ctx) {
        let secs = self.started.elapsed().as_secs();
        if self.poll() || secs != self.shown_secs {
            self.shown_secs = secs;
            self.maybe_finish();
            self.invalidate();
        }
        let Some(built) = self.marker_built else { return };
        if let Some(secs) = option_env!("STD_DEMO_QUIT").and_then(|s| s.parse::<u64>().ok()) {
            if built.elapsed() >= Duration::from_secs(secs) {
                self.marker_built = None;
                if option_env!("STD_DEMO_PANIC") == Some("1") {
                    panic!("std_demo: a panic on purpose, {} primes in", self.count);
                }
                post_app_event(1, QUIT_REQUEST);
            }
        }
    }
}

/// One frame of the stack overflow test (`STD_DEMO_OVERFLOW`): a block from
/// the heap and half a KB of stack, then the next frame. The C library's check
/// in `malloc` stops the program when fewer than 8 KiB of stack are left.
#[inline(never)]
#[allow(unconditional_recursion)]
fn overflow(depth: u32) -> u32 {
    let block = black_box(Box::new([depth as u8; 64]));
    let mut frame = [0u8; 512];
    black_box(&mut frame);
    overflow(depth + 1) + u32::from(block[0]) + u32::from(frame[1])
}

// An ordinary `fn main`: std's start-up calls it. The framework does the rest
// (the panic alert's hook with `panic_alert`, the `at_exit` hooks at the end).
fn main() {
    if option_env!("STD_DEMO_OVERFLOW") == Some("1") {
        // The marker, made at run time and kept (never printed).
        let marker = format!("std-tbx overflow: {}", black_box("recursing"));
        black_box(Box::leak(marker.into_boxed_str()));
        black_box(overflow(0));
    }
    console::set_output(match option_env!("STD_DEMO_CONSOLE") {
        Some("file") => Output::File,
        Some("discard") => Output::Discard,
        _ => Output::Window,
    });
    println!("std_demo: {} bytes in a Vec", vec![0u8; 1000].len());
    AppBuilder::new().standard().run::<Demo>();
}
