//! pool_window: the application framework with async tasks and the thread
//! pool. A window draws the Mandelbrot set, computed on `aio::pool`, and
//! stays live meanwhile; a click zooms in there, which drops the drawing
//! under way and starts another.
//!
//! What to look at:
//!
//! - `render` is one `async` function: it has some rows computed at a time
//!   (`pool::map`, one closure per processor on Mac OS 9), and hands each lot
//!   to the application with `app.update(..).await`, which draws it.
//! - `self.render = ctx.spawn(..)`: the application owns the task, and a new
//!   one cancels the old, with the rows not begun.
//! - Save and Quit writes a file asynchronously and only then calls
//!   `app.quit()`; Quit does not wait.
//!
//! What a pool thread is depends on the Mac: a preemptive task on Mac OS 8.6
//! and 9 (PowerPC), a cooperative thread on a 68k with System 7, and on a
//! Macintosh Plus the main thread itself, a row per pass of the event loop.
//!
//! At the start it checks itself, a line each on the console window:
//! the picture against one computed in one closure; that the event loop kept
//! turning; a round trip through the pool; three threads at once; that a dropped closure learns of
//! it; and that tasks go on while an alert waits (press Return). Then
//! `POOL-WINDOW passed/checks PASS`. Save and Quit writes these lines to
//! `Pool Window Log`.
//!
//! Build (PowerPC): cargo build -p mac-toolbox --features std,async --example pool_window --release
//!        --target powerpc-apple-macos9
//!        (68k: --target m68k-apple-macos, CARGO_PROFILE_RELEASE_LTO=fat)
#![forbid(unsafe_code)]

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
fn main() {
    program::main()
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod program {
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use mac_toolbox::aio::time::{sleep, timeout};
    use mac_toolbox::aio::{self, fs, pool};
    use mac_toolbox::main_thread;
    use mac_toolbox::prelude::*;
    use mac_toolbox::strings::Pstr255;

    #[menu_rsrc(id = 128, title = "\x14")]
    pub enum AppleMenu {
        #[item("About pool_window")]
        About,
    }

    #[menu_rsrc(id = 129, title = "File")]
    pub enum FileMenu {
        #[item("Start Over", cmd = 'N')]
        StartOver,
        #[item("Save and Quit", cmd = 'S')]
        SaveAndQuit,
        #[item("Quit", cmd = 'Q')]
        Quit,
    }

    #[menu_bar_rsrc]
    pub enum MenuSelection {
        Apple(AppleMenu),
        File(FileMenu),
    }

    #[alert_rsrc(
        id = 131,
        bounds = [80, 76, 190, 436],
        style = Note,
        position = AlertPositionMainScreen,
        items = [
            static_text(bounds = [10, 60, 70, 350], "The tasks go on while this alert waits. Press Return."),
        ]
    )]
    pub enum WaitAlert {
        #[button(bounds = [76, 270, 100, 350], text = "OK")]
        Ok,
    }

    /// Fits a Macintosh Plus (512 by 342), above the console window.
    const BOUNDS: Rect = Rect::new(44, 8, 236, 264);
    const WIDTH: i16 = 256;
    const HEIGHT: i16 = 168;
    /// What part of the plane the window shows: fixed point, 12 bits of
    /// fraction (a 68000 has no floating point).
    #[derive(Clone, Copy)]
    struct View {
        left: i32,
        top: i32,
        step: i32,
    }

    const WHOLE: View = View { left: -9000, top: -48 * 84, step: 48 };

    /// The black runs of some rows: `(row, from, to)`.
    type Runs = Vec<(i16, i16, i16)>;

    fn black(view: View, h: i16, v: i16) -> bool {
        let (cx, cy) = (view.left + h as i32 * view.step, view.top + v as i32 * view.step);
        let (mut x, mut y, mut n) = (0i32, 0i32, 0u32);
        while n < 64 {
            let (xx, yy) = (x * x >> 12, y * y >> 12);
            if xx + yy > 4 << 12 {
                break;
            }
            y = (x * y >> 11) + cy;
            x = xx - yy + cx;
            n += 1;
        }
        n == 64 || n & 1 == 1
    }

    fn rows(view: View, from: i16, to: i16) -> Runs {
        let mut runs = Runs::new();
        for v in from..to {
            let mut start = None;
            for h in 0..=WIDTH {
                match (h < WIDTH && black(view, h, v), start) {
                    (true, None) => start = Some(h),
                    (false, Some(s)) => {
                        runs.push((v, s, h));
                        start = None;
                    }
                    _ => {}
                }
            }
        }
        runs
    }

    /// Computes `view` on the pool and shows it as it comes.
    async fn render(app: AppHandle<PoolWindow>, view: View) {
        app.update(|me, ctx| me.clear(ctx)).await;
        // A row is an item (between two items a cooperative thread lets the
        // window have its turn), and some rows for each processor are a lot.
        let lot = 8 * pool::threads().max(1);
        for from in (0..HEIGHT).step_by(lot) {
            let to = HEIGHT.min(from + lot as i16);
            let done = pool::map(from..to, move |v| rows(view, v, v + 1)).await;
            app.update(move |me, ctx| me.show(done.concat(), ctx)).await;
        }
    }

    struct PoolWindow {
        window: Option<WindowHandle>,
        view: View,
        picture: Runs,
        render: Task<()>,
        /// The checks, the ticker they watch, and a save.
        checks: Task<()>,
        ticker: Task<()>,
        save: Task<()>,
        ticks: u32,
        log: String,
        checked: u32,
        passed: u32,
        last_idle: Option<Instant>,
        idles: u32,
        longest_pause: Duration,
    }

    impl PoolWindow {
        fn start(&mut self, view: View, ctx: &mut Ctx) {
            self.view = view;
            self.render = ctx.spawn(render(ctx.handle(self), view));
        }

        fn clear(&mut self, ctx: &mut Ctx) {
            self.picture.clear();
            if let Some(w) = &self.window {
                ctx.get::<WindowManager>().set_port(w).erase_rect(&BOUNDS.to_local());
            }
        }

        fn show(&mut self, runs: Runs, ctx: &mut Ctx) {
            self.draw(&runs, ctx);
            self.picture.extend(runs);
        }

        fn draw(&self, runs: &Runs, ctx: &mut Ctx) {
            let Some(w) = &self.window else { return };
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(w);
            for &(v, from, to) in runs {
                port.move_to(from, v);
                port.line_to(to - 1, v);
            }
            port.move_to(6, HEIGHT + 16);
            port.draw_string(&Pstr255::from_str_lossy("Click to zoom in there"));
        }

        fn line(&mut self, text: &str) {
            println!("{text}");
            self.log.push_str(text);
            self.log.push('\r');
        }

        fn check(&mut self, ok: bool, name: &str, detail: String) {
            self.checked += 1;
            self.passed += ok as u32;
            self.line(&format!("{} {name}: {detail}", if ok { "PASS" } else { "FAIL" }));
        }

        fn menu(&mut self, sel: MenuSelection, ctx: &mut Ctx) -> Command {
            match sel {
                MenuSelection::Apple(AppleMenu::About) => {
                    println!("pool_window: async tasks and the thread pool in an Application");
                }
                MenuSelection::File(FileMenu::StartOver) => self.start(WHOLE, ctx),
                MenuSelection::File(FileMenu::SaveAndQuit) => {
                    let app = ctx.handle(self);
                    let log = self.log.clone();
                    self.save = ctx.spawn(async move {
                        match write_log(log).await {
                            Ok(()) => app.quit(),
                            Err(e) => app.post(move |me, _| me.line(&format!("not saved: {e:?}"))),
                        }
                    });
                }
                MenuSelection::File(FileMenu::Quit) => return Command::Quit,
            }
            Command::None
        }
    }

    async fn write_log(log: String) -> aio::io::Result<()> {
        // The test runner's Mac OS 9 runs from a locked CD; it has this volume.
        let volume = if fs::volume_ref("std-test:").await.is_ok() { "std-test:" } else { "" };
        fs::write(&*format!("{volume}Pool Window Log"), log).await?;
        fs::flush_volume(volume).await
    }

    /// The checks, as one task beside the others.
    async fn checks(app: AppHandle<PoolWindow>) {
        let threads = pool::threads();
        app.update(move |me, _| {
            me.line(&format!("pool_window: {threads} at once, {:?} threads running", main_thread::threads_running()))
        })
        .await;

        // The first picture, with the window live.
        let start = Instant::now();
        app.update(|me, ctx| {
            me.last_idle = None;
            me.idles = 0;
            me.longest_pause = Duration::ZERO;
            me.start(WHOLE, ctx)
        })
        .await;
        while app.update(|me, _| me.render.running()).await {
            sleep(Duration::from_millis(20)).await;
        }
        let took = start.elapsed().as_millis();
        let (idles, pause) = app.update(|me, _| (me.idles, me.longest_pause.as_millis())).await;
        // The same in one closure, to compare. (Without threads this one
        // does hold the window: it is no `map`.)
        let whole = pool::run_with(|job| {
            let mut all = Runs::new();
            for v in 0..HEIGHT {
                if job.cancelled() {
                    break;
                }
                all.extend(rows(WHOLE, v, v + 1));
            }
            (all, main_thread::is_current())
        });
        let (whole, on_main) = whole.await;
        app.update(move |me, _| {
            let same = me.picture == whole;
            me.check(same && !whole.is_empty(), "picture", format!("{} runs in {took} ms", me.picture.len()));
            me.check(on_main == (threads == 0), "off the main thread", format!("{}", !on_main));
            // (On a Macintosh Plus a row takes up to 23 s, the picture 17 minutes.)
            me.check(idles > 5 && (pause < 1000 || pause < took / 10), "window live", format!("idle ran {idles} times, longest pause {pause} ms"));
        })
        .await;

        // Round trips, one after another.
        let start = Instant::now();
        let mut sum = 0;
        for i in 0..100u32 {
            sum += pool::run(move || i).await;
        }
        let each = start.elapsed().as_micros() / 100;
        app.update(move |me, _| me.check(sum == 4950, "round trips", format!("{each} us each"))).await;

        // Three threads against one, whatever the Mac has: the same rows, in
        // the same order. (Faster only with several processors.)
        let time = |n: usize| async move {
            pool::set_threads(n);
            let start = Instant::now();
            let got = pool::map(72..96, |v| rows(WHOLE, v, v + 1)).await;
            pool::set_threads(0);
            (got, start.elapsed().as_micros())
        };
        let (one, one_us) = time(1).await;
        let (three, three_us) = time(3).await;
        app.update(move |me, _| me.check(one == three, "three at once", format!("{three_us} us, one: {one_us} us"))).await;

        // A closure nobody waits for ends. (Without threads it would have
        // the main thread, and nobody to stop it.)
        if threads > 0 {
            let ended = Arc::new(AtomicBool::new(false));
            let theirs = ended.clone();
            let forever = pool::run_with(move |job| {
                while !job.cancelled() {}
                theirs.store(true, Relaxed);
            });
            let gave_up = timeout(Duration::from_millis(300), forever).await.is_err();
            sleep(Duration::from_millis(300)).await;
            let ended = ended.load(Relaxed);
            app.update(move |me, _| me.check(gave_up && ended, "cancelled", format!("timeout {gave_up}, ended {ended}")))
                .await;
        }

        // Tasks (the ticker, each tick through the pool) while an alert waits.
        sleep(Duration::from_millis(200)).await;
        let (before, shown) = app
            .update(|me, ctx| {
                println!("pool_window: alert up");
                let (before, start) = (me.ticks, Instant::now());
                let _ = ctx.get::<DialogManager>().note::<WaitAlert>();
                (before, start.elapsed())
            })
            .await;
        // What the ticker queued for the application meanwhile runs now.
        sleep(Duration::from_millis(50)).await;
        app.update(move |me, _| {
            let ticks = me.ticks - before;
            let due = shown.as_millis() as u32 / 100;
            me.check(due >= 5 && ticks >= due / 2, "during the alert", format!("{ticks} ticks of 100 ms in {} ms", shown.as_millis()));
            let (passed, checked) = (me.passed, me.checked);
            me.line(&format!("POOL-WINDOW {passed}/{checked} {}", if passed == checked { "PASS" } else { "FAIL" }));
        })
        .await;
    }

    /// Ten times a second a closure on the pool, then the application.
    async fn ticker(app: AppHandle<PoolWindow>) {
        loop {
            sleep(Duration::from_millis(100)).await;
            let one = pool::run(|| 1).await;
            app.post(move |me, _| me.ticks += one);
        }
    }

    impl Application for PoolWindow {
        fn new() -> Self {
            Self {
                window: None,
                view: WHOLE,
                picture: Runs::new(),
                render: Task::none(),
                checks: Task::none(),
                ticker: Task::none(),
                save: Task::none(),
                ticks: 0,
                log: String::new(),
                checked: 0,
                passed: 0,
                last_idle: None,
                idles: 0,
                longest_pause: Duration::ZERO,
            }
        }

        fn init(&mut self, ctx: &mut Ctx) {
            ctx.get::<MenuManager>().setup::<MenuSelection>();
            let w = ctx.get::<WindowManager>().create(&BOUNDS, p!("Pool"), true);
            if let Some(w) = &w {
                w.show();
            }
            self.window = w;
            self.ticker = ctx.spawn(ticker(ctx.handle(self)));
            self.checks = ctx.spawn(checks(ctx.handle(self)));
        }

        fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
            match event {
                Event::MenuSelect(raw) => {
                    if let Some(sel) = raw.as_menu::<MenuSelection>() {
                        return self.menu(sel, ctx);
                    }
                }
                Event::Update(id) if self.window.as_ref().map(|w| w.id()) == Some(id) => {
                    self.draw(&self.picture, ctx);
                }
                Event::MouseDown(e) => {
                    let part = e.find_window();
                    if let (WindowPart::Content(id), Some(w)) = (&part, &self.window) {
                        if *id == w.id() {
                            // In the window's coordinates, wherever it was dragged to.
                            let _ = ctx.get::<WindowManager>().set_port(w);
                            let at = e.location().to_local();
                            let (h, v) = (at.h() as i32, at.v() as i32);
                            let old = self.view;
                            let step = (old.step / 2).max(1);
                            let view = View {
                                left: old.left + h * old.step - WIDTH as i32 / 2 * step,
                                top: old.top + v * old.step - HEIGHT as i32 / 2 * step,
                                step,
                            };
                            self.start(view, ctx);
                            return Command::None;
                        }
                    }
                    if let DefaultBehaviorResult::CloseRequested(_) = part.default_behavior(&e, &ctx.drag_bounds()) {
                        return Command::Quit;
                    }
                }
                _ => {}
            }
            Command::None
        }

        fn idle(&mut self, _ctx: &mut Ctx) {
            let now = Instant::now();
            if let Some(last) = self.last_idle.replace(now) {
                self.longest_pause = self.longest_pause.max(now - last);
            }
            self.idles += 1;
        }
    }

    pub fn main() {
        AppBuilder::new().standard().run::<PoolWindow>();
    }
}
