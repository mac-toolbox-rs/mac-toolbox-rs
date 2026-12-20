//! Runs the facade's gui example on the development computer, against
//! mac-toolbox-gui's pretend Toolbox, as mac-toolbox-gui's own tests do:
//! `cargo test -p mac-toolbox --features gui`.
#![cfg(all(feature = "gui", not(any(target_arch = "m68k", target_arch = "powerpc"))))]

#[path = "../examples/facade_counter.rs"]
mod facade_counter;

#[test]
fn facade_counter() {
    mac_toolbox::gui::host::check(include_str!("scripts/facade_counter.script"), facade_counter::main);
}
