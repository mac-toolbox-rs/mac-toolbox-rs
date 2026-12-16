//! The Retro68 "Dialog" sample (Samples/Dialog/dialog.c), written with mac-toolbox-gui.
//!
//! The same program: a modal dialog with a line of text, a text field, a check
//! box, two radio buttons and a Quit button with the default button's outline.
//! It is the program the crate is measured with: see the README.
//!
//! Build: just build-gui-example dialog_sample   (PowerPC)
//!        just build-gui-example-68k dialog_sample
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

use mac_toolbox_gui::*;

#[derive(Clone, Copy, PartialEq)]
enum Radio { One, Two }

struct Sample {
    text: Str<31>,
    check: bool,
    radio: Radio,
}

#[window(id = 128, at = (100, 50), modal)]
impl Sample {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        ui.add_sized([300, 20], Label::new("Static Text Item"));
        ui.add_sized([300, 16], TextEdit::singleline(&mut self.text));
        ui.checkbox(&mut self.check, "Check Box");
        ui.radio_value(&mut self.radio, Radio::One, "Radio 1");
        ui.radio_value(&mut self.radio, Radio::Two, "Radio 2");
        if ui.add(Button::new("Quit").default()).clicked() {
            ui.close();
        }
    }
}

run_dialog!(Sample { text: Str::from_str("Edit Text Item"), check: false, radio: Radio::One });
