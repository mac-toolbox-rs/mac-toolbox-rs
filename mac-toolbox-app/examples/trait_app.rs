//! Application trait example - demonstrates the full event-driven API.
//!
//! This example shows how to implement the Application trait for a
//! complete event-driven Mac application using the new manager-based framework.
//!
//! Build: just build-app-example trait_app
//! Deploy: just release-app trait_app

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::os::delay;
use mac_toolbox_macros::mac_main;

/// Our application state.
struct TraitApp {
    window: Option<WindowHandle>,
    click_count: u32,
}

impl TraitApp {
    fn draw_window(&self, ctx: &mut Ctx) {
        if let Some(ref window) = self.window {
            let content = ctx.screen_bounds().inset_by(50, 50).to_local();
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(window);
            port.erase_rect(&content);
            port.frame_rect(&content.inset_by(10, 10));

            // Draw click counter
            port.move_to(20, 30);
            port.draw_string(p!("Application Trait Demo"));
            port.move_to(20, 50);
            port.draw_string(p!("Click in window to beep"));
        }
    }
}

impl Application for TraitApp {
    fn new() -> Self {
        Self {
            window: None,
            click_count: 0,
        }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        // Create our main window
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let handle = ctx
            .get::<WindowManager>()
            .create(&bounds, p!("Application Trait Demo"), true);
        if let Some(ref h) = handle {
            h.show();
        }

        self.window = handle;
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            // Window update - redraw content
            Event::Update(id) => {
                if self.window.as_ref().map(|w| w.id()) == Some(id) {
                    self.draw_window(ctx);
                }
                Command::None
            }

            // Mouse click handling
            Event::MouseDown(event) => {
                let part = event.find_window();

                // Check if it's a content click before handling default behavior
                let is_content_click = matches!(part, WindowPart::Content(_));

                // Handle default window behavior (select, drag, close)
                match part.default_behavior(&event, &ctx.drag_bounds()) {
                    DefaultBehaviorResult::CloseRequested(id) => {
                        // Check if this is our window
                        if self.window.as_ref().map(|w| w.id()) == Some(id) {
                            if let Some(w) = self.window.take() {
                                ctx.get::<WindowManager>().close(w);
                            }
                            return Command::Quit;
                        }
                    }
                    DefaultBehaviorResult::None => {}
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
                Command::None
            }

            // Keyboard handling
            Event::KeyDown(event) => {
                if event.modifiers().command() {
                    match event.char_code() {
                        b'q' | b'Q' => return Command::Quit,
                        _ => {
                            sys_beep(1);
                            delay(8);
                        }
                    }
                } else if event.is_escape() {
                    return Command::Quit;
                } else if event.is_printable() {
                    sys_beep(1);
                    delay(8);
                }
                Command::None
            }

            // Window activation
            Event::Activate(event) => {
                if event.is_activating() {
                    // Window becoming active - could show cursor, enable menus
                } else {
                    // Window becoming inactive - could hide cursor
                }
                Command::None
            }

            // Application suspend/resume
            Event::Suspend => {
                // App going to background
                Command::None
            }

            Event::Resume(_event) => {
                // App coming to foreground
                Command::None
            }

            _ => Command::None,
        }
    }

    fn idle(&mut self, _ctx: &mut Ctx) {
        // Could blink cursor here for text editing apps
    }
}

#[mac_main]
fn main() {
    AppBuilder::new().standard().run::<TraitApp>();
}
