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

use mac_toolbox_app::{Application, EventContext, MacApp};
use mac_toolbox_core::controls::{ControlHandle, ControlId};
use mac_toolbox_core::events::{
    event_mask, flush_events, DefaultBehaviorResult, KeyEvent, MouseEvent, WindowPart,
};
use mac_toolbox_core::p;
use mac_toolbox_core::quickdraw::Rect;
use mac_toolbox_core::sound::sys_beep;
use mac_toolbox_core::textedit::TextEditHandle;
use mac_toolbox_core::windows::{Window, WindowHandle, WindowId};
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
/// - `load_into(&mut Pstr255)` method to load string into caller-provided buffer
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
/// - `create()` to create a color window from template (returns `Option<WindowHandle>`)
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

/// Color popup menu (ID 200) - for popup menu control demo.
/// Note: This menu is NOT in the menu bar; it's used by a popup control.
#[menu_rsrc(id = 200, title = "Color")]
pub enum ColorPopup {
    #[item("Red")]
    Red,
    #[item("Green")]
    Green,
    #[item("Blue")]
    Blue,
    #[item("Yellow")]
    Yellow,
    #[item("Purple")]
    Purple,
}

/// Control resource for the color popup menu.
///
/// Popup menu controls (proc_id 1008) require resource-based creation via
/// GetNewControl rather than programmatic NewControl. This CNTL resource
/// defines the popup's bounds, menu ID, and initial selection.
#[resource(CNTL, id = 128)]
const COLOR_POPUP_CNTL: ControlResource = control! {
    bounds: [140, 20, 170, 200],       // Position below window title area, similar to buttons
    value: 1,                          // Initial selection (1-based, "Red")
    visible: true,
    max: 0,                            // Title width (0 = variable width)
    min: 200,                          // Menu resource ID (ColorPopup)
    proc_id: 1008,                     // popupMenuProc (base, no variants)
    ref_con: 0x00C80000,               // (menuID << 16) = (200 << 16) - popup CDEF uses this
    title: "Color:",
};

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
    main_window: Option<WindowHandle>,
    palette_window: Option<WindowHandle>,
    prefs_window: Option<WindowHandle>,
    // Controls in main window
    error_demo_btn: Option<ControlHandle>,
    alert_demo_btn: Option<ControlHandle>,
    beep_checkbox: Option<ControlHandle>,
    // Radio buttons for beep duration
    beep_short: Option<ControlHandle>,
    beep_medium: Option<ControlHandle>,
    beep_long: Option<ControlHandle>,
    // Scroll bar for volume simulation
    volume_scroll: Option<ControlHandle>,
    // Popup menu for color selection
    color_popup: Option<ControlHandle>,
    // Text input field
    name_field: Option<TextEditHandle>,
    running: bool,
    current_error: Option<ErrorStrings>,
}

impl ResourceApp {
    fn new() -> Self {
        Self {
            main_window: None,
            palette_window: None,
            prefs_window: None,
            error_demo_btn: None,
            alert_demo_btn: None,
            beep_checkbox: None,
            beep_short: None,
            beep_medium: None,
            beep_long: None,
            volume_scroll: None,
            color_popup: None,
            name_field: None,
            running: false,
            current_error: None,
        }
    }

    /// Create controls in the main window.
    fn create_main_controls(&mut self, window: &WindowHandle, ctx: &mut EventContext) {
        // Create "Error Demo" button
        let error_btn_bounds = Rect::new(180, 20, 200, 140);
        self.error_demo_btn = ctx.create_button(window, &error_btn_bounds, p!("Error Demo"));

        // Create "Alert Demo" button
        let alert_btn_bounds = Rect::new(180, 160, 200, 280);
        self.alert_demo_btn = ctx.create_button(window, &alert_btn_bounds, p!("Alert Demo"));

        // Create "Beep on click" checkbox
        let beep_bounds = Rect::new(210, 20, 230, 160);
        self.beep_checkbox = ctx.create_checkbox(window, &beep_bounds, p!("Beep on click"), true);

        // Create radio buttons for beep duration
        let short_bounds = Rect::new(235, 20, 255, 100);
        self.beep_short = ctx.create_radio_button(window, &short_bounds, p!("Short"), true);

        let medium_bounds = Rect::new(235, 110, 255, 200);
        self.beep_medium = ctx.create_radio_button(window, &medium_bounds, p!("Medium"), false);

        let long_bounds = Rect::new(235, 210, 255, 280);
        self.beep_long = ctx.create_radio_button(window, &long_bounds, p!("Long"), false);

        // Create a scroll bar (vertical, on the right side)
        let scroll_bounds = Rect::new(260, 300, 280, 460);
        self.volume_scroll = ctx.create_scroll_bar(window, &scroll_bounds, 50, 0, 100);

        // Create a popup menu for color selection from CNTL resource.
        // Popup menus require resource-based creation via GetNewControl.
        // First, insert the menu into the hierarchical menu list (not menu bar).
        unsafe {
            let menu_handle = mac_toolbox_core::sys::GetMenu(200);
            if !menu_handle.is_null() {
                mac_toolbox_core::sys::InsertMenu(menu_handle, -1);
            }
        }
        // Now create the control from the CNTL resource
        self.color_popup = ctx.create_control_from_resource(COLOR_POPUP_CNTL, window);

        // Debug: beep and ensure the control is visible
        if let Some(ref popup) = self.color_popup {
            sys_beep(1); // One beep = control created successfully
            popup.show(); // Explicitly show the control
            popup.draw(); // Force redraw
        } else {
            sys_beep(30); // Long beep = control creation failed
        }

        // Create a text input field for name entry
        // Position it below the color popup
        let text_bounds = Rect::new(80, 20, 100, 200);
        self.name_field = ctx.create_text_field(window, &text_bounds, p!("Enter name"));
    }

    /// Get the beep duration based on which radio button is selected.
    fn get_beep_duration(&self) -> i16 {
        if self.beep_medium.as_ref().map_or(false, |c| c.is_checked()) {
            10
        } else if self.beep_long.as_ref().map_or(false, |c| c.is_checked()) {
            30
        } else {
            1 // Short (default)
        }
    }

    /// Select a radio button and deselect the others.
    fn select_radio(&mut self, selected: ControlId) {
        // Deselect all radio buttons
        if let Some(ref c) = self.beep_short {
            c.set_value(0);
        }
        if let Some(ref c) = self.beep_medium {
            c.set_value(0);
        }
        if let Some(ref c) = self.beep_long {
            c.set_value(0);
        }
        // Select the clicked one
        selected.set_value(1);
    }

    /// Handle a click in a control.
    fn handle_control_click(
        &mut self,
        control: ControlId,
        part: i16,
        point: mac_toolbox_core::quickdraw::Point,
        ctx: &mut EventContext,
    ) {
        use mac_toolbox_core::controls::part_code;

        // Popup menus need special handling - port must be set before TrackControl
        if self.color_popup == control {
            // Debug: beep [part] times to show what FindControl returned
            for _ in 0..part {
                sys_beep(1);
            }

            // Ensure port is set for popup menu CDEF
            if let Some(ref window) = self.main_window {
                let _port = ctx.set_port(window);
            }
            // TrackControl handles the entire popup menu interaction
            let hit_part = control.track(point);

            // Debug: long beep after TrackControl completes
            sys_beep(10);

            // Debug: beep [hit_part] times to show what TrackControl returned
            for _ in 0..hit_part {
                sys_beep(1);
            }

            if hit_part != 0 {
                // Menu item was selected, value is now updated
                let _selected = control.value();
                // Could handle specific menu selections here
            }
            return;
        }

        // Track the control - returns part if released inside, 0 if outside
        let hit_part = control.track(point);
        if hit_part == 0 {
            return; // Mouse released outside control
        }

        // Determine which control was clicked using PartialEq
        if self.error_demo_btn == control {
            // Check if beep checkbox is checked
            if self
                .beep_checkbox
                .as_ref()
                .map_or(false, |c| c.is_checked())
            {
                sys_beep(self.get_beep_duration());
            }
            self.show_error_demo(ctx);
        } else if self.alert_demo_btn == control {
            if self
                .beep_checkbox
                .as_ref()
                .map_or(false, |c| c.is_checked())
            {
                sys_beep(self.get_beep_duration());
            }
            self.show_save_alert(ctx);
        } else if self.beep_checkbox == control {
            // Toggle the checkbox
            control.toggle();
        } else if self.beep_short == control
            || self.beep_medium == control
            || self.beep_long == control
        {
            // Radio button clicked - select it and deselect others
            self.select_radio(control);
        } else if self.volume_scroll == control {
            // Scroll bar interaction - handle based on which part was hit
            match part {
                part_code::UP_BUTTON => {
                    // Decrease value by 1
                    let val = control.value().saturating_sub(1);
                    control.set_value(val.max(control.min()));
                }
                part_code::DOWN_BUTTON => {
                    // Increase value by 1
                    let val = control.value().saturating_add(1);
                    control.set_value(val.min(control.max()));
                }
                part_code::PAGE_UP => {
                    // Decrease value by 10
                    let val = control.value().saturating_sub(10);
                    control.set_value(val.max(control.min()));
                }
                part_code::PAGE_DOWN => {
                    // Increase value by 10
                    let val = control.value().saturating_add(10);
                    control.set_value(val.min(control.max()));
                }
                _ => {
                    // Thumb drag or other - value already updated by TrackControl
                }
            }
        } else if self.color_popup == control {
            // Popup menu - TrackControl already handled the menu interaction
            // The control's value now reflects the selected item (1-based)
            // We could do something with the selection here if needed
            let _selected = control.value();
            // For demo purposes, just let it update visually
        }
    }

    fn draw_main_window(&self, window: &impl Window, ctx: &mut EventContext) {
        let pen = ctx.set_port(window);
        let bounds = Rect::new(0, 0, 300, 480);
        pen.erase_rect(&bounds);

        // Draw title
        pen.move_to(20, 30);
        pen.draw_string(p!("All Resources Demo"));

        // Draw status using runtime-loaded string
        pen.move_to(20, 60);
        pen.draw_string(p!("Status: "));

        // Load and display status string from resource fork
        let mut status_buf = mac_toolbox_core::strings::Pstr255::new();
        StatusStrings::Ready.load_into(&mut status_buf);
        pen.draw_string(&status_buf);

        // Instructions
        pen.move_to(20, 100);
        pen.draw_string(p!("Use buttons below or menu commands:"));
        pen.move_to(20, 120);
        pen.draw_string(p!("File > Error Demo: Show STR# strings"));
        pen.move_to(20, 140);
        pen.draw_string(p!("File > Alert Demo: Show save alert"));
        pen.move_to(20, 160);
        pen.draw_string(p!("Window menu: Toggle palette/prefs"));

        // Draw current error if one is set (from Error Demo)
        if let Some(error) = self.current_error {
            pen.move_to(20, 270);
            pen.draw_string(p!("Current error: "));
            // Load error string using get_pstr() - exercises memcpy when returning Pstr255
            let err_str = error.get_pstr();
            pen.draw_string(&err_str);
        }

        // Draw text field label and frame
        pen.move_to(20, 75);
        pen.draw_string(p!("Name:"));

        // Draw frame around text field (bounds are 80, 20, 100, 200)
        let text_frame = Rect::new(79, 19, 101, 201);
        pen.frame_rect(&text_frame);

        // Update the TextEdit display
        if let Some(ref field) = self.name_field {
            let view_rect = Rect::new(80, 20, 100, 200);
            field.update(&view_rect);
        }

        // Draw controls (buttons and checkbox)
        window.draw_controls();
    }

    fn draw_palette(&self, window: &impl Window, ctx: &mut EventContext) {
        let port = ctx.set_port(window);
        let bounds = Rect::new(0, 0, 200, 90);
        port.erase_rect(&bounds);

        port.move_to(10, 20);
        port.draw_string(p!("Tool Palette"));
        port.move_to(10, 40);
        port.draw_string(p!("(from WIND resource)"));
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

        // Redraw main window to show the new error message
        // (draw_main_window handles displaying current_error)
        if let Some(ref handle) = self.main_window {
            self.draw_main_window(handle, ctx);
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
        if let Some(handle) = self.palette_window.take() {
            // Hide palette by closing it (consumes the WindowHandle)
            ctx.close_window(handle);
        } else {
            // Create palette from WIND resource template using type-safe API
            if let Some(handle) = ctx.create_window_from_template(AppWindows::Palette) {
                handle.show();
                self.palette_window = Some(handle);
            }
        }
    }

    fn toggle_preferences(&mut self, ctx: &mut EventContext) {
        if let Some(handle) = self.prefs_window.take() {
            // Hide preferences by closing it (consumes the WindowHandle)
            ctx.close_window(handle);
        } else {
            // Create preferences from WIND resource template
            if let Some(handle) = ctx.create_window_from_template(AppWindows::Preferences) {
                handle.show();
                self.prefs_window = Some(handle);
            }
        }
    }

    /// Close a specific window by id, returning true if it was the main window.
    fn close_window_by_id(&mut self, id: WindowId, ctx: &mut EventContext) -> bool {
        // Check if it's the palette window
        if self.palette_window == id {
            ctx.close_window(self.palette_window.take().unwrap());
            return false;
        }

        // Check if it's the prefs window
        if self.prefs_window == id {
            ctx.close_window(self.prefs_window.take().unwrap());
            return false;
        }

        // Check if it's the main window - quit the app
        if self.main_window == id {
            // Controls are auto-disposed when their window closes.
            // Clear our references to prevent use-after-close.
            self.error_demo_btn = None;
            self.alert_demo_btn = None;
            self.beep_checkbox = None;
            self.beep_short = None;
            self.beep_medium = None;
            self.beep_long = None;
            self.volume_scroll = None;
            self.color_popup = None;
            // TextEdit needs explicit disposal (via Drop) before window closes
            self.name_field = None;

            ctx.close_window(self.main_window.take().unwrap());
            return true;
        }

        false
    }
}

// ============================================================================
// Application Trait Implementation
// ============================================================================

impl Application<MenuSelection> for ResourceApp {
    fn started(&mut self, ctx: &mut EventContext) {
        // Create main window from template using type-safe API
        if let Some(handle) = ctx.create_window_from_template(AppWindows::Main) {
            handle.show();
            // Create controls before drawing (controls need the window to exist)
            self.create_main_controls(&handle, ctx);
            self.draw_main_window(&handle, ctx);
            self.main_window = Some(handle);
        }

        self.running = true;
    }

    fn should_quit(&self) -> bool {
        !self.running
    }

    fn mouse_down(&mut self, event: MouseEvent, ctx: &mut EventContext) {
        let part = event.find_window();

        // Check for control clicks in the main window's content area
        if let WindowPart::Content(id) = part {
            if self.main_window == id {
                // Set port and convert global mouse location to local coordinates
                let _port = ctx.set_port(&id);
                let local_pt = event.location().to_local();

                // Check if click is in the text field area (top=80, left=20, bottom=100, right=200)
                let in_text_field = local_pt.v() >= 80
                    && local_pt.v() <= 100
                    && local_pt.h() >= 20
                    && local_pt.h() <= 200;
                if in_text_field {
                    if let Some(ref field) = self.name_field {
                        // Handle click with shift for extending selection
                        let extend = event.modifiers().shift();
                        field.click(local_pt, extend);
                        return;
                    }
                }

                // Check if a control was hit
                if let Some(hit) = ctx.find_control(&id, local_pt) {
                    self.handle_control_click(hit.control, hit.part, local_pt, ctx);
                    return;
                }
            }
        }

        match part.default_behavior(&event, &ctx.drag_bounds()) {
            DefaultBehaviorResult::CloseRequested(id) => {
                // Close the window by its id
                if self.close_window_by_id(id, ctx) {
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
            return;
        }

        // Send key to the text field if it exists (filtered for single-line)
        if let Some(ref field) = self.name_field {
            field.key_filtered(event.char_code());
        }
    }

    fn auto_key(&mut self, event: KeyEvent, _ctx: &mut EventContext) {
        // Handle key repeat for the text field
        if let Some(ref field) = self.name_field {
            field.key_filtered(event.char_code());
        }
    }

    fn update(&mut self, id: WindowId, ctx: &mut EventContext) {
        // Determine which window needs updating and draw it
        // Use PartialEq between Option<WindowHandle> and WindowId for comparison
        if self.main_window == id {
            self.draw_main_window(&id, ctx);
            return;
        }
        if self.palette_window == id {
            self.draw_palette(&id, ctx);
            return;
        }
        // Preferences window has no custom drawing
    }

    fn idle(&mut self, _ctx: &mut EventContext) {
        // Call TEIdle for cursor blinking in the text field
        if let Some(ref field) = self.name_field {
            field.idle();
        }
    }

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
