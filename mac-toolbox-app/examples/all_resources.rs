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
//! Build: just build-app-example all_resources
//! Deploy: just release-app all_resources

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::controls::{ControlHandle, ControlId};
use mac_toolbox_core::events::{event_mask, flush_events};
use mac_toolbox_core::quickdraw::Rect;
use mac_toolbox_core::textedit::TextEditHandle;
use mac_toolbox_core::windows::{Window, WindowId};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::*;

// ============================================================================
// String Resources - STR# with runtime loading
// ============================================================================

/// Error messages loaded from resource fork at runtime.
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
#[resource(CNTL, id = 128)]
const COLOR_POPUP_CNTL: ControlResource = control! {
    bounds: [140, 20, 170, 200],
    value: 1,
    visible: true,
    max: 0,
    min: 200,
    proc_id: 1008,
    ref_con: 0x00C80000,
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

/// Save changes alert.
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

/// Error display alert.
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
    current_error: Option<ErrorStrings>,
}

impl ResourceApp {
    /// Create controls in the main window.
    fn create_main_controls(&mut self, window: &WindowHandle, ctx: &mut Ctx) {
        let windows = ctx.get::<WindowManager>();

        // Create "Error Demo" button
        let error_btn_bounds = Rect::new(180, 20, 200, 140);
        self.error_demo_btn = windows.create_button(window, &error_btn_bounds, p!("Error Demo"));

        // Create "Alert Demo" button
        let alert_btn_bounds = Rect::new(180, 160, 200, 280);
        self.alert_demo_btn = windows.create_button(window, &alert_btn_bounds, p!("Alert Demo"));

        // Create "Beep on click" checkbox
        let beep_bounds = Rect::new(210, 20, 230, 160);
        self.beep_checkbox = windows.create_checkbox(window, &beep_bounds, p!("Beep on click"), true);

        // Create radio buttons for beep duration
        let short_bounds = Rect::new(235, 20, 255, 100);
        self.beep_short = windows.create_radio_button(window, &short_bounds, p!("Short"), true);

        let medium_bounds = Rect::new(235, 110, 255, 200);
        self.beep_medium = windows.create_radio_button(window, &medium_bounds, p!("Medium"), false);

        let long_bounds = Rect::new(235, 210, 255, 280);
        self.beep_long = windows.create_radio_button(window, &long_bounds, p!("Long"), false);

        // Create a scroll bar (vertical, on the right side)
        let scroll_bounds = Rect::new(260, 300, 280, 460);
        self.volume_scroll = windows.create_scroll_bar(window, &scroll_bounds, 50, 0, 100);

        // Create a popup menu for color selection from CNTL resource. The
        // menu it shows must be in the menu list first, outside the menu bar.
        if let Some(colors) = mac_toolbox_core::menus::Menu::from_resource(ResourceId::new(200)) {
            colors.insert_as_popup();
        }
        // Now create the control from the CNTL resource
        self.color_popup = windows.create_control_from_resource(COLOR_POPUP_CNTL, window);

        // Debug: beep and ensure the control is visible
        if let Some(ref popup) = self.color_popup {
            sys_beep(1);
            popup.show();
            popup.draw();
        } else {
            sys_beep(30);
        }

        // Create a text input field for name entry
        let text_bounds = Rect::new(80, 20, 100, 200);
        self.name_field = ctx.get::<TextEdit>().create_field(window, &text_bounds, p!("Enter name"));
    }

    /// Get the beep duration based on which radio button is selected.
    fn get_beep_duration(&self) -> i16 {
        if self.beep_medium.as_ref().map_or(false, |c| c.is_checked()) {
            10
        } else if self.beep_long.as_ref().map_or(false, |c| c.is_checked()) {
            30
        } else {
            1
        }
    }

    /// Select a radio button and deselect the others.
    fn select_radio(&mut self, selected: ControlId) {
        if let Some(ref c) = self.beep_short {
            c.set_value(0);
        }
        if let Some(ref c) = self.beep_medium {
            c.set_value(0);
        }
        if let Some(ref c) = self.beep_long {
            c.set_value(0);
        }
        selected.set_value(1);
    }

    /// Handle a click in a control.
    fn handle_control_click(
        &mut self,
        control: ControlId,
        part: i16,
        point: Point,
        ctx: &mut Ctx,
    ) {
        use mac_toolbox_core::controls::part_code;

        // Popup menus need special handling
        if self.color_popup == control {
            for _ in 0..part {
                sys_beep(1);
            }
            if let Some(ref window) = self.main_window {
                let _ = ctx.get::<WindowManager>().set_port(window);
            }
            let hit_part = control.track(point);
            sys_beep(10);
            for _ in 0..hit_part {
                sys_beep(1);
            }
            if hit_part != 0 {
                let _selected = control.value();
            }
            return;
        }

        let hit_part = control.track(point);
        if hit_part == 0 {
            return;
        }

        if self.error_demo_btn == control {
            if self.beep_checkbox.as_ref().map_or(false, |c| c.is_checked()) {
                sys_beep(self.get_beep_duration());
            }
            self.show_error_demo(ctx);
        } else if self.alert_demo_btn == control {
            if self.beep_checkbox.as_ref().map_or(false, |c| c.is_checked()) {
                sys_beep(self.get_beep_duration());
            }
            self.show_save_alert(ctx);
        } else if self.beep_checkbox == control {
            control.toggle();
        } else if self.beep_short == control
            || self.beep_medium == control
            || self.beep_long == control
        {
            self.select_radio(control);
        } else if self.volume_scroll == control {
            match part {
                part_code::UP_BUTTON => {
                    let val = control.value().saturating_sub(1);
                    control.set_value(val.max(control.min()));
                }
                part_code::DOWN_BUTTON => {
                    let val = control.value().saturating_add(1);
                    control.set_value(val.min(control.max()));
                }
                part_code::PAGE_UP => {
                    let val = control.value().saturating_sub(10);
                    control.set_value(val.max(control.min()));
                }
                part_code::PAGE_DOWN => {
                    let val = control.value().saturating_add(10);
                    control.set_value(val.min(control.max()));
                }
                _ => {}
            }
        } else if self.color_popup == control {
            let _selected = control.value();
        }
    }

    fn draw_main_window(&self, window: &impl Window, ctx: &mut Ctx) {
        let mut windows = ctx.get::<WindowManager>();
        let pen = windows.set_port(window);
        let bounds = Rect::new(0, 0, 300, 480);
        pen.erase_rect(&bounds);

        pen.move_to(20, 30);
        pen.draw_string(p!("All Resources Demo"));

        pen.move_to(20, 60);
        pen.draw_string(p!("Status: "));

        let mut status_buf = mac_toolbox_core::strings::Pstr255::new();
        StatusStrings::Ready.load_into(&mut status_buf);
        pen.draw_string(&status_buf);

        pen.move_to(20, 100);
        pen.draw_string(p!("Use buttons below or menu commands:"));
        pen.move_to(20, 120);
        pen.draw_string(p!("File > Error Demo: Show STR# strings"));
        pen.move_to(20, 140);
        pen.draw_string(p!("File > Alert Demo: Show save alert"));
        pen.move_to(20, 160);
        pen.draw_string(p!("Window menu: Toggle palette/prefs"));

        if let Some(error) = self.current_error {
            pen.move_to(20, 270);
            pen.draw_string(p!("Current error: "));
            let err_str = error.get_pstr();
            pen.draw_string(&err_str);
        }

        pen.move_to(20, 75);
        pen.draw_string(p!("Name:"));

        let text_frame = Rect::new(79, 19, 101, 201);
        pen.frame_rect(&text_frame);

        if let Some(ref field) = self.name_field {
            let view_rect = Rect::new(80, 20, 100, 200);
            field.update(&view_rect);
        }

        window.draw_controls();
    }

    fn draw_palette(&self, window: &impl Window, ctx: &mut Ctx) {
        let mut windows = ctx.get::<WindowManager>();
        let port = windows.set_port(window);
        let bounds = Rect::new(0, 0, 200, 90);
        port.erase_rect(&bounds);

        port.move_to(10, 20);
        port.draw_string(p!("Tool Palette"));
        port.move_to(10, 40);
        port.draw_string(p!("(from WIND resource)"));
    }

    fn show_error_demo(&mut self, ctx: &mut Ctx) {
        let next_error = match self.current_error {
            None => ErrorStrings::FileNotFound,
            Some(ErrorStrings::FileNotFound) => ErrorStrings::PermissionDenied,
            Some(ErrorStrings::PermissionDenied) => ErrorStrings::DiskFull,
            Some(ErrorStrings::DiskFull) => ErrorStrings::Unknown,
            Some(ErrorStrings::Unknown) => ErrorStrings::FileNotFound,
        };
        self.current_error = Some(next_error);

        if let Some(ref handle) = self.main_window {
            self.draw_main_window(handle, ctx);
        }

        flush_events(event_mask::MOUSE_UP_MASK, 0);

        match ctx.get::<DialogManager>().stop::<ErrorAlert>() {
            Some(ErrorAlert::Ok) => {}
            None => {}
        }
    }

    fn show_save_alert(&mut self, ctx: &mut Ctx) {
        match ctx.get::<DialogManager>().note::<SaveChangesAlert>() {
            Some(SaveChangesAlert::Save) => {
                sys_beep(3);
            }
            Some(SaveChangesAlert::DontSave) => {
                sys_beep(1);
            }
            Some(SaveChangesAlert::Cancel) => {}
            None => {}
        }
    }

    fn toggle_palette(&mut self, ctx: &mut Ctx) {
        if let Some(handle) = self.palette_window.take() {
            ctx.get::<WindowManager>().close(handle);
        } else {
            if let Some(handle) = ctx.get::<WindowManager>().create_from_template(AppWindows::Palette) {
                handle.show();
                self.palette_window = Some(handle);
            }
        }
    }

    fn toggle_preferences(&mut self, ctx: &mut Ctx) {
        if let Some(handle) = self.prefs_window.take() {
            ctx.get::<WindowManager>().close(handle);
        } else {
            if let Some(handle) = ctx.get::<WindowManager>().create_from_template(AppWindows::Preferences) {
                handle.show();
                self.prefs_window = Some(handle);
            }
        }
    }

    /// Close a specific window by id, returning true if it was the main window.
    fn close_window_by_id(&mut self, id: WindowId, ctx: &mut Ctx) -> bool {
        if self.palette_window.as_ref().map(|w| w.id()) == Some(id) {
            ctx.get::<WindowManager>().close(self.palette_window.take().unwrap());
            return false;
        }

        if self.prefs_window.as_ref().map(|w| w.id()) == Some(id) {
            ctx.get::<WindowManager>().close(self.prefs_window.take().unwrap());
            return false;
        }

        if self.main_window.as_ref().map(|w| w.id()) == Some(id) {
            self.error_demo_btn = None;
            self.alert_demo_btn = None;
            self.beep_checkbox = None;
            self.beep_short = None;
            self.beep_medium = None;
            self.beep_long = None;
            self.volume_scroll = None;
            self.color_popup = None;
            self.name_field = None;

            ctx.get::<WindowManager>().close(self.main_window.take().unwrap());
            return true;
        }

        false
    }

    fn handle_menu(&mut self, sel: MenuSelection, ctx: &mut Ctx) -> Command {
        match sel {
            MenuSelection::Apple(item) => match item {
                AppleMenu::About => {
                    let _ = ctx.get::<DialogManager>().modal::<AboutDialog>();
                }
                AppleMenu::_DAs => {}
            },

            MenuSelection::File(item) => match item {
                FileMenu::New => sys_beep(1),
                FileMenu::Open => sys_beep(2),
                FileMenu::Close => sys_beep(1),
                FileMenu::ErrorDemo => self.show_error_demo(ctx),
                FileMenu::AlertDemo => self.show_save_alert(ctx),
                FileMenu::Quit => return Command::Quit,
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
        Command::None
    }
}

// ============================================================================
// Application Trait Implementation
// ============================================================================

impl Application for ResourceApp {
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
            current_error: None,
        }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        // Set up menus
        ctx.get::<MenuManager>().setup::<MenuSelection>();

        // Create main window from template
        if let Some(handle) = ctx.get::<WindowManager>().create_from_template(AppWindows::Main) {
            handle.show();
            self.create_main_controls(&handle, ctx);
            self.draw_main_window(&handle, ctx);
            self.main_window = Some(handle);
        }
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            Event::Update(id) => {
                if self.main_window.as_ref().map(|w| w.id()) == Some(id) {
                    self.draw_main_window(&id, ctx);
                } else if self.palette_window.as_ref().map(|w| w.id()) == Some(id) {
                    self.draw_palette(&id, ctx);
                }
                Command::None
            }

            Event::MouseDown(event) => {
                let part = event.find_window();

                // Check for control clicks in the main window's content area
                if let WindowPart::Content(id) = part {
                    if self.main_window.as_ref().map(|w| w.id()) == Some(id) {
                        let _ = ctx.get::<WindowManager>().set_port(&id);
                        let local_pt = event.location().to_local();

                        // Check if click is in the text field area
                        let in_text_field = local_pt.v() >= 80
                            && local_pt.v() <= 100
                            && local_pt.h() >= 20
                            && local_pt.h() <= 200;
                        if in_text_field {
                            if let Some(ref field) = self.name_field {
                                let extend = event.modifiers().shift();
                                field.click(local_pt, extend);
                                return Command::None;
                            }
                        }

                        // Check if a control was hit
                        if let Some(hit) = ctx.get::<WindowManager>().find_control(&id, local_pt) {
                            self.handle_control_click(hit.control, hit.part, local_pt, ctx);
                            return Command::None;
                        }
                    }
                }

                match part.default_behavior(&event, &ctx.drag_bounds()) {
                    DefaultBehaviorResult::CloseRequested(id) => {
                        if self.close_window_by_id(id, ctx) {
                            return Command::Quit;
                        }
                    }
                    DefaultBehaviorResult::None => {}
                }
                Command::None
            }

            Event::MenuSelect(raw) => {
                if let Some(sel) = raw.as_menu::<MenuSelection>() {
                    return self.handle_menu(sel, ctx);
                }
                Command::None
            }

            Event::KeyDown(event) => {
                if event.is_escape() || (event.modifiers().command() && event.char_code() == b'q') {
                    return Command::Quit;
                }
                if let Some(ref field) = self.name_field {
                    field.key_filtered(event.char_code());
                }
                Command::None
            }

            Event::AutoKey(event) => {
                if let Some(ref field) = self.name_field {
                    field.key_filtered(event.char_code());
                }
                Command::None
            }

            _ => Command::None,
        }
    }

    fn idle(&mut self, _ctx: &mut Ctx) {
        if let Some(ref field) = self.name_field {
            field.idle();
        }
    }
}

// ============================================================================
// Entry Point
// ============================================================================

#[mac_main]
fn main() {
    AppBuilder::new().standard().run::<ResourceApp>();
}
