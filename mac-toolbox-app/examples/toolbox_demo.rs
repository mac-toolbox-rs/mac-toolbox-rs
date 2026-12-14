//! Toolbox Demo - one small application for PowerPC and 68k Macs.
//!
//! The same source builds for both classic Mac OS targets:
//!
//! - `powerpc-unknown-macos9`: a PEF application; Toolbox calls are imports
//!   from InterfaceLib.
//! - `m68k-unknown-macosclassic`: a CODE resource; Toolbox calls are A-line
//!   traps. It runs on a Macintosh Plus as well as on a Quadra.
//!
//! It has a menu bar and an About dialog (resources made by the
//! `mac-toolbox-rsrc` macros), a window that draws text and shapes, and it
//! counts clicks and key presses, formatted with `core::fmt`.
//!
//! Two things in it go past plain Toolbox calls, and neither needs `unsafe`
//! here:
//!
//! - A callback. While the mouse is held in the scroll bar the Control
//!   Manager calls the program back, again and again. `track_scroll` takes
//!   an ordinary closure for that; the framework has the one
//!   `extern "pascal"` function behind it (the Pascal convention on 68k, the
//!   C one on PowerPC, where the Toolbox reaches it through a routine
//!   descriptor).
//! - A call with no trap. `files::default_volume` is `GetVInfo`: an import
//!   on PowerPC; on 68k glue code (it fills in a parameter block and calls
//!   `_GetVolInfo`), which the bindings take from the SDK.
//!
//! Build: just build-app-example toolbox_demo        (PowerPC)
//!        just build-app-example-68k toolbox_demo    (68k)

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use core::fmt::Write;

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::compat;
use mac_toolbox_core::controls::ControlHandle;
use mac_toolbox_core::error::OsResult;
use mac_toolbox_core::files::{self, VolumeInfo};
use mac_toolbox_core::os::tick_count;
use mac_toolbox_core::strings::Pstr255;
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::{menu_bar_rsrc, menu_rsrc, modal_dialog_rsrc};

/// The CPU this copy of the program was compiled for.
const CPU: &str = if cfg!(target_arch = "m68k") {
    "68k: a CODE resource, calls are A-line traps"
} else {
    "PowerPC: a PEF fragment, calls are imports"
};

// ============================================================================
// Menus
// ============================================================================

#[menu_rsrc(id = 200, title = "\x14")]
pub enum AppleMenu {
    #[item("About Toolbox Demo...")]
    About,
}

#[menu_rsrc(id = 201, title = "File")]
pub enum FileMenu {
    #[item("Quit", cmd = 'Q')]
    Quit,
}

#[menu_rsrc(id = 202, title = "Demo")]
pub enum DemoMenu {
    #[item("Beep", cmd = 'B')]
    Beep,
    #[item("Reset Counters", cmd = 'R')]
    Reset,
}

#[menu_bar_rsrc]
pub enum MenuSelection {
    Apple(AppleMenu),
    File(FileMenu),
    Demo(DemoMenu),
}

#[modal_dialog_rsrc(
    id = 300,
    bounds = [80, 100, 200, 400],
    title = "About Toolbox Demo",
    items = [
        static_text(bounds = [12, 16, 28, 284], "Toolbox Demo"),
        static_text(bounds = [34, 16, 66, 284], "Written in Rust with mac-toolbox-rs, on the clang-retro Mac SDK."),
    ]
)]
enum AboutDialog {
    #[button(bounds = [84, 120, 104, 180], text = "OK")]
    Ok,
}

// ============================================================================
// The application
// ============================================================================

struct Demo {
    window: Option<WindowHandle>,
    clicks: u32,
    keys: u32,
    last_key: u8,
    last_click: Point,
    started: u32,
    scroll: Option<ControlHandle>,
    /// How many times the scroll bar's value was changed from the callback
    /// the Control Manager calls while the mouse is held in the scroll bar.
    scroll_steps: u32,
    /// The default volume, or the File Manager's error.
    volume: Option<OsResult<VolumeInfo>>,
}

/// The window's place on the screen: it fits a Macintosh Plus (512 by 342).
fn window_bounds() -> Rect {
    Rect::new(60, 40, 300, 460)
}

impl Demo {
    fn draw(&self, ctx: &mut Ctx) {
        let Some(ref window) = self.window else { return };
        let content = window_bounds().to_local();
        let mut windows = ctx.get::<WindowManager>();
        let port = windows.set_port(window);
        port.erase_rect(&content);

        let mut line = Pstr255::new();
        let mut v = 22;
        let mut text = |port: &GraphicsPen, args: core::fmt::Arguments| {
            line.clear();
            let _ = line.write_fmt(args);
            port.move_to(14, v);
            port.draw_string(&line);
            v += 17;
        };
        text(&port, format_args!("Hello from Rust on classic Mac OS!"));
        text(&port, format_args!("{}", CPU));
        text(
            &port,
            format_args!(
                "Color QuickDraw: {}    WaitNextEvent: {}",
                if compat::has_color_quickdraw() { "yes" } else { "no" },
                if compat::has_wait_next_event() { "yes" } else { "no" },
            ),
        );
        text(
            &port,
            format_args!(
                "Clicks: {}   last at ({}, {})",
                self.clicks,
                self.last_click.h(),
                self.last_click.v()
            ),
        );
        if self.keys == 0 {
            text(&port, format_args!("Keys: 0"));
        } else {
            text(
                &port,
                format_args!("Keys: {}   last: '{}' (${:02X})", self.keys, self.last_key as char, self.last_key),
            );
        }
        let secs = tick_count().wrapping_sub(self.started) / 60;
        text(&port, format_args!("Running for {}.{} minutes", secs / 60, (secs % 60) * 10 / 60));
        match &self.volume {
            Some(Ok(volume)) => {
                text(&port, format_args!("Volume: {} ({} K free)", volume.name, volume.free_bytes / 1024))
            }
            Some(Err(err)) => text(&port, format_args!("Volume: GetVInfo failed ({})", err.code())),
            None => text(&port, format_args!("Volume: not asked yet")),
        }
        let value = self.scroll.as_ref().map_or(0, |scroll| scroll.value());
        text(&port, format_args!("Scroll bar: {}   action callback ran {} times", value, self.scroll_steps));

        // Shapes: one more for every click, up to a row of eight.
        let shown = (self.clicks.min(7) + 1) as i16;
        for i in 0..shown {
            let left = 14 + i * 50;
            let r = Rect::new(150, left, 184, left + 40);
            match i % 4 {
                0 => port.frame_rect(&r),
                1 => port.paint_oval(&r),
                2 => port.frame_round_rect(&r, 16, 16),
                _ => port.paint_round_rect(&r, 16, 16),
            }
        }
        port.move_to(14, 230);
        port.draw_string(p!("Click, type, use the scroll bar or the menus. Command-Q quits."));
        drop(port);
        windows.draw_controls(window);
    }

    /// If the click is in the scroll bar, follow the mouse there. The arrows
    /// move the value by 1 and the page areas by 10 for as long as the button
    /// is held; the Control Manager moves the thumb itself.
    fn track_scroll(&mut self, event: &MouseEvent, ctx: &mut Ctx) -> bool {
        let Some(ref window) = self.window else { return false };
        let mut windows = ctx.get::<WindowManager>();
        let _port = windows.set_port(window);
        let at = event.location().to_local();
        let Some(hit) = windows.find_control(window, at) else { return false };
        if hit.control != self.scroll {
            return false;
        }
        // The closure runs each time the value changes, from inside the
        // Control Manager's action procedure.
        let steps = &mut self.scroll_steps;
        hit.track_scroll(at, 1, 10, |_value| *steps += 1);
        true
    }

    fn menu(&mut self, sel: MenuSelection, ctx: &mut Ctx) -> Command {
        match sel {
            MenuSelection::Apple(AppleMenu::About) => {
                let _ = ctx.get::<DialogManager>().modal::<AboutDialog>();
                Command::None
            }
            MenuSelection::File(FileMenu::Quit) => Command::Quit,
            MenuSelection::Demo(DemoMenu::Beep) => {
                sys_beep(5);
                Command::None
            }
            MenuSelection::Demo(DemoMenu::Reset) => {
                self.clicks = 0;
                self.keys = 0;
                self.draw(ctx);
                Command::None
            }
        }
    }
}

impl Application for Demo {
    fn new() -> Self {
        Self {
            window: None,
            clicks: 0,
            keys: 0,
            last_key: 0,
            last_click: Point::new(0, 0),
            started: tick_count(),
            scroll: None,
            scroll_steps: 0,
            volume: None,
        }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        ctx.get::<MenuManager>().setup::<MenuSelection>();
        let windows = ctx.get::<WindowManager>();
        let window = windows.create(&window_bounds(), p!("Toolbox Demo"), true);
        if let Some(ref w) = window {
            // A scroll bar from 0 to 100, starting at 0.
            self.scroll = windows.create_scroll_bar(w, &Rect::new(194, 14, 210, 314), 0, 0, 100);
            w.show();
        }
        self.window = window;

        self.volume = Some(files::default_volume());
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            Event::MenuSelect(raw) => match raw.as_menu::<MenuSelection>() {
                Some(sel) => self.menu(sel, ctx),
                None => Command::None,
            },

            Event::Update(id) => {
                if self.window.as_ref().map(|w| w.id()) == Some(id) {
                    self.draw(ctx);
                }
                Command::None
            }

            Event::MouseDown(event) => {
                let part = event.find_window();
                let in_content = matches!(part, WindowPart::Content(_));
                if let DefaultBehaviorResult::CloseRequested(id) =
                    part.default_behavior(&event, &ctx.drag_bounds())
                {
                    if self.window.as_ref().map(|w| w.id()) == Some(id) {
                        if let Some(w) = self.window.take() {
                            ctx.get::<WindowManager>().close(w);
                        }
                        return Command::Quit;
                    }
                }
                if in_content && self.track_scroll(&event, ctx) {
                    self.draw(ctx);
                    return Command::None;
                }
                if in_content {
                    self.clicks += 1;
                    self.last_click = event.location();
                    self.draw(ctx);
                }
                Command::None
            }

            Event::KeyDown(event) => {
                if event.modifiers().command() {
                    return match event.char_code() {
                        b'q' | b'Q' => Command::Quit,
                        b'b' | b'B' => self.menu(MenuSelection::Demo(DemoMenu::Beep), ctx),
                        b'r' | b'R' => self.menu(MenuSelection::Demo(DemoMenu::Reset), ctx),
                        _ => Command::None,
                    };
                }
                self.keys += 1;
                self.last_key = event.char_code();
                self.draw(ctx);
                Command::None
            }

            _ => Command::None,
        }
    }
}

#[mac_main]
fn main() {
    AppBuilder::new().standard().run::<Demo>();
}
