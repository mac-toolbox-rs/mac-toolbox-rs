//! mac-toolbox-core alone with std (feature `std`): no mac-toolbox-app, an
//! event loop of the program's own.
//!
//! It prints before it starts the Toolbox, so the console window starts
//! QuickDraw, the Font Manager and the Window Manager first; `init::init_all`
//! and `windows::init_windows` then start each manager once only. A
//! `std::thread` counts while the loop waits for events (the loop calls
//! `events::yield_to_threads` and lets `console::update` redraw the console
//! window), and the window shows the count. The program quits by itself
//! after about 40 seconds (or at Command-Q), through `std::process::exit` (the C library's `exit`),
//! after `console::mark_seen` so that the console window does not wait for a key.
//! On a Mac without the Thread Manager it says so and still quits.
//!
//! Build: cargo build -p mac-toolbox-core --features std --example std_core --release
//!        --target powerpc-apple-macos9 -Zbuild-std=std,panic_abort
#![forbid(unsafe_code)]

use std::fmt::Write as _;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use mac_toolbox_core::events::{event_mask, wait_next_event, yield_to_threads, Event, EventRecord};
use mac_toolbox_core::quickdraw::{set_port, QuickDraw, Rect};
use mac_toolbox_core::strings::Pstr255;
use mac_toolbox_core::windows::{init_windows, new_color_window};
use mac_toolbox_core::{console, init, p};

fn main() {
    // The console window opens here, before the program starts the Toolbox.
    println!("std_core: before init_all");
    init::init_all();
    init_windows(); // a second time on purpose: it does nothing now
    let screen = QuickDraw::new().screen_bounds();
    let bounds = Rect::new(60, 20, 140, screen.right().min(420) - 20);
    let window = new_color_window(&bounds, p!("std core"), false).expect("a window");
    window.show();

    let (tx, rx) = channel();
    let threads = match std::thread::Builder::new().spawn(move || {
        for n in 1u32.. {
            if tx.send(n).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }) {
        Ok(_) => true,
        Err(e) => {
            println!("std_core: no thread ({:?})", e.kind());
            false
        }
    };
    let started = Instant::now();
    let mut counted = 0u32;
    let mut said = false;
    let mut line = Pstr255::new();
    let mut draw = |counted: u32| {
        let port = set_port(&window);
        port.erase_rect(&bounds.to_local());
        line.clear();
        let _ = write!(line, "Counted by a thread: {counted}");
        port.move_to(10, 20);
        port.draw_string(&line);
        line.clear();
        let _ = write!(line, "Up {} s; quits at 40 s", started.elapsed().as_secs());
        port.move_to(10, 40);
        port.draw_string(&line);
    };

    let mut event = EventRecord::new();
    let mut shown_secs = 0;
    let mut quit = false;
    while !quit && started.elapsed() < Duration::from_secs(40) {
        yield_to_threads();
        wait_next_event(event_mask::EVERY_EVENT, &mut event, 1);
        let secs = started.elapsed().as_secs();
        let mut changed = secs != shown_secs;
        shown_secs = secs;
        while let Ok(n) = rx.try_recv() {
            counted = n;
            changed = true;
        }
        if !said && (counted >= 5 || (!threads && started.elapsed() > Duration::from_secs(2))) {
            said = true;
            let what = if threads { "thread ok" } else { "no thread" };
            println!("std-core loop: {}", std::hint::black_box(what));
        }
        match event.parse() {
            Event::Update(id) => {
                id.begin_update();
                if !console::update(id) {
                    draw(counted);
                }
                id.end_update();
            }
            Event::Null if changed => draw(counted),
            // Command-Q quits at once (a test runner presses it).
            Event::KeyDown(key) if key.modifiers().command() && key.char_code() == b'q' => quit = true,
            _ => {}
        }
    }
    println!("std_core: quitting");
    // The console window waits for a key at the end when text was printed
    // after the last event (so that it can be read): `mark_seen` says not to.
    console::mark_seen();
    std::process::exit(0)
}
