//! A counter: the smallest application. One window with a number, buttons, a
//! check box and a slider, and a menu bar with the Apple menu and File > Quit.
//!
//! Build: just build-gui-example counter   (PowerPC)
//!        just build-gui-example-68k counter
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

use mac_toolbox_gui::*;

struct Sound { volume: i16, loud: bool }
struct Counter { clicks: u32, sound: Sound }

#[window(id = 128, title = "Counter")]
impl Counter {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        ui.horizontal(|ui| {
            ui.label("Clicks so far:");
            ui.label(self.clicks);
        });
        if ui.button("Click Me").clicked() {
            self.clicks += 1;
        }
        ui.checkbox(&mut self.sound.loud, "Loud");
        ui.horizontal(|ui| {
            if ui.add(Button::new("OK").default()).clicked() {
                ui.quit();
            }
            if ui.button("Cancel").clicked() {
                self.clicks = 0;
            }
        });
        ui.add(Slider::new(&mut self.sound.volume, 0..=100));
    }
}

impl App for Counter {
    fn new() -> Self {
        Counter { clicks: 0, sound: Sound { volume: 0, loud: false } }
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
