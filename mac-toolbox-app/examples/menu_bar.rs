//! Menu bar example - demonstrates menus with exhaustive compile-time matching.
//!
//! This example shows how to:
//! 1. Define menu resources using `#[menu_rsrc]` attribute macros
//! 2. Use `#[menu_bar_rsrc]` for unified menu selection with exhaustive matching
//! 3. Handle menu selection with compile-time guaranteed exhaustiveness
//! 4. Display an About dialog using `#[modal_dialog_rsrc]`
//!
//! Build: just build-app-example menu_bar
//! Deploy: just release menu_bar

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_app::prelude::*;
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::{menu_bar_rsrc, menu_rsrc, modal_dialog_rsrc};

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
/// - `MenuBarSetup` impl for use with `ctx.setup_menu_bar::<MenuSelection>()`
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
}

impl MenuApp {
    fn draw_window(&self, ctx: &mut Ctx) {
        if let Some(ref window) = self.window {
            let content = ctx.screen_bounds().inset_by(50, 50).to_local();
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(window);
            port.erase_rect(&content);

            // Draw a simple frame
            port.frame_rect(&content.inset_by(10, 10));
        }
    }

    fn handle_menu(&mut self, sel: MenuSelection, ctx: &mut Ctx) -> Command {
        match sel {
            // Apple menu
            MenuSelection::Apple(item) => match item {
                AppleMenu::About => {
                    // Show the about dialog with typed result
                    match ctx.get::<DialogManager>().modal::<AboutDialog>() {
                        Some(AboutDialog::Ok) => {
                            // User clicked OK - dialog dismissed
                        }
                        None => {
                            // Dialog failed to load
                        }
                    }
                    Command::None
                }
                AppleMenu::_DAs => {
                    // Desk Accessories would be handled here on older systems
                    Command::None
                }
            },

            // File menu - every item must be handled!
            MenuSelection::File(item) => match item {
                FileMenu::New => {
                    sys_beep(2);
                    Command::None
                }
                FileMenu::Open => {
                    sys_beep(3);
                    Command::None
                }
                FileMenu::Close => {
                    sys_beep(1);
                    Command::None
                }
                FileMenu::Quit => Command::Quit,
            },

            // Edit menu - every item must be handled!
            MenuSelection::Edit(item) => {
                match item {
                    EditMenu::Undo => sys_beep(1),
                    EditMenu::Cut => sys_beep(1),
                    EditMenu::Copy => sys_beep(1),
                    EditMenu::Paste => sys_beep(1),
                    EditMenu::Clear => sys_beep(1),
                    EditMenu::SelectAll => sys_beep(1),
                }
                Command::None
            }
        }
    }
}

// ============================================================================
// Application Trait Implementation
// ============================================================================

impl Application for MenuApp {
    fn new() -> Self {
        Self { window: None }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        // Set up the menu bar using the Menus subsystem
        ctx.get::<MenuManager>().setup::<MenuSelection>();

        // Create our main window using the Windows subsystem
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let handle = ctx
            .get::<WindowManager>()
            .create(&bounds, p!("Menu Bar Demo"), true);
        if let Some(ref h) = handle {
            h.show();
        }

        self.window = handle;
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            // Menu selection - convert to typed enum for exhaustive matching
            Event::MenuSelect(raw) => {
                if let Some(sel) = raw.as_menu::<MenuSelection>() {
                    return self.handle_menu(sel, ctx);
                }
                Command::None
            }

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

                // Handle standard window behaviors: dragging, close box, etc.
                match part.default_behavior(&event, &ctx.drag_bounds()) {
                    DefaultBehaviorResult::CloseRequested(id) => {
                        // Check if it's our window
                        if self.window.as_ref().map(|w| w.id()) == Some(id) {
                            if let Some(w) = self.window.take() {
                                ctx.get::<WindowManager>().close(w);
                            }
                            return Command::Quit;
                        }
                    }
                    DefaultBehaviorResult::None => {
                        // Handle content clicks or other cases here if needed
                    }
                }
                Command::None
            }

            // Keyboard handling
            Event::KeyDown(event) => {
                // Escape to quit
                if event.is_escape() {
                    return Command::Quit;
                }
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
    AppBuilder::new().standard().run::<MenuApp>();
}
