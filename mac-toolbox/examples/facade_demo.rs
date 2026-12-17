//! An application written against the `mac-toolbox` facade alone: every path
//! is `mac_toolbox::...`, and the package's only framework dependency is
//! `mac-toolbox`. Menus (`#[menu_rsrc]`, `#[menu_bar_rsrc]`), an About box
//! (`#[modal_dialog_rsrc]`), strings from a `STR#` (`#[string_list_rsrc]`), a
//! manager of its own (`#[manager]`) and a window drawn with QuickDraw.
//!
//! Build: just build-facade-example facade_demo       (PowerPC)
//!        just build-facade-example-68k facade_demo
//!
//! A Mac program: on the development computer it builds as an empty `main`,
//! so `cargo test -p mac-toolbox` and `--all-targets` work there.
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod program {
    use core::fmt::Write;

    use mac_toolbox::prelude::*;
    use mac_toolbox::sound::sys_beep;

    #[menu_rsrc(id = 128, title = "\x14")]
    pub enum AppleMenu {
        #[item("About Facade Demo...")]
        About,
    }

    #[menu_rsrc(id = 129, title = "File")]
    pub enum FileMenu {
        #[item("Beep", cmd = 'B')]
        Beep,
        #[separator]
        #[item("Quit", cmd = 'Q')]
        Quit,
    }

    #[menu_bar_rsrc]
    pub enum MenuSelection {
        Apple(AppleMenu),
        File(FileMenu),
    }

    #[modal_dialog_rsrc(
        id = 256,
        bounds = [100, 180, 200, 460],
        title = "About Facade Demo",
        items = [
            static_text(bounds = [10, 10, 46, 270], "One dependency: mac-toolbox"),
        ]
    )]
    enum AboutDialog {
        #[button(bounds = [60, 110, 80, 170], text = "OK")]
        Ok,
    }

    #[string_list_rsrc(id = 128)]
    pub enum Lines {
        #[string("Written against mac_toolbox alone.")]
        First,
        #[string("Beep: Command-B. Quit: Command-Q.")]
        Second,
    }

    /// A manager of the program's own: counts the beeps.
    #[manager(depends_on = StandardManagers)]
    pub struct BeepManager;

    impl BeepManager {
        fn init() {}
    }

    impl Beep<'_> {
        fn beep(&self) {
            sys_beep(1);
        }
    }

    const BOUNDS: Rect = Rect::new(60, 20, 180, 340);

    struct FacadeDemo {
        window: Option<WindowHandle>,
        beeps: u16,
    }

    impl FacadeDemo {
        fn draw(&self, ctx: &mut AppContext<BeepManagers>) {
            let Some(window) = &self.window else { return };
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(window);
            let area = BOUNDS.to_local();
            port.erase_rect(&area);
            let mut buf = Pstr255::new();
            port.move_to(10, 20);
            port.draw_string(Lines::First.load_into(&mut buf));
            port.move_to(10, 40);
            port.draw_string(Lines::Second.load_into(&mut buf));
            let mut count = Pstr255::new();
            let _ = write!(count, "facade demo: {} beeps", self.beeps);
            port.move_to(10, 60);
            port.draw_string(&count);
            port.move_to(10, 80);
            port.draw_string(p!("mac_toolbox::p! works"));
        }
    }

    impl Application<BeepManagers> for FacadeDemo {
        fn new() -> Self {
            FacadeDemo { window: None, beeps: 0 }
        }

        fn init(&mut self, ctx: &mut AppContext<BeepManagers>) {
            ctx.get::<MenuManager>().setup::<MenuSelection>();
            self.window = ctx.get::<WindowManager>().create(&BOUNDS, p!("Facade Demo"), true);
            if let Some(w) = &self.window {
                w.show();
            }
        }

        fn update(&mut self, event: Event, ctx: &mut AppContext<BeepManagers>) -> Command {
            match event {
                Event::MenuSelect(raw) => match raw.as_menu::<MenuSelection>() {
                    Some(MenuSelection::Apple(AppleMenu::About)) => {
                        let _ = ctx.get::<DialogManager>().modal::<AboutDialog>();
                        Command::None
                    }
                    Some(MenuSelection::File(FileMenu::Beep)) => {
                        ctx.get::<BeepManager>().beep();
                        self.beeps += 1;
                        if let Some(w) = &self.window {
                            w.inval_rect(&BOUNDS.to_local());
                        }
                        Command::None
                    }
                    Some(MenuSelection::File(FileMenu::Quit)) => Command::Quit,
                    None => Command::None,
                },
                Event::Update(id) if self.window.as_ref().map(|w| w.id()) == Some(id) => {
                    self.draw(ctx);
                    Command::None
                }
                Event::KeyDown(key) if key.is_escape() => Command::Quit,
                _ => Command::None,
            }
        }
    }

    #[mac_main]
    fn main() {
        AppBuilder::new().standard().add_manager::<BeepManager>().run::<FacadeDemo>();
    }
}
