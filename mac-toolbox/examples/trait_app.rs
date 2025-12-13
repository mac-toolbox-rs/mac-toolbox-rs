//! Application trait example - demonstrates the full event-driven API.
//!
//! This example shows how to implement the Application trait for a
//! complete event-driven Mac application, similar to winit's ApplicationHandler.

#![no_std]
#![no_main]

use mac_toolbox::app::{Application, EventContext, MacApp};
use mac_toolbox::events::{ActivateEvent, DefaultBehaviorResult, KeyEvent, MouseEvent, WindowPart};
use mac_toolbox::os::delay;
use mac_toolbox::p;
use mac_toolbox::sound::sys_beep;
use mac_toolbox::windows::{Window, WindowHandle, WindowId};
use mac_toolbox_macros::mac_main;

/// Our application state.
struct TraitApp {
    window: Option<WindowHandle>,
    running: bool,
    click_count: u32,
}

impl TraitApp {
    fn new() -> Self {
        Self {
            window: None,
            running: false,
            click_count: 0,
        }
    }

    fn draw_window(&self, window: &impl Window, ctx: &mut EventContext) {
        let content = ctx.screen_bounds().inset_by(50, 50).to_local();
        let port = ctx.set_port(window);
        port.erase_rect(&content);
        port.frame_rect(&content.inset_by(10, 10));
    }
}

impl Application for TraitApp {
    fn started(&mut self, ctx: &mut EventContext) {
        // Create our main window
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let handle = ctx.create_window(&bounds, p!("Application Trait Demo"), true).unwrap();
        handle.show();
        self.running = true;

        // Initial draw
        self.draw_window(&handle, ctx);
        self.window = Some(handle);
    }

    fn should_quit(&self) -> bool {
        !self.running
    }

    fn mouse_down(&mut self, event: MouseEvent, ctx: &mut EventContext) {
        let part = event.find_window();

        // Check if it's a content click before handling default behavior
        let is_content_click = matches!(part, WindowPart::Content(_));

        // Handle default window behavior (select, drag, close)
        if let DefaultBehaviorResult::CloseRequested(id) =
            part.default_behavior(&event, &ctx.drag_bounds())
        {
            // Check if this is our window
            if self.window == id {
                ctx.close_window(self.window.take().unwrap());
                self.running = false;
            }
            return;
        }

        // Handle content clicks specially
        if is_content_click {
            self.click_count += 1;

            // Beep based on modifier state
            if event.modifiers().shift() {
                sys_beep(2);
                delay(8);
            } else if event.modifiers().option() {
                sys_beep(3);
                delay(8);
            } else {
                sys_beep(1);
                delay(8);
            }
        }
    }

    fn key_down(&mut self, event: KeyEvent, _ctx: &mut EventContext) {
        if event.modifiers().command() {
            match event.char_code() {
                b'q' | b'Q' => self.running = false,
                _ => {
                    sys_beep(1);
                    delay(8);
                }
            }
        } else if event.is_escape() {
            self.running = false;
        } else if event.is_printable() {
            sys_beep(1);
            delay(8);
        }
    }

    fn update(&mut self, id: WindowId, ctx: &mut EventContext) {
        // Match the WindowId to our stored handle for redrawing
        if self.window == id {
            self.draw_window(&id, ctx);
        }
    }

    fn activate(&mut self, event: ActivateEvent, _ctx: &mut EventContext) {
        if event.is_activating() {
            // Window becoming active - could show cursor, enable menus
        } else {
            // Window becoming inactive - could hide cursor
        }
    }

    fn suspend(&mut self, _ctx: &mut EventContext) {
        // App going to background
    }

    fn resume(&mut self, _event: mac_toolbox::events::ResumeEvent, _ctx: &mut EventContext) {
        // App coming to foreground
    }

    fn idle(&mut self, _ctx: &mut EventContext) {
        // Could blink cursor here for text editing apps
    }

    fn sleep_time(&self, _ctx: &EventContext) -> u32 {
        // Use default of 1 tick for responsive apps
        1
    }
}

#[mac_main]
fn main() {
    // Initialize and run
    MacApp::new().init_all().run(TraitApp::new());
}
