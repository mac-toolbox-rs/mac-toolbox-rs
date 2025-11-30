//! Parsed events example - demonstrates using Event enum for pattern matching.
//!
//! This example shows how to use the parsed Event enum for cleaner event handling.
//! The Event enum provides type-safe access to event data without manual parsing.

#![no_std]
#![no_main]

use mac_toolbox::app::MacApp;
use mac_toolbox::events::{event_mask, wait_next_event, Event, EventRecord, WindowPart};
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

    let window = app.new_window(&wind_rect, p!("Parsed Events Demo"), true);

    // Initial draw
    let port = app.set_port(&window);
    let content = wind_rect.to_local();
    port.erase_rect(&content);
    port.frame_rect(&content.inset_by(10, 10));

    let mut running = true;
    let mut raw = EventRecord::new();

    while running {
        wait_next_event(event_mask::EVERY_EVENT, &mut raw, 1);

        // Use the parsed Event enum for clean pattern matching
        match raw.parse() {
            Event::Null => {
                // Idle processing - could blink cursor here
            }

            Event::MouseDown(mouse) => {
                // Handle mouse down with find_window
                match mouse.find_window() {
                    WindowPart::Content(window) => {
                        window.select();

                        // Show modifier state on click
                        if mouse.modifiers().shift() {
                            // Double beep for shift-click
                            sys_beep(5);
                            delay(8);
                            sys_beep(5);
                            delay(8);
                        } else if mouse.modifiers().option() {
                            // Triple beep for option-click
                            sys_beep(5);
                            delay(8);
                            sys_beep(5);
                            delay(8);
                            sys_beep(5);
                            delay(8);
                        } else {
                            sys_beep(5);
                            delay(8);
                        }
                    }
                    WindowPart::Drag(window) => {
                        window.drag(mouse.location(), &drag_bounds);
                    }
                    WindowPart::GoAway(window) => {
                        // Track the close box - shows pressed animation and
                        // returns true only if released inside the box
                        if window.track_go_away(mouse.location()) {
                            running = false;
                        }
                    }
                    WindowPart::MenuBar => {
                        sys_beep(1);
                    }
                    _ => {}
                }
            }

            Event::KeyDown(key) => {
                // Clean access to key event data
                if key.modifiers().command() {
                    match key.char_code() {
                        b'q' | b'Q' => running = false,
                        _ => sys_beep(1),
                    }
                } else if key.is_escape() {
                    running = false;
                } else if key.is_printable() {
                    // Could insert character here
                    sys_beep(1);
                }
            }

            Event::AutoKey(key) => {
                // Auto-repeat - treat same as key down for simple cases
                if key.is_printable() {
                    sys_beep(1);
                }
            }

            Event::Update(window) => {
                window.begin_update();
                port.erase_rect(&content);
                port.frame_rect(&content.inset_by(10, 10));
                window.end_update();
            }

            Event::Activate(activate) => {
                if activate.is_activating() {
                    // Window becoming active
                } else {
                    // Window becoming inactive
                }
            }

            Event::Suspend => {
                // App going to background
            }

            Event::Resume(resume) => {
                // App coming to foreground
                if resume.clipboard_changed() {
                    // Could update clipboard here
                }
            }

            _ => {}
        }
    }
    // window is automatically disposed when it goes out of scope
}
