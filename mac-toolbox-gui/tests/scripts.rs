//! Runs the examples on the development computer, against the pretend Toolbox
//! (`mac_toolbox_gui::host`). Each script acts as the user and checks what the
//! window shows and which Toolbox calls each action took.
#![cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]

#[path = "../examples/counter.rs"]
mod counter;
#[path = "../examples/dialog_sample.rs"]
mod dialog_sample;
#[path = "../examples/salt_road.rs"]
mod salt_road;
/// Not an example: a dialog that only tests which items an event looks at.
#[path = "programs/narrow.rs"]
mod narrow;

#[test]
fn dialog_sample() {
    mac_toolbox_gui::host::check(include_str!("scripts/dialog_sample.script"), dialog_sample::main);
}

#[test]
fn counter() {
    mac_toolbox_gui::host::check(include_str!("scripts/counter.script"), counter::main);
}

#[test]
fn salt_road() {
    mac_toolbox_gui::host::check(include_str!("scripts/salt_road.script"), salt_road::main);
}

#[test]
fn narrow() {
    mac_toolbox_gui::host::check(include_str!("scripts/narrow.script"), narrow::main);
}

