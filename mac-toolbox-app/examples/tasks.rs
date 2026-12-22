//! Async tasks in an `Application`, without std and without threads: the
//! same on a Macintosh Plus and on Mac OS 9.
//!
//! A clock task counts tenths of a second in the window. Another one checks
//! what `ctx.spawn` and `ctx.handle` promise, shows an alert (press Return)
//! while the clock goes on, writes `std-result.txt` with the File Manager's
//! asynchronous calls, and ends the program with `app.quit()`.
//!
//! Build: cargo build -p mac-toolbox-app --features async --example tasks --release
//!        --target m68k-apple-macos (CARGO_PROFILE_RELEASE_LTO=fat), or powerpc-apple-macos9

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use core::cell::Cell;
use core::fmt::Write;
use core::time::Duration;

use mac_toolbox_app::aio::time::{sleep, Instant};
use mac_toolbox_app::aio::{self, fs, yield_now};
use mac_toolbox_app::prelude::*;
use mac_toolbox_core::p;
use mac_toolbox_core::strings::Pstr255;
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::alert_rsrc;

#[alert_rsrc(
    id = 131,
    bounds = [80, 86, 190, 426],
    style = Note,
    position = AlertPositionMainScreen,
    items = [
        static_text(bounds = [10, 60, 70, 330], "The clock goes on while this alert waits. Press Return."),
    ]
)]
pub enum WaitAlert {
    #[button(bounds = [76, 250, 100, 330], text = "OK")]
    Ok,
}

const TENTH: Duration = Duration::from_millis(100);

struct Tasks {
    window: Option<WindowHandle>,
    tenths: u32,
    clock: Task<()>,
    checks: Task<()>,
    log: String,
    checked: u32,
    passed: u32,
    /// The closure posted just before `quit` has run.
    last: bool,
}

impl Tasks {
    /// A line of the window.
    fn draw(&self, line: i16, text: &str, ctx: &mut Ctx) {
        let Some(window) = &self.window else { return };
        let mut windows = ctx.get::<WindowManager>();
        let port = windows.set_port(window);
        port.erase_rect(&Rect::new(line * 16 + 4, 0, line * 16 + 20, 400));
        port.move_to(10, line * 16 + 16);
        port.draw_string(&Pstr255::from_str_lossy(text));
    }

    fn check(&mut self, ok: bool, name: &str, detail: String, ctx: &mut Ctx) {
        self.checked += 1;
        self.passed += ok as u32;
        let line = format!("{} {name}: {detail}", if ok { "PASS" } else { "FAIL" });
        self.draw(self.checked as i16, &line, ctx);
        let _ = write!(self.log, "{line}\r");
    }
}

async fn clock(app: AppHandle<Tasks>) {
    loop {
        sleep(TENTH).await;
        // While the alert is up these wait for it, so the time is counted
        // here and shown there.
        app.post(|me, ctx| {
            me.tenths += 1;
            me.draw(0, &format!("{}.{} s", me.tenths / 10, me.tenths % 10), ctx);
        });
    }
}

async fn checks(app: AppHandle<Tasks>) {
    // What is posted runs in order, and `update` answers.
    app.post(|me, _| me.log.push_str("one "));
    app.post(|me, _| me.log.push_str("two "));
    let log = app.update(|me, _| core::mem::take(&mut me.log)).await;
    app.update(move |me, ctx| me.check(log == "one two ", "order", log, ctx)).await;

    // A task that is dropped takes back what it had asked for: this one asks
    // in the pass in which it is dropped, before the application's turn.
    let (theirs, asked) = (app.clone(), Rc::new(Cell::new(false)));
    let asks = asked.clone();
    let task = app.spawn(async move {
        asks.set(true);
        theirs.update(|me, _| me.log.push_str("late")).await
    });
    yield_now().await;
    drop(task);
    let asked = asked.get();
    app.update(move |me, ctx| {
        let late = me.log.contains("late");
        me.check(asked && !late, "cancel", format!("asked {asked}, answered {late}"), ctx)
    })
    .await;

    // A task's result, awaited by another.
    let sum = app.spawn(async {
        sleep(TENTH).await;
        6 * 7
    });
    let sum = sum.await;
    app.update(move |me, ctx| me.check(sum == Ok(42), "result", format!("{sum:?}"), ctx)).await;

    // The clock's task goes on while an alert waits.
    let (before, shown) = app
        .update(|me, ctx| {
            let start = Instant::now();
            let _ = ctx.get::<DialogManager>().note::<WaitAlert>();
            (me.tenths, start.elapsed().as_millis() as u32)
        })
        .await;
    sleep(TENTH).await;
    app.update(move |me, ctx| {
        let (due, got) = (shown / 100, me.tenths - before);
        me.check(due >= 5 && got >= due / 2, "during the alert", format!("{got} tenths in {shown} ms"), ctx);
    })
    .await;

    // Save first, then quit. What was posted before still runs (at once
    // after an `update`, so both come in one pass of the loop).
    let log = app.update(|me, _| me.log.clone()).await;
    let saved = save(log).await;
    app.update(move |me, ctx| me.check(saved.is_ok(), "saved", format!("{saved:?}"), ctx)).await;
    app.post(|me, _| me.last = true);
    app.quit();
}

async fn save(log: String) -> aio::io::Result<()> {
    // The test runner's Mac OS 9 runs from a locked CD; it has this volume.
    let volume = if fs::volume_ref("std-test:").await.is_ok() { "std-test:" } else { "" };
    fs::write(&*format!("{volume}std-result.txt"), log).await?;
    fs::flush_volume(volume).await
}

impl Application for Tasks {
    fn new() -> Self {
        Tasks {
            window: None,
            tenths: 0,
            clock: Task::none(),
            checks: Task::none(),
            log: String::new(),
            checked: 0,
            passed: 0,
            last: false,
        }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        self.window = ctx.get::<WindowManager>().create(&Rect::new(60, 40, 200, 440), p!("Tasks"), true);
        if let Some(window) = &self.window {
            window.show();
        }
        self.clock = ctx.spawn(clock(ctx.handle(self)));
        self.checks = ctx.spawn(checks(ctx.handle(self)));
    }

    /// The tasks are still there; `block_on` waits for one thing more.
    fn exit(&mut self, ctx: &mut Ctx) {
        self.check(self.last, "posted, then quit", format!("{}", self.last), ctx);
        let (passed, checked) = (self.passed, self.checked);
        let _ = write!(self.log, "APP-TASKS {passed}/{checked} {}\r", if passed == checked { "PASS" } else { "FAIL" });
        let _ = aio::block_on(save(core::mem::take(&mut self.log)));
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            Event::MouseDown(click) => {
                let part = click.find_window();
                if let DefaultBehaviorResult::CloseRequested(_) = part.default_behavior(&click, &ctx.drag_bounds()) {
                    return Command::Quit;
                }
            }
            Event::KeyDown(key) if key.modifiers().command() && key.char_code() == b'q' => return Command::Quit,
            _ => {}
        }
        Command::None
    }
}

#[mac_main(with_alloc)]
fn main() {
    AppBuilder::new().standard().run::<Tasks>();
}
