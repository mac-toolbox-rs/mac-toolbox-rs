// expect: ok
// A WindowId (Copy) may outlive close_window: its methods check the window
// list and do nothing once the window is closed (lock review, finding 4).
use mac_toolbox::windows::{close_window, WindowHandle};
fn f(w: WindowHandle) { let id = w.id(); close_window(w); id.show(); }
fn main() {}
