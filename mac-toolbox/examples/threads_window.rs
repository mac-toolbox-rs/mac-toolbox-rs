//! threads_window: worker threads and a window that stays live, with plain std.
//!
//! Two `std::thread` workers run beside the event loop:
//!
//! - the **spinner** counts in a tight loop and never yields, never sleeps and
//!   never waits (it stops after 12 seconds, or when the program quits);
//! - the **computer** finds primes in batches and sends each batch's result
//!   to the window through a plain `std::sync::mpsc` channel. For the second
//!   half of the batches it also calls `main_thread::wake()` after sending,
//!   which is optional.
//!
//! The application keeps the channel's `Receiver` and empties it in
//! `Application::idle`, which the framework's loop calls about 60 times a
//! second (and at once after a `wake`). The window shows each result and how
//! long it took from the worker's `send` to the window having drawn it, with
//! and without the wake. Neither worker touches the Toolbox: a window, a
//! handle or the app's context cannot even be moved into a thread (the
//! compiler refuses), and a Toolbox function called from one panics.
//!
//! What happens where:
//!
//! - **Mac OS 8.6 and 9 on a PowerPC**: the workers are preemptive tasks. The
//!   spinner takes a processor's worth of time, yet the window, the menus and
//!   the computer's results go on as if it were not there.
//! - **68k, and PowerPC without Multiprocessing Services**: the threads are
//!   cooperative and run only when the main thread lets them. The spinner,
//!   which never yields, holds the Mac until it stops after 12 seconds (no
//!   event is handled meanwhile); then the results come as above.
//! - **No Thread Manager (a Macintosh Plus with System 6 or earlier)**:
//!   `std::thread::Builder::spawn` fails, the window says so and the program
//!   goes on.
//!
//! When every result has been drawn the program prints
//! `threads window: N results drawn` and the latencies to the console window.
//!
//! Build (PowerPC): cargo build -p mac-toolbox --features std --example threads_window --release
//!        --target powerpc-unknown-macos9 -Zbuild-std=std,panic_abort
//!        (68k: --target m68k-unknown-macosclassic, CARGO_PROFILE_RELEASE_LTO=fat)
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
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
    use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    use mac_toolbox::main_thread;
    use mac_toolbox::prelude::*;
    use mac_toolbox::strings::Pstr255;

    #[menu_rsrc(id = 128, title = "\x14")]
    pub enum AppleMenu {
        #[item("About threads_window")]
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
    const BOUNDS: Rect = Rect::new(44, 8, 236, 504);
    /// How many results the computer sends; it wakes the loop for the second half.
    const BATCHES: u32 = 40;
    /// How long the spinner spins at most.
    const SPIN: Duration = Duration::from_secs(12);

    /// One batch's result, as the computer sends it: plain data.
    struct Found {
        batch: u32,
        primes: u32,
        largest: u64,
        /// When the computer sent it.
        sent: Instant,
        /// Whether the computer called `main_thread::wake()` after sending.
        woke: bool,
    }

    /// The spinner: counts and never yields (see the module).
    fn spinner(stop: Arc<AtomicBool>, spins: Arc<AtomicU32>) {
        let start = Instant::now();
        let mut n: u64 = 0;
        loop {
            n = black_box(n + 1);
            if n & 0xFFFF == 0 {
                // Every 65536 turns: publish, and look at the clock and the flag.
                spins.store((n >> 16) as u32, Relaxed);
                if stop.load(Relaxed) || start.elapsed() >= SPIN {
                    return;
                }
            }
        }
    }

    fn is_prime(n: u64) -> bool {
        n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
    }

    /// The computer: 40 batches of 50 primes each, one about every 137 ms
    /// (out of step with the 60 Hz tick, so the results come at every point
    /// of the loop's sleep).
    fn computer(tx: Sender<Found>) {
        let mut candidate = 1u64;
        let mut primes = 0;
        for batch in 1..=BATCHES {
            for _ in 0..50 {
                candidate += 1;
                while !is_prime(candidate) {
                    candidate += 1;
                }
                primes += 1;
            }
            let woke = batch > BATCHES / 2;
            let found = Found { batch, primes, largest: candidate, sent: Instant::now(), woke };
            if tx.send(found).is_err() {
                return; // the program is quitting
            }
            if woke {
                main_thread::wake();
            }
            thread::sleep(Duration::from_millis(137));
        }
    }

    /// Latencies in microseconds: how many, the mean and the largest.
    #[derive(Default)]
    struct Stats {
        n: u32,
        sum: u64,
        max: u64,
    }

    impl Stats {
        fn add(&mut self, us: u64) {
            self.n += 1;
            self.sum += us;
            self.max = self.max.max(us);
        }
        fn text(&self) -> String {
            if self.n == 0 {
                return "-".into();
            }
            format!("{} results, mean {:.1} ms, max {:.1} ms", self.n, self.sum as f64 / self.n as f64 / 1000.0, self.max as f64 / 1000.0)
        }
    }

    struct ThreadsWindow {
        window: Option<WindowHandle>,
        /// The computer's results; `None` with no threads, or once it is done.
        rx: Option<Receiver<Found>>,
        /// Why there are no threads, if there are none.
        no_threads: Option<String>,
        stop: Arc<AtomicBool>,
        spins: Arc<AtomicU32>,
        started: Instant,
        last: Option<Found>,
        /// Results read but not drawn yet: when they were sent, and whether with a wake.
        undrawn: Vec<(Instant, bool)>,
        plain: Stats,
        woken: Stats,
        idle_calls: u32,
        /// When `idle` last ran, and the longest time between two of its runs.
        last_idle: Option<Instant>,
        longest_pause: Duration,
        shown_secs: u64,
        done: Option<String>,
    }

    impl ThreadsWindow {
        fn invalidate(&self) {
            if let Some(ref w) = self.window {
                w.inval_rect(&BOUNDS.to_local());
            }
        }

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
            let secs = self.started.elapsed().as_secs();
            show(&format!("up {secs} s; the event loop has called idle {} times", self.idle_calls));
            show(&format!("longest time between two idle calls: {} ms", self.longest_pause.as_millis()));
            if let Some(why) = &self.no_threads {
                show(&format!("no threads on this Mac: {why}"));
            } else {
                let spins = self.spins.load(Relaxed);
                show(&format!("spinner: {} x 65536 turns, never yielding", spins));
                show(&match &self.last {
                    None => "computer: working ...".to_string(),
                    Some(f) => format!("computer: batch {}/{}: {} primes, the largest {}", f.batch, BATCHES, f.primes, f.largest),
                });
                show("send -> drawn, no wake:");
                show(&format!("    {}", self.plain.text()));
                show("send -> drawn, with main_thread::wake():");
                show(&format!("    {}", self.woken.text()));
            }
            if let Some(done) = &self.done {
                show(done);
            }
            show("File > Quit (Command-Q) quits.");
            // Every result read before this drawing is now on the screen.
            for (sent, woke) in self.undrawn.drain(..) {
                let us = sent.elapsed().as_micros() as u64;
                if woke { self.woken.add(us) } else { self.plain.add(us) }
            }
        }

        /// Read what the computer sent; true if anything came.
        fn read_results(&mut self) -> bool {
            let Some(ref rx) = self.rx else { return false };
            let mut any = false;
            loop {
                match rx.try_recv() {
                    Ok(found) => {
                        self.undrawn.push((found.sent, found.woke));
                        self.last = Some(found);
                        any = true;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.rx = None;
                        break;
                    }
                }
            }
            any
        }

        /// Once every result has been drawn: the summary, on the console too.
        fn maybe_finish(&mut self) {
            if self.done.is_some() {
                return;
            }
            let drawn = self.plain.n + self.woken.n;
            if self.no_threads.is_none() && drawn < BATCHES {
                return;
            }
            let done = if self.no_threads.is_some() {
                format!("threads window: no {}", black_box("threads"))
            } else {
                format!("threads window: {} results drawn", black_box(drawn))
            };
            println!("{done}");
            if self.no_threads.is_none() {
                println!("  no wake:   {}", self.plain.text());
                println!("  with wake: {}", self.woken.text());
                println!(
                    "  idle calls {} in {} ms, the longest pause {} ms",
                    self.idle_calls,
                    self.started.elapsed().as_millis(),
                    self.longest_pause.as_millis()
                );
            }
            self.done = Some(done);
            self.invalidate();
        }

        fn menu(&mut self, sel: MenuSelection) -> Command {
            match sel {
                MenuSelection::Apple(AppleMenu::About) => {
                    println!("threads_window: std threads beside the event loop");
                    Command::None
                }
                MenuSelection::File(FileMenu::Quit) => Command::Quit,
            }
        }
    }

    impl Application for ThreadsWindow {
        fn new() -> Self {
            Self {
                window: None,
                rx: None,
                no_threads: None,
                stop: Arc::new(AtomicBool::new(false)),
                spins: Arc::new(AtomicU32::new(0)),
                started: Instant::now(),
                last: None,
                undrawn: Vec::new(),
                plain: Stats::default(),
                woken: Stats::default(),
                idle_calls: 0,
                last_idle: None,
                longest_pause: Duration::ZERO,
                shown_secs: 0,
                done: None,
            }
        }

        fn init(&mut self, ctx: &mut Ctx) {
            ctx.get::<MenuManager>().setup::<MenuSelection>();
            let w = ctx.get::<WindowManager>().create(&BOUNDS, p!("Threads"), true);
            if let Some(ref w) = w {
                w.show();
            }
            self.window = w;

            let (stop, spins) = (self.stop.clone(), self.spins.clone());
            let spinner = thread::Builder::new().name("spinner".into()).spawn(move || spinner(stop, spins));
            let (tx, rx) = mpsc::channel();
            let computer = thread::Builder::new().name("computer".into()).spawn(move || computer(tx));
            // From here on, the event loop's pauses count.
            self.last_idle = Some(Instant::now());
            match (spinner, computer) {
                (Ok(_), Ok(_)) => {
                    // The C library's count, which the event loop's sleep follows.
                    println!("threads_window: threads running: {:?}", main_thread::threads_running());
                    self.rx = Some(rx);
                }
                (Err(e), _) | (_, Err(e)) => {
                    println!("threads_window: no threads ({:?})", e.kind());
                    self.no_threads = Some(format!("{:?}", e.kind()));
                    self.maybe_finish();
                }
            }
        }

        fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
            match event {
                Event::MenuSelect(raw) => raw.as_menu::<MenuSelection>().map_or(Command::None, |s| self.menu(s)),
                Event::KeyDown(key) if key.modifiers().command() && matches!(key.char_code(), b'q' | b'Q') => {
                    Command::Quit
                }
                Event::Update(id) if self.window.as_ref().map(|w| w.id()) == Some(id) => {
                    self.draw(ctx);
                    self.maybe_finish();
                    Command::None
                }
                Event::MouseDown(e) => {
                    let _ = e.find_window().default_behavior(&e, &ctx.drag_bounds());
                    Command::None
                }
                _ => Command::None,
            }
        }

        fn idle(&mut self, _ctx: &mut Ctx) {
            self.idle_calls += 1;
            let now = Instant::now();
            if let Some(last) = self.last_idle {
                self.longest_pause = self.longest_pause.max(now - last);
            }
            self.last_idle = Some(now);
            let secs = self.started.elapsed().as_secs();
            if self.read_results() || secs != self.shown_secs {
                self.shown_secs = secs;
                self.invalidate();
            }
        }

        fn exit(&mut self, _ctx: &mut Ctx) {
            self.stop.store(true, Relaxed);
        }
    }

    pub fn main() {
        AppBuilder::new().standard().run::<ThreadsWindow>();
    }
}
