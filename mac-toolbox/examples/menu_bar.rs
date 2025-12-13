//! Menu bar example - demonstrates menus with exhaustive compile-time matching.
//!
//! This example shows how to:
//! 1. Define menu resources using `#[menu_rsrc]` attribute macros
//! 2. Use `#[menu_bar_rsrc]` for unified menu selection with exhaustive matching
//! 3. Handle menu selection with compile-time guaranteed exhaustiveness
//! 4. Display an About dialog using `#[modal_dialog_rsrc]`
//!
//! Build: just build-example menu_bar
//! Deploy: just release menu_bar

#![no_std]
#![no_main]

use mac_toolbox::app::{Application, EventContext, MacApp};
use mac_toolbox::events::{DefaultBehaviorResult, KeyEvent, MouseEvent};
use mac_toolbox::p;
use mac_toolbox::sound::sys_beep;
use mac_toolbox::windows::{Window, WindowHandle, WindowId};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::*;

// ============================================================================
// Menu Definitions - Using #[menu_rsrc] attribute macro
// ============================================================================

/// Apple menu (ID 128) - the  menu on the left
/// The #[separator] attribute adds a separator BEFORE the variant.
#[menu_rsrc(id = 128, title = "\x14")]
pub enum AppleMenu {
    #[item("About Menu Demo...")]
    About,
    #[separator]
    #[item("")]
    _DAs, // Dummy item for trailing separator (DAs would go here)
}

/// File menu (ID 129)
#[menu_rsrc(id = 129, title = "File")]
pub enum FileMenu {
    #[item("New", cmd = 'N')]
    New,
    #[item("Open...", cmd = 'O')]
    Open,
    #[separator]
    #[item("Close", cmd = 'W')]
    Close,
    #[separator]
    #[item("Quit", cmd = 'Q')]
    Quit,
}

/// Edit menu (ID 130)
#[menu_rsrc(id = 130, title = "Edit")]
pub enum EditMenu {
    #[item("Undo", cmd = 'Z')]
    Undo,
    #[separator]
    #[item("Cut", cmd = 'X')]
    Cut,
    #[item("Copy", cmd = 'C')]
    Copy,
    #[item("Paste", cmd = 'V')]
    Paste,
    #[item("Clear")]
    Clear,
    #[separator]
    #[item("Select All", cmd = 'A')]
    SelectAll,
}

// ============================================================================
// Menu Bar - Unified selection enum for exhaustive matching
// ============================================================================

/// Unified menu selection enum.
///
/// The `#[menu_bar_rsrc]` macro generates:
/// - `FromRawMenuSelection` impl for converting raw selections
/// - `setup_menu_bar()` function to load and install all menus
#[menu_bar_rsrc]
pub enum MenuSelection {
    Apple(AppleMenu),
    File(FileMenu),
    Edit(EditMenu),
}

// ============================================================================
// About Dialog - Unified Definition
// ============================================================================

/// About dialog with typed items for exhaustive pattern matching.
///
/// The `#[modal_dialog_rsrc]` macro generates:
/// - DLOG resource (id = 256)
/// - DITL resource (id = 256)
/// - `DialogItems` impl for the enum
#[modal_dialog_rsrc(
    id = 256,
    bounds = [100, 180, 241, 460],
    title = "About Menu Bar Demo",
    items = [
        // Version info
        static_text(bounds = [30, 52, 47, 191], "Version 2.0"),
        // Application name
        static_text(bounds = [10, 52, 26, 191], "Menu Bar Demo"),
        // Icon placeholder (32x32)
        user_item(bounds = [12, 10, 44, 42]),
        // Description
        static_text(bounds = [60, 10, 96, 270], "A Rust application for Mac OS 9"),
    ]
)]
enum AboutDialog {
    /// The OK button (item 1) - bottom center
    #[button(bounds = [110, 120, 130, 178], text = "OK")]
    Ok,
}

// ============================================================================
// Application State
// ============================================================================

struct MenuApp {
    window: Option<WindowHandle>,
    running: bool,
}

impl MenuApp {
    fn new() -> Self {
        Self {
            window: None,
            running: false,
        }
    }

    fn draw_window(&self, window: &impl Window, ctx: &mut EventContext) {
        let content = ctx.screen_bounds().inset_by(50, 50).to_local();
        let port = ctx.set_port(window);
        port.erase_rect(&content);

        // Draw a simple frame
        port.frame_rect(&content.inset_by(10, 10));
    }
}

// ============================================================================
// Application Trait Implementation
// ============================================================================

impl Application<MenuSelection> for MenuApp {
    fn started(&mut self, ctx: &mut EventContext) {
        // Menus are set up during MacApp::init_menus_with::<MenuSelection>()

        // Create our main window
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let handle = ctx.create_window(&bounds, p!("Menu Bar Demo"), true).unwrap();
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
        // Menu bar clicks are handled automatically by the event loop and
        // dispatched to menu_command(). This only receives non-menu clicks.
        let part = event.find_window();

        // Handle standard window behaviors: dragging, close box, etc.
        match part.default_behavior(&event, &ctx.drag_bounds()) {
            DefaultBehaviorResult::CloseRequested(id) => {
                // Check if it's our window
                if self.window == id {
                    ctx.close_window(self.window.take().unwrap());
                    self.running = false;
                }
            }
            DefaultBehaviorResult::None => {
                // Handle content clicks or other cases here if needed
            }
        }
    }

    /// Called by the event loop when a menu item is selected.
    ///
    /// The typed `MenuSelection` enum enables exhaustive pattern matching -
    /// the compiler will error if any menu item is not handled.
    fn menu_command(&mut self, sel: MenuSelection, ctx: &mut EventContext) {
        match sel {
            // Apple menu
            MenuSelection::Apple(item) => match item {
                AppleMenu::About => {
                    // Show the about dialog with typed result
                    match ctx.modal_dialog::<AboutDialog>() {
                        Some(AboutDialog::Ok) => {
                            // User clicked OK - dialog dismissed
                        }
                        None => {
                            // Dialog failed to load
                        }
                    }
                }
                AppleMenu::_DAs => {
                    // Desk Accessories would be handled here on older systems
                }
            },

            // File menu - every item must be handled!
            MenuSelection::File(item) => match item {
                FileMenu::New => sys_beep(2),
                FileMenu::Open => sys_beep(3),
                FileMenu::Close => sys_beep(1),
                FileMenu::Quit => self.running = false,
            },

            // Edit menu - every item must be handled!
            MenuSelection::Edit(item) => match item {
                EditMenu::Undo => sys_beep(1),
                EditMenu::Cut => sys_beep(1),
                EditMenu::Copy => sys_beep(1),
                EditMenu::Paste => sys_beep(1),
                EditMenu::Clear => sys_beep(1),
                EditMenu::SelectAll => sys_beep(1),
            },
        }
    }

    fn key_down(&mut self, event: KeyEvent, _ctx: &mut EventContext) {
        // Escape to quit
        if event.is_escape() {
            self.running = false;
        }
    }

    fn update(&mut self, id: WindowId, ctx: &mut EventContext) {
        // Match by id to find our stored handle
        if self.window == id {
            self.draw_window(&id, ctx);
        }
    }

    fn idle(&mut self, _ctx: &mut EventContext) {
        // Could blink cursor here for text editing apps
    }

    fn sleep_time(&self, _ctx: &EventContext) -> u32 {
        // Use default of 1 tick for responsive apps
        1
    }
}

// ============================================================================
// Entry Point
// ============================================================================

#[mac_main]
fn main() {
    MacApp::new()
        .init_fonts()
        .init_windows()
        .init_menus_with::<MenuSelection>()
        .init_textedit()
        .init_dialogs()
        .init_cursor()
        .run(MenuApp::new());
}
