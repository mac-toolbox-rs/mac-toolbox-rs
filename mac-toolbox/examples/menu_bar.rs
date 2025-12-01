//! Menu bar example - demonstrates menus with the resource macro system.
//!
//! This example shows how to:
//! 1. Define menu resources using mac-toolbox-rsrc macros
//! 2. Load and install menus from resources
//! 3. Handle menu selection in the event loop
//! 4. Display an About dialog using ALRT/DITL resources
//!
//! Build: just build-example menu_bar
//! Deploy: just release menu_bar

#![no_std]
#![no_main]

use mac_toolbox::app::{Application, EventContext, MacApp};
use mac_toolbox::dialogs::modal_dialog;
use mac_toolbox::events::{DefaultBehaviorResult, KeyEvent, MouseEvent, WindowPart};
use mac_toolbox::menus::{draw_menu_bar, hilite_menu, menu_select, Menu};
use mac_toolbox::p;
use mac_toolbox::sound::sys_beep;
use mac_toolbox::windows::{Window, WindowRef};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::*;

// ============================================================================
// Menu Resources
// ============================================================================

// Apple menu (ID 128) - the  menu on the left
#[resource(MENU, id = 128)]
const APPLE_MENU: MenuResource = menu! {
    title: "\x14",  // Apple logo character
    items: [
        item!("About Menu Demo..."),
        separator!(),
    ]
};

// File menu (ID 129)
#[resource(MENU, id = 129)]
const FILE_MENU: MenuResource = menu! {
    title: "File",
    items: [
        item!("New", cmd: 'N'),
        item!("Open...", cmd: 'O'),
        separator!(),
        item!("Close", cmd: 'W'),
        separator!(),
        item!("Quit", cmd: 'Q'),
    ]
};

// Edit menu (ID 130)
#[resource(MENU, id = 130)]
const EDIT_MENU: MenuResource = menu! {
    title: "Edit",
    items: [
        item!("Undo", cmd: 'Z'),
        separator!(),
        item!("Cut", cmd: 'X'),
        item!("Copy", cmd: 'C'),
        item!("Paste", cmd: 'V'),
        item!("Clear"),
        separator!(),
        item!("Select All", cmd: 'A'),
    ]
};

// ============================================================================
// About Dialog Resources
// ============================================================================

// About dialog item list (DITL ID 256)
// Layout copied from SimpleSound's About dialog
// Dialog is 141 tall x 280 wide, items use local coordinates
#[resource(DITL, id = 256)]
const ABOUT_ITEMS: DialogItemList = dialog! {
    items: [
        // OK button (item 1) - bottom center
        button!(bounds: [110, 120, 130, 178], "OK"),
        // Version info (uses ^1 substitution in real apps)
        static_text!(bounds: [30, 52, 47, 191], "Version 1.0"),
        // Application name (uses ^0 substitution in real apps)
        static_text!(bounds: [10, 52, 26, 191], "Menu Bar Demo"),
        // Icon placeholder (32x32)
        user_item!(bounds: [12, 10, 44, 42]),
        // Copyright/description - multiline
        static_text!(bounds: [60, 10, 96, 270], "A Rust application for Mac OS 9"),
    ]
};

// About dialog (DLOG ID 256)
// Centered approximately on a 640x480 screen
#[resource(DLOG, id = 256)]
const ABOUT_DIALOG: DialogResource = dlog! {
    bounds: [100, 180, 241, 460],
    title: "About Menu Bar Demo",
    proc_id: 1,       // dBoxProc - modal dialog box
    visible: true,
    go_away: false,
    ditl_id: 256,
};

// ============================================================================
// Application State
// ============================================================================

struct MenuApp {
    window: Option<Window>,
    running: bool,
}

impl MenuApp {
    fn new() -> Self {
        Self {
            window: None,
            running: false,
        }
    }

    fn draw_window(&self, window: WindowRef, ctx: &mut EventContext) {
        let content = ctx.screen_bounds().inset_by(50, 50).to_local();
        let port = ctx.set_port(window);
        port.erase_rect(&content);

        // Draw a simple frame
        port.frame_rect(&content.inset_by(10, 10));
    }

    fn handle_menu(&mut self, menu_id: i16, item: i16) {
        match (menu_id, item) {
            // Apple menu
            (128, 1) => {
                // About - show the about dialog
                modal_dialog(ABOUT_DIALOG.get());
            }

            // File menu
            (129, 1) => {
                // New - beep twice
                sys_beep(2);
            }
            (129, 2) => {
                // Open - beep three times
                sys_beep(3);
            }
            (129, 4) => {
                // Close - beep
                sys_beep(1);
            }
            (129, 6) => {
                // Quit
                self.running = false;
            }

            // Edit menu - just beep for all items
            (130, _) => {
                sys_beep(1);
            }

            _ => {}
        }
    }
}

// ============================================================================
// Application Trait Implementation
// ============================================================================

impl Application for MenuApp {
    fn started(&mut self, ctx: &mut EventContext) {
        // Load and install menus from resources
        if let Some(apple) = Menu::from_resource(APPLE_MENU.get()) {
            apple.insert(0);
        }
        if let Some(file) = Menu::from_resource(FILE_MENU.get()) {
            file.insert(0);
        }
        if let Some(edit) = Menu::from_resource(EDIT_MENU.get()) {
            edit.insert(0);
        }

        // Draw the menu bar
        draw_menu_bar();

        // Create our main window
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        let window = ctx.new_window(&bounds, p!("Menu Bar Demo"), true);
        self.running = true;

        // Initial draw
        self.draw_window(window.as_ref(), ctx);
        self.window = Some(window);
    }

    fn should_quit(&self) -> bool {
        !self.running
    }

    fn mouse_down(&mut self, event: MouseEvent, ctx: &mut EventContext) {
        let part = event.find_window();

        match part {
            WindowPart::MenuBar => {
                // Handle menu bar click
                if let Some(sel) = menu_select(event.location()) {
                    self.handle_menu(sel.menu_id, sel.item);
                }
                // Always unhighlight after handling
                hilite_menu(0);
            }

            _ => {
                // Handle standard window behavior (drag, close, etc.)
                if let DefaultBehaviorResult::CloseRequested(_) =
                    part.default_behavior(&event, &ctx.drag_bounds())
                {
                    self.running = false;
                }
            }
        }
    }

    fn key_down(&mut self, event: KeyEvent, _ctx: &mut EventContext) {
        if event.modifiers().command() {
            // Handle command-key equivalents
            match event.char_code() {
                b'q' | b'Q' => self.running = false,
                b'n' | b'N' => sys_beep(2),
                b'o' | b'O' => sys_beep(3),
                b'w' | b'W' => sys_beep(1),
                _ => {}
            }
        } else if event.is_escape() {
            self.running = false;
        }
    }

    fn update(&mut self, window: WindowRef, ctx: &mut EventContext) {
        self.draw_window(window, ctx);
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
    MacApp::new().init_all().run(MenuApp::new());
}
