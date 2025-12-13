//! Closure-based application example.
//!
//! This example demonstrates a simple event-driven application using
//! the EventContext API for window creation and management.

#![no_std]
#![no_main]

use mac_toolbox::app::MacApp;
use mac_toolbox::events::{event_mask, wait_next_event, DefaultBehaviorResult, Event, EventRecord, WindowPart};
use mac_toolbox::os::delay;
use mac_toolbox::p;
use mac_toolbox::quickdraw::Rect;
use mac_toolbox::sound::sys_beep;
use mac_toolbox::windows::WindowHandle;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    // Initialize all managers
    let app = MacApp::new().init_all();

    // Set up window bounds
    let screen_bounds = app.qd().screen_bounds();
    let wind_rect = screen_bounds.inset_by(50, 50);
    let drag_bounds = Rect::new(20, 4, screen_bounds.bottom() - 4, screen_bounds.right() - 4);

    // Convert to EventContext for window operations
    let mut ctx = app.into_context();

    // Create our window - store handle in Option for ownership tracking
    let mut main_window: Option<WindowHandle> = Some(
        ctx.create_window(&wind_rect, p!("Closure App - Click to Quit"), true).unwrap()
    );
    main_window.as_ref().unwrap().show();

    // Calculate content rect for drawing
    let content = wind_rect.to_local();

    // Initial draw
    let port = ctx.set_port(main_window.as_ref().unwrap());
    port.erase_rect(&content);
    port.frame_rect(&content.inset_by(10, 10));

    // Simple event loop
    let mut event = EventRecord::new();
    loop {
        wait_next_event(event_mask::EVERY_EVENT, &mut event, 1);

        match event.parse() {
            Event::MouseDown(mouse) => {
                let part = mouse.find_window();

                // Check if it's a content click before handling default behavior
                let is_content_click = matches!(part, WindowPart::Content(_));

                // Handle default window behavior (select, drag, close)
                if let DefaultBehaviorResult::CloseRequested(id) =
                    part.default_behavior(&mouse, &drag_bounds)
                {
                    // Check if this is our window
                    if main_window == id {
                        // Close and consume the handle
                        ctx.close_window(main_window.take().unwrap());
                        break;
                    }
                }

                // Handle content clicks specially
                if is_content_click {
                    sys_beep(5);
                    delay(8);
                }
            }

            Event::KeyDown(key) => {
                // Command-Q to quit
                if key.modifiers().command() && key.char_code() == b'q' {
                    break;
                }
                // Escape to quit
                if key.is_escape() {
                    break;
                }
                sys_beep(5);
                delay(8);
            }

            Event::Update(id) => {
                // Check if this is our window
                if main_window == id {
                    id.begin_update();
                    let port = ctx.set_port(&id);
                    port.erase_rect(&content);
                    port.frame_rect(&content.inset_by(10, 10));
                    id.end_update();
                }
            }

            _ => {}
        }
    }

    // Clean up if window wasn't already closed
    if let Some(handle) = main_window.take() {
        ctx.close_window(handle);
    }
}
