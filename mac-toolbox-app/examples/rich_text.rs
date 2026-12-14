//! Rich text editor example - demonstrates styled TextEdit with formatting shortcuts.
//!
//! This example shows how to use:
//! 1. `TEStyleNew` for creating styled (rich text) TextEdit fields
//! 2. Keyboard shortcuts for text formatting (Cmd+B, Cmd+I, Cmd+U)
//! 3. Clipboard shortcuts (Cmd+X, Cmd+C, Cmd+V, Cmd+A)
//! 4. Style toggling and continuous style checking
//!
//! Build: just build-app-example rich_text
//! Deploy: just release-app rich_text

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::quickdraw::{
    cursor_id, get_cursor, set_arrow_cursor, set_cursor, CursorHandle, RGBColor,
};
use mac_toolbox_core::textedit::{FaceStyle, StyleMode, TextStyle};
use mac_toolbox_core::windows::Window;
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
}

impl RichTextApp {
    /// Get the editor text bounds (used for both creation and update).
    fn editor_bounds() -> Rect {
        Rect::new(60, 10, 280, 450)
    }

    /// Create the rich text editor in the main window.
    fn create_editor(&mut self, window: &WindowHandle, ctx: &mut Ctx) {
        let bounds = Self::editor_bounds();

        // Create a styled (rich text) TextEdit field
        self.editor = ctx.get::<TextEdit>().create_rich_field(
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
            editor.set_selection(0, 31);
            editor.toggle_bold();
            let len = editor.len() as i32;
            editor.set_selection(len, len);
        }
    }

    fn draw_main_window(&self, window: &impl Window, ctx: &mut Ctx) {
        let mut windows = ctx.get::<WindowManager>();
        let pen = windows.set_port(window);
        let bounds = Rect::new(0, 0, 300, 460);
        pen.erase_rect(&bounds);

        pen.move_to(10, 20);
        pen.draw_string(p!("Rich Text Editor - Use Format menu or shortcuts"));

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

        let frame = Rect::new(59, 9, 281, 451);
        pen.frame_rect(&frame);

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
    fn close_main_window(&mut self, ctx: &mut Ctx) {
        self.editor = None;
        if let Some(window) = self.main_window.take() {
            ctx.get::<WindowManager>().close(window);
        }
    }

    /// Adjust the cursor based on mouse position.
    fn adjust_cursor(&mut self, ctx: &mut Ctx) {
        let Some(ref window) = self.main_window else {
            return;
        };
        let Some(ref ibeam) = self.ibeam_cursor else {
            return;
        };

        let _ = ctx.get::<WindowManager>().set_port(window);
        let mouse_pos = get_mouse();

        let bounds = Self::editor_bounds();
        let in_editor = mouse_pos.v() >= bounds.top()
            && mouse_pos.v() <= bounds.bottom()
            && mouse_pos.h() >= bounds.left()
            && mouse_pos.h() <= bounds.right();

        if in_editor && !self.cursor_is_ibeam {
            set_cursor(ibeam);
            self.cursor_is_ibeam = true;
        } else if !in_editor && self.cursor_is_ibeam {
            set_arrow_cursor();
            self.cursor_is_ibeam = false;
        }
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
                FileMenu::New => {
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
                    return Command::Quit;
                }
                FileMenu::Quit => return Command::Quit,
            },

            MenuSelection::Edit(item) => {
                if let Some(ref editor) = self.editor {
                    match item {
                        EditMenu::Undo => sys_beep(1),
                        EditMenu::Cut => editor.cut(),
                        EditMenu::Copy => editor.copy(),
                        EditMenu::Paste => editor.paste(),
                        EditMenu::SelectAll => editor.select_all(),
                    }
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
                    if let Some(ref window) = self.main_window {
                        self.draw_main_window(window, ctx);
                    }
                }
            }
        }
        Command::None
    }
}

// ============================================================================
// Application Trait Implementation
// ============================================================================

impl Application for RichTextApp {
    fn new() -> Self {
        Self {
            main_window: None,
            editor: None,
            ibeam_cursor: None,
            cursor_is_ibeam: false,
        }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        ctx.get::<MenuManager>().setup::<MenuSelection>();

        self.ibeam_cursor = get_cursor(cursor_id::I_BEAM);

        if let Some(handle) = ctx.get::<WindowManager>().create_from_template(AppWindows::Main) {
            handle.show();
            self.create_editor(&handle, ctx);
            self.draw_main_window(&handle, ctx);
            self.main_window = Some(handle);
        }
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            Event::Update(id) => {
                if self.main_window.as_ref().map(|w| w.id()) == Some(id) {
                    self.draw_main_window(&id, ctx);
                }
                Command::None
            }

            Event::MouseDown(event) => {
                let part = event.find_window();

                if let WindowPart::Content(id) = part {
                    if self.main_window.as_ref().map(|w| w.id()) == Some(id) {
                        let _ = ctx.get::<WindowManager>().set_port(&id);
                        let local_pt = event.location().to_local();

                        let bounds = Self::editor_bounds();
                        let in_editor = local_pt.v() >= bounds.top()
                            && local_pt.v() <= bounds.bottom()
                            && local_pt.h() >= bounds.left()
                            && local_pt.h() <= bounds.right();

                        if in_editor {
                            if let Some(ref editor) = self.editor {
                                let extend = event.modifiers().shift();
                                editor.click(local_pt, extend);
                                self.draw_main_window(&id, ctx);
                                return Command::None;
                            }
                        }
                    }
                }

                match part.default_behavior(&event, &ctx.drag_bounds()) {
                    DefaultBehaviorResult::CloseRequested(id) => {
                        if self.main_window.as_ref().map(|w| w.id()) == Some(id) {
                            self.close_main_window(ctx);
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
                if event.is_escape() {
                    return Command::Quit;
                }

                if let Some(ref editor) = self.editor {
                    if editor.handle_shortcut(&event) {
                        if let Some(ref window) = self.main_window {
                            self.draw_main_window(window, ctx);
                        }
                        return Command::None;
                    }

                    editor.key(event.char_code());

                    if let Some(ref window) = self.main_window {
                        self.draw_main_window(window, ctx);
                    }
                }
                Command::None
            }

            Event::AutoKey(event) => {
                if let Some(ref editor) = self.editor {
                    if !event.modifiers().command() {
                        editor.key(event.char_code());

                        if let Some(ref window) = self.main_window {
                            self.draw_main_window(window, ctx);
                        }
                    }
                }
                Command::None
            }

            _ => Command::None,
        }
    }

    fn idle(&mut self, ctx: &mut Ctx) {
        if let Some(ref editor) = self.editor {
            editor.idle();
        }
        self.adjust_cursor(ctx);
    }
}

// ============================================================================
// Entry Point
// ============================================================================

#[mac_main]
fn main() {
    AppBuilder::new().standard().run::<RichTextApp>();
}
