//! A program on `MinimalManagers`: a window and no menus, dialogs or
//! TextEdit. Asking `ctx` for one of those does not compile.
//!
//! Without the Menu Manager the framework looks for no Command keys, so the
//! program handles Command-Q itself. The close box quits too.
//!
//! Build: just build-app-example minimal

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::p;
use mac_toolbox_macros::mac_main;

type Ctx = AppContext<MinimalManagers>;

struct Minimal {
    window: Option<WindowHandle>,
}

impl Application<MinimalManagers> for Minimal {
    fn new() -> Self {
        Minimal { window: None }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        let bounds = Rect::new(80, 80, 200, 400);
        self.window = ctx.get::<WindowManager>().create(&bounds, p!("Minimal"), true);
        if let Some(window) = &self.window {
            window.show();
        }
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            Event::Update(id) => {
                let mut windows = ctx.get::<WindowManager>();
                let pen = windows.set_port(&id);
                pen.move_to(20, 40);
                pen.draw_string(p!("Three managers and an arrow."));
            }
            Event::MouseDown(click) => {
                let part = click.find_window();
                if let DefaultBehaviorResult::CloseRequested(_) = part.default_behavior(&click, &ctx.drag_bounds()) {
                    return Command::Quit;
                }
            }
            Event::KeyDown(key) if key.modifiers().command() && key.char_code() == b'q' => {
                return Command::Quit;
            }
            _ => {}
        }
        Command::None
    }
}

#[mac_main]
fn main() {
    AppBuilder::new().minimal().run::<Minimal>();
}
