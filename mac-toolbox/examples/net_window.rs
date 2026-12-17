//! net_window: a TCP round trip with `std::net` from a worker thread, shown in a window.
//!
//! With the feature `std` a program's networking is `std::net` (the
//! framework's own, `mac_toolbox::net`, is for programs without std and is
//! not there at all with it). A `std::net` call blocks the thread that makes
//! it, so the program makes them on a worker thread: the event loop goes on,
//! and the window stays live while the worker connects and waits.
//!
//! The worker connects to 10.0.2.2:47652 (the host's echo server, as a guest
//! of QEMU's user network sees it: `run-std-test.py --net` starts it), reads
//! the server's greeting line, sends `net-window`, reads the echo back and
//! sends the outcome to the window through a plain `std::sync::mpsc`
//! channel, which `Application::idle` empties. The worker never touches the
//! Toolbox; only the main thread draws.
//!
//! Where the Mac has no threads (a Macintosh Plus) the program makes the
//! same calls on the main thread, before the window opens (there is no
//! network there either: it fails at once). When the answer is in, the
//! window shows it and `net window: tcp round trip ok` (or `failed`) is
//! printed to the console window.
//!
//! Build (PowerPC): cargo build -p mac-toolbox --features std --example net_window --release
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
    use std::fmt::Write as _;
    use std::hint::black_box;
    use std::io::{Read, Write};
    use std::net::{Shutdown, SocketAddr, TcpStream};
    use std::sync::mpsc::{self, Receiver, TryRecvError};
    use std::thread;
    use std::time::{Duration, Instant};

    use mac_toolbox::prelude::*;
    use mac_toolbox::strings::Pstr255;

    #[menu_rsrc(id = 128, title = "\x14")]
    pub enum AppleMenu {
        #[item("About net_window")]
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

    /// Fits a Macintosh Plus (512 by 342), above the console window.
    const BOUNDS: Rect = Rect::new(44, 8, 170, 504);
    /// The echo server: QEMU's address for the host, the test runner's port.
    const SERVER: ([u8; 4], u16) = ([10, 0, 2, 2], 47652);
    /// What the worker sends, and expects back.
    const PAYLOAD: &[u8] = b"net-window";
    const WAIT: Duration = Duration::from_secs(10);

    /// What the worker found: plain data, sent to the main thread.
    struct RoundTrip {
        greeting: String,
        echo: String,
        took: Duration,
    }

    /// Connect, read the greeting line, send the payload, read it back.
    /// Plain blocking calls: this runs on a worker thread.
    fn round_trip() -> Result<RoundTrip, String> {
        let start = Instant::now();
        let run = || -> std::io::Result<RoundTrip> {
            let addr: SocketAddr = SERVER.into();
            let mut stream = TcpStream::connect_timeout(&addr, WAIT)?;
            stream.set_read_timeout(Some(WAIT))?;
            let mut greeting = Vec::new();
            let mut byte = [0u8; 1];
            while !greeting.ends_with(b"\n") && stream.read(&mut byte)? == 1 {
                greeting.push(byte[0]);
            }
            stream.write_all(PAYLOAD)?;
            let mut echo = [0u8; PAYLOAD.len()];
            stream.read_exact(&mut echo)?;
            let _ = stream.shutdown(Shutdown::Write);
            Ok(RoundTrip {
                greeting: String::from_utf8_lossy(&greeting).trim_end().to_string(),
                echo: String::from_utf8_lossy(&echo).into_owned(),
                took: start.elapsed(),
            })
        };
        run().map_err(|e| format!("{:?}: {e}", e.kind()))
    }

    struct NetWindow {
        window: Option<WindowHandle>,
        /// The worker's answer comes through here; `None` once it came.
        rx: Option<Receiver<Result<RoundTrip, String>>>,
        /// How the calls were made: on a worker thread, or (no threads) here.
        how: String,
        result: Option<Result<RoundTrip, String>>,
    }

    impl NetWindow {
        fn draw(&mut self, ctx: &mut Ctx) {
            let Some(ref window) = self.window else { return };
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(window);
            port.erase_rect(&BOUNDS.to_local());
            let mut v = 18;
            let mut line = Pstr255::new();
            let mut show = |text: &str| {
                line.clear();
                let _ = line.write_str(text);
                port.move_to(10, v);
                port.draw_string(&line);
                v += 16;
            };
            let (ip, port_no) = SERVER;
            show(&format!("std::net to {}.{}.{}.{}:{port_no}, {}", ip[0], ip[1], ip[2], ip[3], self.how));
            match &self.result {
                None => show("waiting for the worker ..."),
                Some(Ok(r)) => {
                    show(&format!("greeting: {}", r.greeting));
                    show(&format!("echo: {}", r.echo));
                    show(&format!("round trip in {} ms", r.took.as_millis()));
                }
                Some(Err(e)) => show(&format!("no network: {e}")),
            }
            show("File > Quit (Command-Q) quits.");
        }

        fn invalidate(&self) {
            if let Some(ref w) = self.window {
                w.inval_rect(&BOUNDS.to_local());
            }
        }

        /// The answer is in: keep it and say so on the console.
        fn finish(&mut self, result: Result<RoundTrip, String>) {
            let ok = matches!(&result, Ok(r) if r.greeting.starts_with("hello from the host")
                && r.echo.as_bytes() == PAYLOAD);
            match &result {
                Ok(r) => println!("net_window: greeting {:?}, echo {:?}, {} ms", r.greeting, r.echo, r.took.as_millis()),
                Err(e) => println!("net_window: {e}"),
            }
            // Built at run time, for the test runner (it looks for it in RAM).
            println!("net window: {} {}", black_box("tcp round trip"), if ok { "ok" } else { "failed" });
            self.result = Some(result);
            self.invalidate();
        }
    }

    impl Application for NetWindow {
        fn new() -> Self {
            Self { window: None, rx: None, how: String::new(), result: None }
        }

        fn init(&mut self, ctx: &mut Ctx) {
            ctx.get::<MenuManager>().setup::<MenuSelection>();
            let (tx, rx) = mpsc::channel();
            match thread::Builder::new().name("net".into()).spawn(move || {
                let _ = tx.send(round_trip());
            }) {
                Ok(_) => {
                    self.how = "from a worker thread".into();
                    self.rx = Some(rx);
                }
                Err(e) => {
                    self.how = format!("here (no threads: {:?})", e.kind());
                    self.finish(round_trip());
                }
            }
            let w = ctx.get::<WindowManager>().create(&BOUNDS, p!("std::net"), true);
            if let Some(ref w) = w {
                w.show();
            }
            self.window = w;
        }

        fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
            match event {
                Event::MenuSelect(raw) => match raw.as_menu::<MenuSelection>() {
                    Some(MenuSelection::Apple(AppleMenu::About)) => {
                        println!("net_window: std::net from a worker thread");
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

        /// The main thread reads the worker's answer here (about 60 times a second).
        fn idle(&mut self, _ctx: &mut Ctx) {
            let Some(ref rx) = self.rx else { return };
            match rx.try_recv() {
                Ok(result) => {
                    self.rx = None;
                    self.finish(result);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.rx = None;
                    self.finish(Err("the worker ended without an answer".into()));
                }
            }
        }
    }

    pub fn main() {
        AppBuilder::new().standard().run::<NetWindow>();
    }
}
