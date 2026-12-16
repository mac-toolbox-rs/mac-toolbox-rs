//! A check of the rule that a click on a widget skips the shows it cannot have
//! changed: every value that does depend on the clicked widget must still be shown.
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

use mac_toolbox_gui::*;

struct Pair { left: bool, right: bool }
struct Narrow { on: bool, count: i16, pair: Pair }
impl Narrow {
    fn total(&self) -> i16 { self.count * 10 + self.on as i16 }
}

#[window(id = 128, title = "Narrow", modal)]
impl Narrow {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        ui.checkbox(&mut self.on, "On");
        ui.label(self.on as i16);             // reads the check box's field
        ui.label(self.count);                 // reads another field
        ui.label(self.total());               // a call: could read anything
        ui.checkbox(&mut self.pair.left, "Left");
        ui.checkbox(&mut self.pair.right, "Right");
        ui.label(self.pair.left as i16 + self.pair.right as i16 * 2);
        ui.add_enabled(self.on && self.pair.left, Button::new("Go"));
        if ui.button("Add").clicked() { self.count += 1; }
        if ui.add(Button::new("Done").default()).clicked() { ui.close(); }
    }
}

run_dialog!(Narrow { on: false, count: 0, pair: Pair { left: false, right: false } });
