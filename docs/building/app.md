# The application framework

`mac-toolbox-app` is the framework for programs written the way classic Mac programs were: windows the program draws itself, an event handler, menus from resources. It takes care of start-up, the event loop and shut-down; the program implements [`Application`](../safety/event-loop.md#the-application-trait).

## Managers, checked at compile time

The Toolbox's managers must be started in order — QuickDraw, then fonts, windows, menus, TextEdit, dialogs, the cursor — and a call into a manager that was never started is a crash. `AppBuilder` starts them, and its type records which ones it started:

```rust
AppBuilder::new().minimal().run::<App>();   // QuickDraw, fonts, windows
AppBuilder::new().standard().run::<App>();  // + menus, TextEdit, dialogs, the cursor
AppBuilder::new().network().run::<App>();   // + Open Transport (without std)
```

The application reaches a manager through its context, `ctx.get::<WindowManager>()`, and `get` compiles only for a manager the builder started. A program built with `.minimal()` that asks for the Dialog Manager does not compile, instead of crashing in `GetNewDialog`. The managers are zero-sized: the check costs nothing at run time, and a manager's shut-down code is linked only if the program uses that manager.

A program can add its own manager with `#[manager]`:

```rust
#[manager(depends_on = StandardManagers)]
pub struct BeepManager;

impl BeepManager {
    fn init() {}                             // called once, after its dependencies
}

impl Beep<'_> {                              // the subsystem the macro writes
    pub fn short(&self) { sys_beep(5); }
}

AppBuilder::new().standard().add_manager::<BeepManager>().run::<App>();
// in the app: ctx.get::<BeepManager>().short();
```

## A complete program

This is `toolbox_demo`, shortened: a menu bar, an About dialog, a window that draws, counts clicks and keys, and a scroll bar. It builds for 68k and PowerPC from the same source and runs from a Macintosh Plus to Mac OS 9.

```rust
#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use core::fmt::Write;
use mac_toolbox::prelude::*;
use mac_toolbox::controls::ControlHandle;
use mac_toolbox::strings::Pstr255;

#[menu_rsrc(id = 200, title = "\x14")]          // the Apple menu
pub enum AppleMenu {
    #[item("About Toolbox Demo…")]
    About,
}

#[menu_rsrc(id = 201, title = "File")]
pub enum FileMenu {
    #[item("Quit", cmd = 'Q')]
    Quit,
}

#[menu_bar_rsrc]
pub enum MenuSelection {
    Apple(AppleMenu),
    File(FileMenu),
}

#[modal_dialog_rsrc(
    id = 300,
    bounds = [80, 100, 200, 400],
    title = "About Toolbox Demo",
    items = [
        static_text(bounds = [12, 16, 28, 284], "Toolbox Demo"),
        static_text(bounds = [34, 16, 66, 284], "Written in Rust with mac-toolbox-rs."),
    ]
)]
enum AboutDialog {
    #[button(bounds = [84, 120, 104, 180], text = "OK")]
    Ok,
}

struct Demo {
    window: Option<WindowHandle>,
    scroll: Option<ControlHandle>,
    clicks: u32,
    scroll_steps: u32,
}

fn window_bounds() -> Rect {
    Rect::new(60, 40, 300, 460)                 // fits a Macintosh Plus's 512 × 342
}

impl Demo {
    fn draw(&self, ctx: &mut Ctx) {
        let Some(window) = &self.window else { return };
        let mut windows = ctx.get::<WindowManager>();
        let port = windows.set_port(window);    // the port is restored when `port` drops
        port.erase_rect(&window_bounds().to_local());

        let mut line = Pstr255::new();
        let _ = write!(line, "Clicks: {}   scroll steps: {}", self.clicks, self.scroll_steps);
        port.move_to(14, 22);
        port.draw_string(&line);
        port.paint_oval(&Rect::new(150, 14, 184, 54));
        drop(port);
        windows.draw_controls(window);
    }
}

impl Application for Demo {
    fn new() -> Self {
        Demo { window: None, scroll: None, clicks: 0, scroll_steps: 0 }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        ctx.get::<MenuManager>().setup::<MenuSelection>();    // GetNewMBar, DrawMenuBar
        let windows = ctx.get::<WindowManager>();
        self.window = windows.create(&window_bounds(), p!("Toolbox Demo"), true);
        if let Some(w) = &self.window {
            self.scroll = windows.create_scroll_bar(w, &Rect::new(194, 14, 210, 314), 0, 0, 100);
        }
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            Event::MenuSelect(raw) => match raw.as_menu::<MenuSelection>() {
                Some(MenuSelection::Apple(AppleMenu::About)) => {
                    let _ = ctx.get::<DialogManager>().modal::<AboutDialog>();
                    Command::None
                }
                Some(MenuSelection::File(FileMenu::Quit)) => Command::Quit,
                None => Command::None,
            },
            Event::Update(_) => { self.draw(ctx); Command::None }
            Event::MouseDown(event) => {
                if let WindowPart::Content(_) = event.find_window() {
                    let Some(window) = &self.window else { return Command::None };
                    {
                        let mut windows = ctx.get::<WindowManager>();
                        let _port = windows.set_port(window);
                        let at = event.location().to_local();
                        match windows.find_control(window, at) {
                            Some(hit) if hit.control == self.scroll => {
                                let steps = &mut self.scroll_steps;
                                hit.track_scroll(at, 1, 10, |_| *steps += 1);
                            }
                            _ => self.clicks += 1,
                        }
                    }
                    self.draw(ctx);
                }
                Command::None
            }
            Event::KeyDown(key) if key.modifiers().command() && key.char_code() == b'q' => Command::Quit,
            _ => Command::None,
        }
    }
}

#[mac_main]
fn main() {
    AppBuilder::new().standard().run::<Demo>();
}
```

Things to notice:

- **No globals.** All state is in `Demo`. The scroll bar's callback borrows `self.scroll_steps` directly.
- **No IDs in two places.** `AboutDialog` is both the `DLOG`/`DITL` resource and the type `modal::<AboutDialog>()` returns — its `Ok` variant is the button.
- **Ports are guards.** `set_port` returns a pen that draws into the window and puts the previous port back when it is dropped. Drawing outside it is not possible.
- **`Pstr255` and `write!`.** Formatting goes straight into a Pascal string buffer, MacRoman, without an allocator.

## Dialogs and alerts

```rust
#[alert_rsrc(
    id = 129,
    bounds = [0, 0, 120, 360],
    style = Caution,
    position = AlertPositionMainScreen,
    items = [static_text(bounds = [10, 60, 70, 350], "Save changes before closing?")]
)]
enum SaveChanges {
    #[button(bounds = [85, 270, 109, 350], text = "Save")]
    Save,
    #[button(bounds = [85, 180, 109, 260], text = "Don't Save")]
    DontSave,
    #[button(bounds = [85, 10, 109, 90], text = "Cancel")]
    Cancel,
}

match ctx.get::<DialogManager>().alert::<SaveChanges>() {
    Some(SaveChanges::Save) => self.save(ctx),
    Some(SaveChanges::DontSave) => self.discard(),
    Some(SaveChanges::Cancel) | None => return Command::None,
}
```

The answer is a variant, not an item number, and the `match` has to cover all three buttons.

## The examples

`mac-toolbox-app/examples/`:

| Example | What it shows |
|---|---|
| `trait_app` | The smallest complete program |
| `toolbox_demo` | Menus, a dialog, a scroll bar with its callback, volume information |
| `all_resources` | Every resource macro: menus, a menu bar, dialogs, alerts, `STR#`, `WIND`, a pop-up `CNTL` |
| `rich_text` | TextEdit with styles |
| `custom_manager` | A manager of the program's own with `#[manager]` |
| `net_check`, `tcp_client`, `tcp_chat`, `udp_echo`, `http_simple` | Open Transport and MacTCP |
| `std_demo` | The same framework with `std`: `println!`, files, a thread, `std::net` |
