// expect: ok
// A ControlHandle may outlive close_window (which disposes of the window's
// controls): its methods check that the control is still in an open window's
// control list and do nothing once it is gone (lock review 2026-12-19, finding 4).
use mac_toolbox::controls::ControlHandle;
use mac_toolbox::windows::{close_window, WindowHandle};
fn f(w: WindowHandle, c: ControlHandle) -> i16 { close_window(w); c.value() }
fn main() {}
