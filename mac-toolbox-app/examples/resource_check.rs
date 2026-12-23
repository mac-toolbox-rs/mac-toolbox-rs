//! Resource Check - shows what the Resource Manager finds in this application.
//!
//! The application defines a resource of every type the `mac-toolbox-rsrc`
//! macros can make, in both styles (an attribute on a constant, and an
//! attribute on an enum), some with a name and attributes. When it runs it
//! asks the Mac's Resource Manager for everything in its own file and lists
//! each resource's type, ID, size, attributes and name, so the list on the
//! screen can be compared with the definitions below. Under the list it
//! uses some of the resources the way a program would:
//!
//! - it finds a resource by its name,
//! - it reads the dialog's item list ID, which the definition gives as a
//!   constant (`ditl: CHECK_ITEMS`) that is defined further down,
//! - it reads a string from the string list,
//! - it makes a window, a dialog and a menu from their templates,
//! - it draws the icon.
//!
//! The About box has an icon item, and any key shows an alert.
//!
//! `tools/check-resources.py` checks the same file on the host, with Apple's
//! Rez and DeRez.
//!
//! Build: just build-app-example resource_check        (PowerPC)
//!        just build-app-example-68k resource_check    (68k)

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use core::fmt::Write;

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::quickdraw::Rect;
use mac_toolbox_core::strings::Pstr255;
use mac_toolbox_core::dialogs::DialogBox;
use mac_toolbox_core::menus::Menu;
use mac_toolbox_core::resources::{self, ResType, Resource};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::*;

// ============================================================================
// Resources defined by an attribute on an enum
// ============================================================================

#[menu_rsrc(id = 128, title = "\x14")]
pub enum AppleMenu {
    #[item("About Resource Check...")]
    About,
}

#[menu_rsrc(id = 129, title = "File", name = "File menu")]
pub enum FileMenu {
    #[item("Quit", cmd = 'Q')]
    Quit,
}

#[menu_bar_rsrc]
pub enum MenuSelection {
    Apple(AppleMenu),
    File(FileMenu),
}

#[string_list_rsrc(id = 129, name = "Status", purgeable = true)]
pub enum Status {
    #[string("Ready")]
    Ready,
    #[string("Working...")]
    Working,
}

#[window_rsrc(base_id = 200, purgeable = true)]
pub enum Windows {
    #[wind(bounds = [60, 40, 200, 300], title = "Palette", proc = NoGrowDoc, visible = false, name = "Palette window")]
    Palette,
}

#[modal_dialog_rsrc(
    id = 300,
    bounds = [80, 100, 200, 400],
    title = "About Resource Check",
    name = "About box",
    purgeable = true,
    items = [
        static_text(bounds = [12, 60, 60, 284], "Resource Check: every resource type, read back by the Resource Manager."),
        icon(bounds = [12, 16, 44, 48], id = 128),
    ]
)]
enum AboutDialog {
    #[button(bounds = [84, 120, 104, 180], text = "OK")]
    Ok,
}

// The bounds are a place on the screen: a Mac before System 7 puts the alert
// there (it does not know the resource's centering word).
#[alert_rsrc(
    id = 301,
    bounds = [70, 106, 170, 406],
    style = Note,
    items = [static_text(bounds = [10, 60, 60, 290], "An alert from an enum.")]
)]
enum NoteAlert {
    #[button(bounds = [68, 220, 88, 290], text = "OK")]
    Ok,
}

// ============================================================================
// Resources defined by an attribute on a constant
// ============================================================================

#[resource(MENU, id = 300, name = "Styles")]
const STYLE_MENU: MenuResource = menu_def! {
    title: "Style",
    items: [
        item!("Plain", cmd: 'T'),
        separator!(),
        item!("Bold", cmd: 'B', style: TextStyle::BOLD),
        item!("Checked", mark: '\x12'),
        item!("More", submenu: 201),
    ]
};

#[resource(MBAR, id = 128)]
const MENU_BAR: MenuBarResource = mbar_def![128, 129, STYLE_MENU.get()];

#[resource(WIND, id = 128, name = "Main window")]
const MAIN_WINDOW: WindowResource = window! {
    bounds: [40, 4, 336, 508],
    title: "Resource Check",
    proc_id: WindowProc::NoGrowDoc,
    visible: true,
    go_away: true,
};

#[resource(WIND, id = 129, purgeable = true)]
const HIDDEN_WINDOW: WindowResource = window! {
    bounds: [-20, 50, 100, 250],
    title: "Hidden",
    proc_id: WindowProc::Document,
    visible: false,
    go_away: false,
    ref_con: 0x12345678,
};

// The dialog names its item list by the constant, which is defined after it.
#[resource(DLOG, id = 256, name = "Check dialog", purgeable = true)]
const CHECK_DIALOG: DialogResource = dlog! {
    bounds: [100, 100, 220, 380],
    title: "Check",
    proc_id: 1,
    visible: false,
    go_away: false,
    ditl: CHECK_ITEMS,
};

#[resource(ALRT, id = 258)]
const CHECK_ALERT: AlertResource = alert! {
    bounds: [70, 116, 190, 396],
    ditl: CHECK_ITEMS,
};

#[resource(DITL, id = 257, purgeable = true)]
const CHECK_ITEMS: DialogItemList = dialog! {
    items: [
        button!(bounds: [90, 200, 110, 270], "OK"),
        static_text!(bounds: [10, 60, 42, 270], "Items of a dialog."),
        edit_text!(bounds: [50, 60, 66, 270], "Text"),
        checkbox!(bounds: [70, 60, 86, 160], "Check"),
        icon!(bounds: [10, 10, 42, 42], id: 128),
        user_item!(bounds: [50, 10, 82, 42]),
    ]
};

#[resource(STRn, id = 128, name = "Messages")]
const MESSAGES: StringListResource = string_list!["File not found", "Ready", "Café"];

#[resource(vers, id = 1)]
const VERSION: VersionResource = version! {
    major: 1,
    minor: 2,
    patch: 3,
    stage: ReleaseStage::Beta,
    non_release: 4,
    region: 0,
    short: "1.2.3b4",
    long: "1.2.3b4, mac-toolbox-rs",
};

#[resource(CNTL, id = 128)]
const SCROLL_BAR: ControlResource = control! {
    bounds: [10, 20, 26, 200],
    value: 5,
    visible: true,
    max: 100,
    min: 0,
    proc_id: 16,
    ref_con: 0,
    title: "",
};

/// A frame with a diagonal: easy to recognise when it is drawn.
#[resource(ICON, id = 128, name = "Frame", purgeable = true)]
const FRAME_ICON: IconResource = IconResource {
    data: [
        0xFFFFFFFF, 0xC0000001, 0xA0000001, 0x90000001, 0x88000001, 0x84000001, 0x82000001, 0x81000001,
        0x80800001, 0x80400001, 0x80200001, 0x80100001, 0x80080001, 0x80040001, 0x80020001, 0x80010001,
        0x80008001, 0x80004001, 0x80002001, 0x80001001, 0x80000801, 0x80000401, 0x80000201, 0x80000101,
        0x80000081, 0x80000041, 0x80000021, 0x80000011, 0x80000009, 0x80000005, 0x80000003, 0xFFFFFFFF,
    ],
};

#[resource(ICNn, id = 128)]
const FRAME_ICON_AND_MASK: IconMaskResource = IconMaskResource { icon: [0x80000001; 32], mask: [0xFFFFFFFF; 32] };

#[resource(icsn, id = 128)]
const SMALL_ICON: SmallIconResource = SmallIconResource { icon: [0x8001; 16], mask: [0xFFFF; 16] };

#[resource(icl4, id = 128)]
const COLOR_ICON_16: IconColor4Resource = IconColor4Resource { data: [[0x3F; 16]; 32] };

#[resource(ics8, id = 128)]
const SMALL_COLOR_ICON: SmallIconColor8Resource = SmallIconColor8Resource { data: [[0xD8; 16]; 16] };

// From a file: 16 rows of 8 bytes.
#[resource(ics4, id = 128)]
const SMALL_COLOR_ICON_16: SmallIconColor4Resource = include_bytes!("common/small.ics4");

// Brings FREF 128 and 129 and the resource 'RsCk' 0 with it.
#[resource(BNDL, id = 128)]
const BUNDLE: BundleResource = BundleResource {
    signature: "RsCk",
    about: "Resource Check 1.2.3",
    files: [("APPL", FRAME_ICON_AND_MASK), ("TEXT", 128)],
};

#[resource(icl8, id = 128)]
const COLOR_ICON: IconColor8Resource = IconColor8Resource { data: [[0xD8; 32]; 32] };

// ============================================================================
// The application
// ============================================================================

struct Check {
    window: Option<WindowHandle>,
}

fn window_bounds() -> Rect {
    Rect::new(40, 4, 336, 508)
}

impl Check {
    fn draw(&self, ctx: &mut Ctx) {
        let Some(ref window) = self.window else { return };
        let mut windows = ctx.get::<WindowManager>();
        let port = windows.set_port(window);
        port.erase_rect(&window_bounds().to_local());
        port.text_font(4); // Monaco
        port.text_size(9);

        let mut line = Pstr255::new();
        let row = core::cell::Cell::new(0i16);
        let mut text = |port: &GraphicsPen, args: core::fmt::Arguments| {
            let n = row.get();
            line.clear();
            let _ = line.write_fmt(args);
            // Two columns of 20 lines, then full-width lines below them.
            let (h, v) = if n < 40 { (6 + 250 * (n / 20), 12 + 11 * (n % 20)) } else { (6, 12 + 11 * (n - 20)) };
            port.move_to(h, v);
            port.draw_string(&line);
            row.set(n + 1);
        };

        // Everything in this application's own file.
        for kind in resources::types() {
            for resource in resources::of_type(kind) {
                let info = resource.info();
                text(
                    &port,
                    format_args!(
                        "{} {:5} {:5} {:02X} {}",
                        info.res_type,
                        info.id,
                        resource.size(),
                        resource.attrs(),
                        info.name
                    ),
                );
            }
        }
        while row.get() < 40 {
            text(&port, format_args!(""));
        }

        // Use some of them.
        // By name
        let id = Resource::get_named(ResType::new(b"WIND"), p!("Main window")).map_or(0, |r| r.info().id);
        text(&port, format_args!("WIND named \"Main window\" is ID {} (128)", id));

        // The dialog's item list, written into the resource by the compiler
        let word_at = |kind: &[u8; 4], id: i16, offset: usize| {
            Resource::get(ResType::new(kind), id)
                .and_then(|r| r.with_data(|bytes| Some(i16::from_be_bytes([*bytes.get(offset)?, *bytes.get(offset + 1)?]))))
                .unwrap_or(-1)
        };
        let ditl = word_at(b"DLOG", CHECK_DIALOG.get(), 18);
        let alert_ditl = word_at(b"ALRT", CHECK_ALERT.get(), 8);
        let third = word_at(b"MBAR", MENU_BAR.get(), 6);
        text(
            &port,
            format_args!("DLOG 256 items: {}, ALRT 258 items: {} (257). MBAR third menu: {} (300)", ditl, alert_ditl, third),
        );

        // Strings: the third has an e with an acute accent (MacRoman 8E)
        let second = resources::string_from_list(MESSAGES.get(), 2);
        let third = resources::string_from_list(MESSAGES.get(), 3);
        text(
            &port,
            format_args!(
                "STR# 128 string 2: \"{}\" (Ready); string 3 ends with ${:02X} (8E)",
                second,
                third.as_bytes().last().copied().unwrap_or(0)
            ),
        );

        // Templates
        let hidden = windows.create_from_template(HIDDEN_WINDOW);
        let dialog = DialogBox::from_resource(CHECK_DIALOG);
        let items = Menu::from_resource(STYLE_MENU).map_or(-1, |menu| menu.item_count());
        let made = |ok: bool| if ok { "ok" } else { "FAILED" };
        let (window_made, dialog_made) = (made(hidden.is_some()), made(dialog.is_some()));
        drop(dialog);
        if let Some(hidden) = hidden {
            windows.close(hidden);
        }
        // Making a window or a dialog changes the current port.
        let port = windows.set_port(window);
        text(
            &port,
            format_args!(
                "GetNewWindow(129): {}  GetNewDialog(256): {}  MENU 300 has {} items (5)",
                window_made, dialog_made, items
            ),
        );

        // The icon, at the right of the lines above
        port.plot_icon(&Rect::new(236, 464, 268, 496), FRAME_ICON.get());
        text(&port, format_args!("{} and {} are from the string list of an enum.", Status::Ready.index(), Status::Working.index()));
    }
}

impl Application for Check {
    fn new() -> Self {
        Self { window: None }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        ctx.get::<MenuManager>().setup::<MenuSelection>();
        let window = ctx.get::<WindowManager>().create(&window_bounds(), p!("Resource Check"), true);
        if let Some(ref w) = window {
            w.show();
        }
        self.window = window;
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
            Event::Update(id) => {
                if self.window.as_ref().map(|w| w.id()) == Some(id) {
                    self.draw(ctx);
                }
                Command::None
            }
            Event::MouseDown(event) => {
                let part = event.find_window();
                if let DefaultBehaviorResult::CloseRequested(_) = part.default_behavior(&event, &ctx.drag_bounds()) {
                    return Command::Quit;
                }
                Command::None
            }
            Event::KeyDown(event) => {
                if event.modifiers().command() {
                    return match event.char_code() {
                        b'q' | b'Q' => Command::Quit,
                        _ => Command::None,
                    };
                }
                // Any other key shows the alert.
                let _ = ctx.get::<DialogManager>().alert::<NoteAlert>();
                Command::None
            }
            _ => Command::None,
        }
    }
}

#[mac_main]
fn main() {
    AppBuilder::new().standard().run::<Check>();
}
