//! Rich text editor example - demonstrates styled TextEdit with formatting shortcuts.
//!
//! This example shows how to use:
//! 1. `TEStyleNew` for creating styled (rich text) TextEdit fields
//! 2. Keyboard shortcuts for text formatting (Cmd+B, Cmd+I, Cmd+U)
//! 3. Clipboard shortcuts (Cmd+X, Cmd+C, Cmd+V, Cmd+A)
//! 4. Style toggling and continuous style checking
//!
//! Build: just build-example rich_text
//! Deploy: just release rich_text

#![no_std]
#![no_main]

use mac_toolbox::prelude::*;
use mac_toolbox::prelude::app::*;
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::{menu_bar_rsrc, menu_rsrc, modal_dialog_rsrc, window_rsrc};

// ============================================================================
// Window Template
// ============================================================================

#[window_rsrc(base_id = 128)]
pub enum AppWindows {
    /// Main rich text editor window
    #[wind(bounds = [40, 20, 340, 480], title = "Rich Text Editor", proc = ZoomDoc)]
    Main,
}

// ============================================================================
// Menu Definitions
// ============================================================================

/// Apple menu (ID 128)
#[menu_rsrc(id = 128, title = "\x14")]
pub enum AppleMenu {
    #[item("About Rich Text Editor...")]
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
    #[separator]
    #[item("Select All", cmd = 'A')]
    SelectAll,
}

/// Format menu (ID 131) - text styling commands
#[menu_rsrc(id = 131, title = "Format")]
pub enum FormatMenu {
    #[item("Bold", cmd = 'B')]
    Bold,
    #[item("Italic", cmd = 'I')]
    Italic,
    #[item("Underline", cmd = 'U')]
    Underline,
    #[separator]
    #[item("Plain Text")]
    Plain,
    #[separator]
    #[item("Red Text")]
    Red,
    #[item("Green Text")]
    Green,
    #[item("Blue Text")]
    Blue,
    #[item("Black Text")]
    Black,
}

// ============================================================================
// Menu Bar
// ============================================================================

#[menu_bar_rsrc]
pub enum MenuSelection {
    Apple(AppleMenu),
    File(FileMenu),
    Edit(EditMenu),
    Format(FormatMenu),
}

// ============================================================================
// About Dialog
// ============================================================================

#[modal_dialog_rsrc(
    id = 256,
    bounds = [80, 140, 220, 480],
    title = "About Rich Text Editor",
    items = [
        static_text(bounds = [10, 60, 26, 300], "Rich Text Editor"),
        static_text(bounds = [30, 60, 46, 300], "Version 1.0"),
        static_text(bounds = [60, 10, 100, 330], "Demonstrates styled TextEdit with bold, italic, underline formatting and keyboard shortcuts."),
    ]
)]
enum AboutDialog {
    #[button(bounds = [110, 120, 134, 200], text = "OK")]
    Ok,
}

// ============================================================================
// Application State
// ============================================================================

struct RichTextApp {
    main_window: Option<WindowHandle>,
    editor: Option<TextEditHandle>,
    ibeam_cursor: Option<CursorHandle>,
    cursor_is_ibeam: bool,
    running: bool,
}

impl RichTextApp {
    fn new() -> Self {
        Self {
            main_window: None,
            editor: None,
            ibeam_cursor: None,
            cursor_is_ibeam: false,
            running: false,
        }
    }

    /// Get the editor text bounds (used for both creation and update).
    fn editor_bounds() -> Rect {
        // Leave space for header text and margin
        Rect::new(60, 10, 280, 450)
    }

    /// Create the rich text editor in the main window.
    fn create_editor(&mut self, window: &WindowHandle, ctx: &mut EventContext) {
        let bounds = Self::editor_bounds();

        // Create a styled (rich text) TextEdit field
        // Use m!() macro for compile-time UTF-8 to MacRoman conversion
        self.editor = ctx.create_rich_text_field(
            window,
            &bounds,
            m!("Welcome to the Rich Text Editor!\r\r\
                Try these keyboard shortcuts:\r\
                - Cmd+B: Toggle Bold\r\
                - Cmd+I: Toggle Italic\r\
                - Cmd+U: Toggle Underline\r\
                - Cmd+A: Select All\r\
                - Cmd+X/C/V: Cut/Copy/Paste\r\r\
                Select some text and try the Format menu!"),
        );

        // Set initial styling for the welcome text
        if let Some(ref editor) = self.editor {
            // Make "Welcome" bold - select first 7 characters
            editor.set_selection(0, 31); // "Welcome to the Rich Text Editor!"
            editor.toggle_bold();

            // Move cursor to end
            let len = editor.len() as i32;
            editor.set_selection(len, len);
        }
    }

    fn draw_main_window(&self, window: &impl Window, ctx: &mut EventContext) {
        let pen = ctx.set_port(window);
        let bounds = Rect::new(0, 0, 300, 460);
        pen.erase_rect(&bounds);

        // Draw header
        pen.move_to(10, 20);
        pen.draw_string(p!("Rich Text Editor - Use Format menu or shortcuts"));

        // Draw status line showing current style
        pen.move_to(10, 40);
        if let Some(ref editor) = self.editor {
            let (continuous, style) = editor.get_style();
            if continuous {
                pen.draw_string(p!("Style: "));
                if style.is_bold() {
                    pen.draw_string(p!("Bold "));
                }
                if style.is_italic() {
                    pen.draw_string(p!("Italic "));
                }
                if style.is_underline() {
                    pen.draw_string(p!("Underline "));
                }
                if !style.is_bold() && !style.is_italic() && !style.is_underline() {
                    pen.draw_string(p!("Plain"));
                }
            } else {
                pen.draw_string(p!("Style: (mixed)"));
            }
        }

        // Draw frame around text editor
        let frame = Rect::new(59, 9, 281, 451);
        pen.frame_rect(&frame);

        // Update the TextEdit display
        if let Some(ref editor) = self.editor {
            editor.update(&Self::editor_bounds());
        }
    }

    /// Apply a text color to the current selection.
    fn apply_color(&self, color: RGBColor) {
        if let Some(ref editor) = self.editor {
            let style = TextStyle::new().with_color(color);
            editor.set_style(StyleMode::COLOR, &style, true);
        }
    }

    /// Clear all styling from the current selection.
    fn apply_plain(&self) {
        if let Some(ref editor) = self.editor {
            let style = TextStyle::new()
                .with_face(FaceStyle::NORMAL)
                .with_color(RGBColor::BLACK);
            editor.set_style(StyleMode::FACE | StyleMode::COLOR, &style, true);
        }
    }

    /// Close the main window and clean up.
    fn close_main_window(&mut self, ctx: &mut EventContext) {
        // Dispose TextEdit before closing window
        self.editor = None;

        if let Some(window) = self.main_window.take() {
            ctx.close_window(window);
        }
    }

    /// Adjust the cursor based on mouse position.
    ///
    /// Shows I-beam cursor when over the text editor, arrow cursor elsewhere.
    fn adjust_cursor(&mut self, ctx: &mut EventContext) {
        // Only adjust if we have a window and cursor loaded
        let Some(ref window) = self.main_window else {
            return;
        };
        let Some(ref ibeam) = self.ibeam_cursor else {
            return;
        };

        // Get current mouse position in local coordinates
        let _port = ctx.set_port(window);
        let mouse_pos = get_mouse();

        // Check if mouse is over the text editor area
        let bounds = Self::editor_bounds();
        let in_editor = mouse_pos.v() >= bounds.top()
            && mouse_pos.v() <= bounds.bottom()
            && mouse_pos.h() >= bounds.left()
            && mouse_pos.h() <= bounds.right();

        // Update cursor only if state changed (avoid flicker)
        if in_editor && !self.cursor_is_ibeam {
            set_cursor(ibeam);
            self.cursor_is_ibeam = true;
        } else if !in_editor && self.cursor_is_ibeam {
            set_arrow_cursor();
            self.cursor_is_ibeam = false;
        }
    }
}

// ============================================================================
// Application Trait Implementation
// ============================================================================

impl Application<MenuSelection> for RichTextApp {
    fn started(&mut self, ctx: &mut EventContext) {
        // Load the I-beam cursor for text editing
        self.ibeam_cursor = get_cursor(cursor_id::I_BEAM);

        // Create main window from template
        if let Some(handle) = ctx.create_window_from_template(AppWindows::Main) {
            handle.show();
            self.create_editor(&handle, ctx);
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

        // Check for clicks in the main window's content area
        if let WindowPart::Content(id) = part {
            if self.main_window == id {
                // Set port and convert to local coordinates
                let _port = ctx.set_port(&id);
                let local_pt = event.location().to_local();

                // Check if click is in the text editor area
                let bounds = Self::editor_bounds();
                let in_editor = local_pt.v() >= bounds.top()
                    && local_pt.v() <= bounds.bottom()
                    && local_pt.h() >= bounds.left()
                    && local_pt.h() <= bounds.right();

                if in_editor {
                    if let Some(ref editor) = self.editor {
                        // Handle click with shift for extending selection
                        let extend = event.modifiers().shift();
                        editor.click(local_pt, extend);

                        // Redraw to update style status
                        self.draw_main_window(&id, ctx);
                        return;
                    }
                }
            }
        }

        match part.default_behavior(&event, &ctx.drag_bounds()) {
            DefaultBehaviorResult::CloseRequested(id) => {
                if self.main_window == id {
                    self.close_main_window(ctx);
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
                FileMenu::New => {
                    // Clear the editor and start fresh
                    if let Some(ref editor) = self.editor {
                        editor.set_selection(0, editor.len() as i32);
                        editor.delete();
                        if let Some(ref window) = self.main_window {
                            self.draw_main_window(window, ctx);
                        }
                    }
                }
                FileMenu::Close => {
                    self.close_main_window(ctx);
                    self.running = false;
                }
                FileMenu::Quit => self.running = false,
            },

            MenuSelection::Edit(item) => {
                if let Some(ref editor) = self.editor {
                    match item {
                        EditMenu::Undo => sys_beep(1), // Not implemented
                        EditMenu::Cut => editor.cut(),
                        EditMenu::Copy => editor.copy(),
                        EditMenu::Paste => editor.paste(),
                        EditMenu::SelectAll => editor.select_all(),
                    }
                    // Redraw to show changes
                    if let Some(ref window) = self.main_window {
                        self.draw_main_window(window, ctx);
                    }
                }
            }

            MenuSelection::Format(item) => {
                if let Some(ref editor) = self.editor {
                    match item {
                        FormatMenu::Bold => editor.toggle_bold(),
                        FormatMenu::Italic => editor.toggle_italic(),
                        FormatMenu::Underline => editor.toggle_underline(),
                        FormatMenu::Plain => self.apply_plain(),
                        FormatMenu::Red => self.apply_color(RGBColor::RED),
                        FormatMenu::Green => self.apply_color(RGBColor::GREEN),
                        FormatMenu::Blue => self.apply_color(RGBColor::BLUE),
                        FormatMenu::Black => self.apply_color(RGBColor::BLACK),
                    }
                    // Redraw to update style status
                    if let Some(ref window) = self.main_window {
                        self.draw_main_window(window, ctx);
                    }
                }
            }
        }
    }

    fn key_down(&mut self, event: KeyEvent, ctx: &mut EventContext) {
        // Quit on Escape
        if event.is_escape() {
            self.running = false;
            return;
        }

        if let Some(ref editor) = self.editor {
            // Try handling as a formatting/editing shortcut first
            if editor.handle_shortcut(&event) {
                // Redraw to update style status after formatting change
                if let Some(ref window) = self.main_window {
                    self.draw_main_window(window, ctx);
                }
                return;
            }

            // Not a shortcut - pass to text editor
            editor.key(event.char_code());

            // Redraw to update display
            if let Some(ref window) = self.main_window {
                self.draw_main_window(window, ctx);
            }
        }
    }

    fn auto_key(&mut self, event: KeyEvent, ctx: &mut EventContext) {
        // Handle key repeat for the text editor
        if let Some(ref editor) = self.editor {
            // Don't repeat shortcuts
            if !event.modifiers().command() {
                editor.key(event.char_code());

                if let Some(ref window) = self.main_window {
                    self.draw_main_window(window, ctx);
                }
            }
        }
    }

    fn update(&mut self, id: WindowId, ctx: &mut EventContext) {
        if self.main_window == id {
            self.draw_main_window(&id, ctx);
        }
    }

    fn idle(&mut self, ctx: &mut EventContext) {
        // Call TEIdle for cursor blinking
        if let Some(ref editor) = self.editor {
            editor.idle();
        }

        // Adjust cursor based on mouse position
        self.adjust_cursor(ctx);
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
        .run(RichTextApp::new());
}
