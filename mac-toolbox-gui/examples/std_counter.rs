//! The counter of `counter.rs` with std (feature `std`): a `std::thread`
//! counts, and the window shows its count, taken from a `std::sync::mpsc`
//! channel ten times a second. `println!` goes to the console window. On a
//! Mac without the Thread Manager the window counts nothing and says so on
//! the console.
//!
//! Build: cargo build -p mac-toolbox-gui --features std --example std_counter --release
//!        --target powerpc-unknown-macos9 -Zbuild-std=std,panic_abort
#![forbid(unsafe_code)]

use mac_toolbox_gui::*;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

struct Counter { clicks: u32, counted: u32, rx: Option<Receiver<u32>>, said: bool }

#[window(id = 128, title = "std Counter")]
impl Counter {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        if ui.every(6) {
            if let Some(rx) = &self.rx {
                while let Ok(n) = rx.try_recv() {
                    self.counted = n;
                }
            }
            if self.counted >= 5 && !self.said {
                self.said = true;
                println!("std-gui counter: {}", std::hint::black_box("thread ok"));
            }
        }
        ui.horizontal(|ui| {
            ui.label("Counted by a thread:");
            ui.label(self.counted);
        });
        ui.horizontal(|ui| {
            ui.label("Clicks:");
            ui.label(self.clicks);
        });
        if ui.button("Click Me").clicked() {
            self.clicks += 1;
        }
    }
}

/// Start the counting thread; its counts come through the channel.
fn start_counting() -> std::io::Result<Receiver<u32>> {
    // A/UX has no threads (std's spawn would give `Unsupported`), and in a
    // Toolbox program there `std::sync::mpsc` takes a bus error: neither is
    // used there.
    if cfg!(target_os = "aux") {
        return Err(std::io::ErrorKind::Unsupported.into());
    }
    let (tx, rx) = channel();
    std::thread::Builder::new().spawn(move || {
        for n in 1.. {
            if tx.send(n).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    })?;
    Ok(rx)
}

impl App for Counter {
    fn new() -> Self {
        let rx = start_counting();
        if let Err(e) = &rx {
            println!("std-gui counter: no thread ({:?})", e.kind());
        }
        Counter { clicks: 0, counted: 0, rx: rx.ok(), said: false }
    }

    #[menu_bar]
    fn menus(&mut self, ui: &mut Menus<Self>) {
        ui.apple_menu(|ui| {});
        ui.menu_button("File", |ui| {
            if ui.add(Button::new("Quit").shortcut('Q')).clicked() {
                ui.quit();
            }
        });
    }
}

run_app!(Counter);
