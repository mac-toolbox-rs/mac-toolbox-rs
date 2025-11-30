//! Minimal window test - verify MacApp with static QDGlobals works.
//!
//! This example uses MacApp (which now uses internal static QDGlobals)
//! to verify the basic window creation works correctly.

#![no_std]
#![no_main]

use mac_toolbox::app::MacApp;
use mac_toolbox::events::button;
use mac_toolbox::p;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Initialize all managers using MacApp
    let mut app = MacApp::new().init_all();

    // Get screen bounds and create window rect
    let wind_rect = app.qd().screen_bounds().inset_by(50, 50);

    // Create a simple color window using the convenience method
    let window = app.new_color_window(&wind_rect, p!("Minimal Test"), false);

    // Erase window to white
    // set_color_port borrows &mut app, ensuring only one port exists at a time
    let port = app.set_color_port(&window);
    port.erase_rect(&wind_rect.to_local());

    // Wait for mouse click
    while !button() {}

    // window is automatically disposed when it goes out of scope
}
