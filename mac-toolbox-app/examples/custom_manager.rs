//! Custom Manager Example - demonstrates creating custom managers with #[manager].
//!
//! This example shows how to create a custom Toolbox manager using the attribute macro.
//! The macro generates all the boilerplate (type alias, trait impls, subsystem struct)
//! so you only need to provide the initialization and API methods.
//!
//! Build: just build-app-example custom_manager
//! Deploy: just release custom_manager

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::os::delay;
use mac_toolbox_macros::{mac_main, manager};

// ============================================================================
// Custom Manager Definition
// ============================================================================

/// A custom "Beep Manager" that wraps the system beep functionality.
///
/// The #[manager] macro generates:
/// - `BeepManagers` type alias: `(BeepManager, StandardManagers)`
/// - `Manager` trait impl with `type Dependencies = StandardManagers`
/// - `Beep<'a>` subsystem struct (name derived by stripping "Manager")
/// - `HasSubsystem` impl for the `ctx.get::<BeepManager>()` pattern
/// - `HasManager` impls for BeepManager + all managers in StandardManagers
#[manager(depends_on = StandardManagers)]
pub struct BeepManager;

impl BeepManager {
    /// Initialize the Beep Manager.
    ///
    /// This is called automatically by the framework when the manager is added.
    /// For this simple example, no initialization is needed.
    fn init() {
        // No initialization required for this example
    }
}

// Add methods to the auto-generated subsystem struct
impl Beep<'_> {
    /// Play a beep sound.
    pub fn play(&self, duration: i16) {
        sys_beep(duration);
        delay(duration as u32);
    }

    /// Play a short beep.
    pub fn short(&self) {
        self.play(5);
    }

    /// Play a long beep.
    pub fn long(&self) {
        self.play(30);
    }
}

// ============================================================================
// Application State
// ============================================================================

struct CustomManagerApp {
    window: Option<WindowHandle>,
    beep_count: u16,
}

impl CustomManagerApp {
    fn draw_window(&self, ctx: &mut AppContext<BeepManagers>) {
        if let Some(ref window) = self.window {
            let content = ctx.screen_bounds().inset_by(50, 50).to_local();
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(window);
            port.erase_rect(&content);

            // Draw info
            port.move_to(20, 20);
            port.draw_string(p!("Custom Manager Demo"));

            port.move_to(20, 40);
            port.draw_string(p!("Click anywhere to beep!"));
        }
    }
}

// ============================================================================
// Application Trait Implementation
// ============================================================================

impl Application<BeepManagers> for CustomManagerApp {
    fn new() -> Self {
        Self {
            window: None,
            beep_count: 1,
        }
    }

    fn init(&mut self, ctx: &mut AppContext<BeepManagers>) {
        // Create a window using the WindowManager from StandardManagers
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let handle = ctx
            .get::<WindowManager>()
            .create(&bounds, p!("Custom Manager Demo"), true);
        if let Some(ref h) = handle {
            h.show();
        }

        // Play a beep using our custom BeepManager!
        ctx.get::<BeepManager>().short();

        self.window = handle;
    }

    fn update(&mut self, event: Event, ctx: &mut AppContext<BeepManagers>) -> Command {
        match event {
            // Window update - redraw content
            Event::Update(id) => {
                if self.window.as_ref().map(|w| w.id()) == Some(id) {
                    self.draw_window(ctx);
                }
                Command::None
            }

            // Mouse click - beep using our custom manager
            Event::MouseDown(event) => {
                let part = event.find_window();

                match part.default_behavior(&event, &ctx.drag_bounds()) {
                    DefaultBehaviorResult::CloseRequested(id) => {
                        if self.window.as_ref().map(|w| w.id()) == Some(id) {
                            if let Some(w) = self.window.take() {
                                ctx.get::<WindowManager>().close(w);
                            }
                            return Command::Quit;
                        }
                    }
                    DefaultBehaviorResult::None => {
                        // Content click - beep with increasing duration
                        if let WindowPart::Content(_) = part {
                            self.beep_count += 1;
                            ctx.get::<BeepManager>().play(self.beep_count as i16);
                        }
                    }
                }
                Command::None
            }

            // Keyboard handling
            Event::KeyDown(event) => {
                if event.is_escape() {
                    return Command::Quit;
                }
                // Any key plays a long beep
                ctx.get::<BeepManager>().long();
                Command::None
            }

            _ => Command::None,
        }
    }
}

// ============================================================================
// Entry Point
// ============================================================================

#[mac_main]
fn main() {
    // Use our custom manager group with the BeepManager added
    AppBuilder::new()
        .standard()
        .add_manager::<BeepManager>()
        .run::<CustomManagerApp>();
}
