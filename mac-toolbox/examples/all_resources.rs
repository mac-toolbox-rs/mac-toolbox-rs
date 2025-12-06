//! Comprehensive resource example - demonstrates all type-safe resource macros.
//!
//! This example shows how to use:
//! 1. `#[menu_rsrc]` - Type-safe menu definitions with exhaustive matching
//! 2. `#[menu_bar_rsrc]` - Unified menu bar selection
//! 3. `#[modal_dialog_rsrc]` - Complete dialog definitions with typed items
//! 4. `#[alert_rsrc]` - Alert dialogs with typed button responses
//! 5. `#[string_list_rsrc]` - Runtime-loaded strings from STR# resources
//! 6. `#[window_rsrc]` - Window templates from WIND resources
//!
//! Build: just build-example all_resources
//! Deploy: just release all_resources

#![no_std]
#![no_main]

use mac_toolbox::app::{Application, EventContext, MacApp};
use mac_toolbox::events::{event_mask, flush_events, DefaultBehaviorResult, KeyEvent, MouseEvent};
use mac_toolbox::p_rsrc;
use mac_toolbox::quickdraw::Rect;
use mac_toolbox::sound::sys_beep;
use mac_toolbox::windows::{Window, WindowRef};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::*;

// ============================================================================
// String Resources - STR# with runtime loading
// ============================================================================

/// Error messages loaded from resource fork at runtime.
///
/// The `#[string_list_rsrc]` macro generates:
/// - STR# resource (id = 128) with the strings embedded in the resource fork
/// - `index()` method returning 1-based string index
/// - `get_pstr()` returns Pstr27 (fits longest string: 22 bytes "Unknown error occurred")
/// - Per-variant methods with optimized buffer sizes:
///   - `get_file_not_found()` -> Pstr15 (14 bytes)
///   - `get_permission_denied()` -> Pstr27 (17 bytes)
///   - `get_disk_full()` -> Pstr15 (12 bytes)
///   - `get_unknown()` -> Pstr27 (22 bytes)
///
/// IMPORTANT: Strings are NOT embedded in the binary - they are loaded
/// from the resource fork via GetIndString at runtime!
#[string_list_rsrc(id = 128)]
pub enum ErrorStrings {
    #[string("File not found")]
    FileNotFound,
    #[string("Permission denied")]
    PermissionDenied,
    #[string("Disk is full")]
    DiskFull,
    #[string("Unknown error occurred")]
    Unknown,
}

/// Status messages for the application.
#[string_list_rsrc(id = 129)]
pub enum StatusStrings {
    #[string("Ready")]
    Ready,
    #[string("Working...")]
    Working,
    #[string("Done!")]
    Done,
}

// ============================================================================
// Window Templates - WIND resources
// ============================================================================

/// Application window templates.
///
/// The `#[window_rsrc]` macro generates:
/// - WIND resource for each variant
/// - `resource_id()` returning the window's resource ID
/// - `create()` to create a color window from template (returns `Option<Window>`)
/// - `create_bw()` to create a B&W window (returns `Option<BWWindow>`)
#[window_rsrc(base_id = 128)]
pub enum AppWindows {
    /// Main document window - standard resizable
    #[wind(bounds = [50, 20, 350, 500], title = "Main Document", proc = ZoomDoc)]
    Main,

    /// Palette window - floating tool palette
    #[wind(
        id = 200,
        bounds = [100, 510, 300, 600],
        title = "Tools",
        proc = NoGrowDoc,
        go_away = true
    )]
    Palette,

    /// Settings dialog-style window
    #[wind(
        bounds = [120, 150, 320, 450],
        title = "Preferences",
        proc = MovableDBox,
        go_away = false,
        visible = false
    )]
    Preferences,
}

// ============================================================================
// Menu Definitions
// ============================================================================

/// Apple menu (ID 128)
#[menu_rsrc(id = 128, title = "\x14")]
pub enum AppleMenu {
    #[item("About All Resources...")]
    About,
    #[separator]
    #[item("")]
    _DAs,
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
    #[item("Show Error Demo")]
    ErrorDemo,
    #[item("Show Alert Demo")]
    AlertDemo,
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
}

/// Window menu (ID 131)
#[menu_rsrc(id = 131, title = "Window")]
pub enum WindowMenu {
    #[item("Show Palette")]
    ShowPalette,
    #[item("Show Preferences")]
    ShowPreferences,
}

// ============================================================================
// Menu Bar
// ============================================================================

#[menu_bar_rsrc]
pub enum MenuSelection {
    Apple(AppleMenu),
    File(FileMenu),
    Edit(EditMenu),
    Window(WindowMenu),
}

// ============================================================================
// Dialog Definitions
// ============================================================================

/// About dialog with detailed information.
#[modal_dialog_rsrc(
    id = 256,
    bounds = [80, 140, 260, 500],
    title = "About All Resources Demo",
    items = [
        static_text(bounds = [10, 60, 26, 300], "All Resources Demo"),
        static_text(bounds = [30, 60, 46, 300], "Version 1.0"),
        user_item(bounds = [10, 10, 50, 50]),
        static_text(bounds = [60, 10, 110, 350], "Demonstrates all type-safe resource macros: menus, dialogs, alerts, string lists, and windows."),
    ]
)]
enum AboutDialog {
    #[button(bounds = [140, 130, 164, 210], text = "OK")]
    Ok,
}

/// Save changes alert - demonstrates typed alert responses.
///
/// The `#[alert_rsrc]` macro generates:
/// - ALRT resource (id = 129)
/// - DITL resource (id = 129)
/// - `AlertItems` impl for exhaustive matching
#[alert_rsrc(
    id = 129,
    bounds = [0, 0, 120, 360],
    style = Caution,
    position = AlertPositionMainScreen,
    items = [
        static_text(bounds = [10, 60, 70, 350], "Do you want to save changes before closing?"),
    ]
)]
enum SaveChangesAlert {
    #[button(bounds = [85, 270, 109, 350], text = "Save")]
    Save,
    #[button(bounds = [85, 180, 109, 260], text = "Don't Save")]
    DontSave,
    #[button(bounds = [85, 10, 109, 90], text = "Cancel")]
    Cancel,
}

/// Error display alert - shows runtime-loaded error strings.
#[alert_rsrc(
    id = 130,
    bounds = [0, 0, 120, 320],
    style = Stop,
    position = AlertPositionMainScreen,
    items = [
        static_text(bounds = [10, 60, 70, 310], "An error occurred while loading the string resource."),
    ]
)]
enum ErrorAlert {
    #[button(bounds = [85, 130, 109, 200], text = "OK")]
    Ok,
}

// ============================================================================
// Application State
// ============================================================================

struct ResourceApp {
    main_window: Option<Window>,
    palette_window: Option<Window>,
    prefs_window: Option<Window>,
    running: bool,
    current_error: Option<ErrorStrings>,
}

impl ResourceApp {
    fn new() -> Self {
        Self {
            main_window: None,
            palette_window: None,
            prefs_window: None,
            running: false,
            current_error: None,
        }
    }

    fn draw_main_window(&self, window: WindowRef, ctx: &mut EventContext) {
        let pen = ctx.set_port(window);
        let bounds = Rect::new(0, 0, 300, 480);
        pen.erase_rect(&bounds);

        // Draw title
        pen.move_to(20, 30);
        pen.draw_string(p_rsrc!("All Resources Demo"));

        // Draw status using runtime-loaded string
        pen.move_to(20, 60);
        pen.draw_string(p_rsrc!("Status: "));

        // Load and display status string from resource fork using optimized buffer
        // StatusStrings::get_ready() returns Pstr15 (16 bytes) instead of Pstr255 (256 bytes)
        let status = StatusStrings::get_ready();
        pen.draw_string(&status); // Pstr15 derefs to &pstr

        // Instructions - using p_rsrc! to load strings from shared STR# resource
        // These strings are NOT embedded in the binary - they're loaded at runtime
        // p_rsrc! returns &'static pstr directly (no & needed, unlike PstrN buffers)
        pen.move_to(20, 100);
        pen.draw_string(p_rsrc!("File > Error Demo: Show STR# strings"));
        pen.move_to(20, 120);
        pen.draw_string(p_rsrc!("File > Alert Demo: Show save alert"));
        pen.move_to(20, 140);
        pen.draw_string(p_rsrc!("Window menu: Toggle palette/prefs"));
    }

    fn draw_palette(&self, window: WindowRef, ctx: &mut EventContext) {
        let port = ctx.set_port(window);
        let bounds = Rect::new(0, 0, 200, 90);
        port.erase_rect(&bounds);

        port.move_to(10, 20);
        port.draw_string(p_rsrc!("Tool Palette"));
        port.move_to(10, 40);
        port.draw_string(p_rsrc!("(from WIND resource)"));
    }

    fn show_error_demo(&mut self, ctx: &mut EventContext) {
        // Demonstrate loading strings from STR# resource at runtime
        // Cycle through different error messages
        let next_error = match self.current_error {
            None => ErrorStrings::FileNotFound,
            Some(ErrorStrings::FileNotFound) => ErrorStrings::PermissionDenied,
            Some(ErrorStrings::PermissionDenied) => ErrorStrings::DiskFull,
            Some(ErrorStrings::DiskFull) => ErrorStrings::Unknown,
            Some(ErrorStrings::Unknown) => ErrorStrings::FileNotFound,
        };
        self.current_error = Some(next_error);

        // Load the error string from resource fork using dynamic dispatch
        // get_pstr() returns Pstr27 (28 bytes) - sized to fit the longest string in the enum
        let error_msg = next_error.get_pstr();

        // Draw the error message in the main window to demonstrate STR# loading
        if let Some(ref main_win) = self.main_window {
            let pen = ctx.set_port(main_win.as_ref());
            // Clear the error display area
            let error_area = Rect::new(160, 20, 180, 480);
            pen.erase_rect(&error_area);
            // Draw the current error string
            pen.move_to(20, 170);
            pen.draw_string(p_rsrc!("Current error: "));
            pen.draw_string(&error_msg);
        }

        // Flush any pending mouse events to prevent the alert from being
        // immediately dismissed by a stale mouse-up from the menu click
        flush_events(event_mask::MOUSE_UP_MASK, 0);

        // Show the error alert as a stop alert (fatal error style with hand icon)
        match ctx.stop_alert::<ErrorAlert>() {
            Some(ErrorAlert::Ok) => {
                // User acknowledged the error
            }
            None => {
                // Alert failed to display
            }
        }
    }

    fn show_save_alert(&mut self, ctx: &mut EventContext) {
        // Demonstrate typed alert with multiple buttons
        match ctx.note_alert::<SaveChangesAlert>() {
            Some(SaveChangesAlert::Save) => {
                sys_beep(3); // Would save here
            }
            Some(SaveChangesAlert::DontSave) => {
                sys_beep(1); // Close without saving
            }
            Some(SaveChangesAlert::Cancel) => {
                // User cancelled - do nothing
            }
            None => {
                // Alert failed
            }
        }
    }

    fn toggle_palette(&mut self, ctx: &mut EventContext) {
        if self.palette_window.is_some() {
            // Hide palette by dropping it
            self.palette_window = None;
        } else {
            // Create palette from WIND resource template using type-safe API
            if let Some(window) = ctx.new_window_from_template(AppWindows::Palette) {
                window.show();
                self.palette_window = Some(window);
            }
        }
    }

    fn toggle_preferences(&mut self, ctx: &mut EventContext) {
        if self.prefs_window.is_some() {
            // Hide preferences by dropping it
            self.prefs_window = None;
        } else {
            // Create preferences from WIND resource template
            if let Some(window) = ctx.new_window_from_template(AppWindows::Preferences) {
                window.show();
                self.prefs_window = Some(window);
            }
        }
    }

    /// Check if the given window is the main window
    fn is_main_window(&self, window: WindowRef) -> bool {
        self.main_window
            .as_ref()
            .map(|w| w.as_ref().as_ptr() == window.as_ptr())
            .unwrap_or(false)
    }

    /// Close a specific window, returning true if it was the main window
    fn close_window(&mut self, window: WindowRef) -> bool {
        // Check if it's the palette window
        if self
            .palette_window
            .as_ref()
            .map(|w| w.as_ref().as_ptr() == window.as_ptr())
            .unwrap_or(false)
        {
            self.palette_window = None;
            return false;
        }

        // Check if it's the prefs window
        if self
            .prefs_window
            .as_ref()
            .map(|w| w.as_ref().as_ptr() == window.as_ptr())
            .unwrap_or(false)
        {
            self.prefs_window = None;
            return false;
        }

        // Must be the main window - quit the app
        true
    }
}

// ============================================================================
// Application Trait Implementation
// ============================================================================

impl Application<MenuSelection> for ResourceApp {
    fn started(&mut self, ctx: &mut EventContext) {
        // Create main window from template using type-safe API
        if let Some(window) = ctx.new_window_from_template(AppWindows::Main) {
            window.show();
            self.draw_main_window(window.as_ref(), ctx);
            self.main_window = Some(window);
        }

        self.running = true;
    }

    fn should_quit(&self) -> bool {
        !self.running
    }

    fn mouse_down(&mut self, event: MouseEvent, ctx: &mut EventContext) {
        let part = event.find_window();

        match part.default_behavior(&event, &ctx.drag_bounds()) {
            DefaultBehaviorResult::CloseRequested(window) => {
                // Only quit if the main window was closed
                if self.close_window(window) {
                    self.running = false;
                }
            }
            DefaultBehaviorResult::None => {}
        }
    }

    fn menu_command(&mut self, sel: MenuSelection, ctx: &mut EventContext) {
        match sel {
            MenuSelection::Apple(item) => match item {
                AppleMenu::About => match ctx.modal_dialog::<AboutDialog>() {
                    Some(AboutDialog::Ok) => {}
                    None => {}
                },
                AppleMenu::_DAs => {}
            },

            MenuSelection::File(item) => match item {
                FileMenu::New => sys_beep(1),
                FileMenu::Open => sys_beep(2),
                FileMenu::Close => sys_beep(1),
                FileMenu::ErrorDemo => self.show_error_demo(ctx),
                FileMenu::AlertDemo => self.show_save_alert(ctx),
                FileMenu::Quit => self.running = false,
            },

            MenuSelection::Edit(item) => match item {
                EditMenu::Undo => sys_beep(1),
                EditMenu::Cut => sys_beep(1),
                EditMenu::Copy => sys_beep(1),
                EditMenu::Paste => sys_beep(1),
            },

            MenuSelection::Window(item) => match item {
                WindowMenu::ShowPalette => self.toggle_palette(ctx),
                WindowMenu::ShowPreferences => self.toggle_preferences(ctx),
            },
        }
    }

    fn key_down(&mut self, event: KeyEvent, _ctx: &mut EventContext) {
        // Quit on Escape or Cmd+Q
        if event.is_escape() || (event.modifiers().command() && event.char_code() == b'q') {
            self.running = false;
        }
    }

    fn update(&mut self, window: WindowRef, ctx: &mut EventContext) {
        // Determine which window needs updating and draw it
        if self.is_main_window(window) {
            self.draw_main_window(window, ctx);
        } else if self
            .palette_window
            .as_ref()
            .map(|w| w.as_ref().as_ptr() == window.as_ptr())
            .unwrap_or(false)
        {
            self.draw_palette(window, ctx);
        }
        // Preferences window has no custom drawing
    }

    fn idle(&mut self, _ctx: &mut EventContext) {}

    fn sleep_time(&self, _ctx: &EventContext) -> u32 {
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
        .run(ResourceApp::new());
}
