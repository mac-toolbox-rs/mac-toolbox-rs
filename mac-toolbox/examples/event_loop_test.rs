//! Manual event loop test - demonstrates basic event polling with find_window.
//!
//! This example shows how to use the event handling APIs for manual
//! event polling with proper window part detection. Demonstrates:
//! - Window dragging
//! - Close box handling
//! - Content area clicks
//! - Keyboard input
//! - Update events

#![no_std]
#![no_main]

use mac_toolbox::app::MacApp;
use mac_toolbox::events::{
    event_kind, event_mask, find_window, wait_next_event, EventRecord, WindowPart,
};
use mac_toolbox::p;
use mac_toolbox::quickdraw::{erase_rect, frame_rect, Rect};
use mac_toolbox::sound::sys_beep;
use mac_toolbox::windows::WindowRef;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Initialize all managers using MacApp
    let mut app = MacApp::new().init_all();

    // Get screen bounds for drag limits
    let screen_bounds = app.qd().screen_bounds();
    let wind_rect = screen_bounds.inset_by(50, 50);

    // Drag bounds - leave room for menu bar (about 20 pixels)
    let drag_bounds = Rect::new(20, 4, screen_bounds.bottom() - 4, screen_bounds.right() - 4);

    // Create a simple window with close box
    let window = app.new_window(&wind_rect, p!("Event Loop Test - Drag Me!"), true);

    // Set up the graphics port and draw initial content
    let port = app.set_port(&window);
    let content = wind_rect.to_local();
    port.erase_rect(&content);

    // Draw a frame to show the content area
    let inner = content.inset_by(10, 10);
    port.frame_rect(&inner);
    port.move_to(20, 30);

    // Track whether we should quit
    let mut running = true;

    // Main event loop
    let mut event = EventRecord::new();
    while running {
        // Wait for events, sleeping 1 tick when idle
        let got_event = wait_next_event(event_mask::EVERY_EVENT, &mut event, 1);

        if !got_event {
            // Null event - could do idle processing here
            continue;
        }

        match event.what() {
            event_kind::MOUSE_DOWN => {
                // Use find_window to determine what was clicked
                let part = find_window(event.where_());
                match part {
                    WindowPart::MenuBar => {
                        // Menu bar click - beep once
                        sys_beep(5);
                    }
                    WindowPart::Content(window) => {
                        // Content area click
                        window.select();
                    }
                    WindowPart::Drag(window) => {
                        // Drag region (title bar) - drag the window
                        window.drag(event.where_(), &drag_bounds);
                    }
                    WindowPart::GoAway(window) => {
                        // Close box - track and close if confirmed
                        if window.track_go_away(event.where_()) {
                            running = false;
                        }
                    }
                    WindowPart::Grow(_window) => {
                        // Grow box - beep for now
                        sys_beep(5);
                    }
                    WindowPart::Desktop => {
                        // Desktop click - beep
                        sys_beep(30);
                    }
                    _ => {
                        // Other clicks
                    }
                }
            }
            event_kind::KEY_DOWN => {
                // Key press
                let (char_code, _key_code) = event.key_codes();

                // Check for Command-Q to quit
                if event.modifiers().command() && char_code == b'q' {
                    running = false;
                } else {
                    // Beep for any other key
                    sys_beep(1);
                }
            }
            event_kind::UPDATE_EVT => {
                // Window needs redrawing
                let update_window = WindowRef::from_ptr(event.window());
                update_window.begin_update();
                erase_rect(&content);
                frame_rect(&inner);
                update_window.end_update();
            }
            event_kind::ACTIVATE_EVT => {
                // Window activated/deactivated
                let _is_activating = event.is_activating();
                // Could update UI here (e.g., show/hide insertion point)
            }
            _ => {
                // Ignore other events
            }
        }
    }

    // window is automatically disposed when it goes out of scope
}
