//! dialog_keys: a dialog whose buttons have keys (no std, no `unsafe`).
//!
//! `DialogBox::wait_for_item_or_key` gives the default button for Return and
//! the cancel button for Escape. The dialog has a text field, which an
//! Escape that nobody handled would be typed into, so its text is compared
//! at the end. Then the default button is dimmed: its key does nothing.
//!
//! Needs someone at the keyboard: press Return and Escape now and then until
//! the dialog goes away. The checks go to the window and to the file
//! "Dialog Keys Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::dialogs::DialogBox;
use mac_toolbox_core::p;
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::{modal_dialog_rsrc, ResourceId};

const OK: i16 = 1;
const CANCEL: i16 = 2;
const NAME: i16 = 4;

#[modal_dialog_rsrc(
    id = 301,
    bounds = [60, 100, 170, 400],
    title = "",
    items = [
        static_text(bounds = [10, 10, 26, 290], "Press Return, then Escape."),
        edit_text(bounds = [36, 12, 52, 288], "initial"),
    ]
)]
enum KeysDialog {
    #[button(bounds = [76, 210, 96, 286], text = "OK")]
    Ok,
    #[button(bounds = [76, 120, 96, 196], text = "Cancel")]
    Cancel,
}

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Dialog Keys"), p!("Dialog Keys Result"));

    match DialogBox::from_resource(ResourceId::new(301)) {
        Some(dialog) => run(&dialog, &mut report),
        None => report.check(false, "dialog", format_args!("not made")),
    }
    let _ = report.finish();
    early_report::pause(60);
}

fn run(dialog: &DialogBox, report: &mut Report) {
    let button = dialog.item_control(OK);
    report.check(
        button.is_some() && dialog.item_control(CANCEL).is_some() && dialog.item_control(NAME).is_none(),
        "item_control",
        format_args!("the buttons have one, the text field has none"),
    );
    dialog.select_item_text(NAME);
    if let Some(button) = button {
        report.check(button.set_title(p!("Save")), "set_title", format_args!("OK is Save now"));
    }

    // Both keys, in whichever order they come.
    let (mut ok, mut cancel, mut others) = (0, 0, 0);
    while ok == 0 || cancel == 0 {
        match dialog.wait_for_item_or_key(OK, Some(CANCEL)) {
            OK => ok += 1,
            CANCEL => cancel += 1,
            _ => others += 1,
        }
    }
    report.check(others == 0, "keys", format_args!("Return {} Escape {} other items {}", ok, cancel, others));

    // The default button dimmed: only Escape ends the wait now, though
    // Return is pressed as well.
    if let Some(button) = button {
        button.disable();
        let flashed = button.flash();
        let hits = [(); 2].map(|()| dialog.wait_for_item_or_key(OK, Some(CANCEL)));
        report.check(!flashed && hits == [CANCEL; 2], "dimmed", format_args!("items {} {}", hits[0], hits[1]));
    }

    let text = dialog.item_text(NAME);
    report.check(text.as_bytes() == b"initial", "text field", format_args!("{} characters, none typed", text.len()));
}
