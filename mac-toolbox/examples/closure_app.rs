//! Closure-based application example.
//!
//! This example demonstrates the simple `run_with` API for building
//! small event-driven applications without implementing a full trait.

#![no_std]
#![no_main]

use mac_toolbox::app::{ControlFlow, MacApp};
use mac_toolbox::events::{Event, WindowPart};
use mac_toolbox::os::delay;
use mac_toolbox::p;
use mac_toolbox::quickdraw::Rect;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Initialize all managers
    let mut app = MacApp::new().init_all();

    // Set up window
    let screen_bounds = app.qd().screen_bounds();
    let wind_rect = screen_bounds.inset_by(50, 50);
    let drag_bounds = Rect::new(20, 4, screen_bounds.bottom() - 4, screen_bounds.right() - 4);

    // Create our window
    let window = app.new_window(&wind_rect, p!("Closure App - Click to Quit"), true);

    // Calculate content rect for drawing
    let content = wind_rect.to_local();

    // Initial draw
    let port = app.set_port(&window);
    port.erase_rect(&content);
    port.frame_rect(&content.inset_by(10, 10));

    // Run the event loop with a closure
    app.run_with(1, |event, ctx| {
        match event {
            Event::MouseDown(mouse) => {
                match mouse.find_window() {
                    WindowPart::Content(window) => {
                        // Content click - beep
                        window.select();
                        sys_beep(5);
                        delay(8);
                    }
                    WindowPart::Drag(window) => {
                        // Drag the window
                        window.drag(mouse.where_, &drag_bounds);
                    }
                    WindowPart::GoAway(window) => {
                        // Track close box - shows pressed animation
                        if window.track_go_away(mouse.where_) {
                            return ControlFlow::Exit;
                        }
                    }
                    WindowPart::MenuBar => {
                        sys_beep(5);
                        delay(8);
                    }
                    _ => {}
                }
            }

            Event::KeyDown(key) => {
                // Command-Q to quit
                if key.modifiers.command() && key.char_code == b'q' {
                    return ControlFlow::Exit;
                }
                // Escape to quit
                if key.is_escape() {
                    return ControlFlow::Exit;
                }
                sys_beep(5);
                delay(8);
            }

            Event::Update(window) => {
                window.begin_update();
                let port = ctx.set_port(&window);
                port.erase_rect(&content);
                port.frame_rect(&content.inset_by(10, 10));
                window.end_update();
            }

            _ => {}
        }

        ControlFlow::Continue
    });
}
