//! Tasks in a window (feature `async`), against the pretend Toolbox:
//! `App::start`, `ui.spawn`, a cancel, `Shared` values, and the fake clock
//! moved by the script's `wait`. A test program of its own: the async
//! runtime is one per process, and the other scripts run on other threads.
#![cfg(all(feature = "async", not(any(target_arch = "m68k", target_arch = "powerpc"))))]

#[path = "programs/tasks.rs"]
mod tasks;

#[test]
fn tasks() {
    mac_toolbox_gui::host::check(include_str!("scripts/tasks.script"), tasks::main);
}
