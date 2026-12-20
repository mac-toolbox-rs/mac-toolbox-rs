//! early_hello: a window, a menu bar, an event loop and Quit, on every Mac
//! from the Macintosh 128K on (no std, no allocator, no `unsafe`).
//!
//! It opens its report window and two menus (Apple with the desk
//! accessories, File with Quit, Command-Q), then counts what the user does:
//! a click in the window, typed keys, a click in the menu bar. Command-Q (or
//! File > Quit) ends it; after 40 seconds without one it ends by itself and
//! says so. The checks go to the window and to the file "Hello Result".
//! The test runner clicks once to say it is there, then clicks at
//! (300, 200), types "ab" and presses Command-Q. With no click or key in
//! the first 10 seconds (an emulator run with no input) it skips those
//! checks and ends after 3 seconds.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::events::{event_kind, event_mask, find_window, wait_next_event, Event, EventRecord, WindowPart};
use mac_toolbox_core::menus::{menu_key, menu_select, MenuBar, MenuSelection};
use mac_toolbox_core::os::{sys_environs, tick_count};
use mac_toolbox_core::{compat, init, p};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::menu_rsrc;

#[menu_rsrc(id = 128, title = "\x14")]
pub enum AppleMenu {
    #[item("About Early Hello...")]
    About,
    #[separator]
    #[item("")]
    _DeskAccessories,
}

#[menu_rsrc(id = 129, title = "File")]
pub enum FileMenu {
    #[item("Beep", cmd = 'B')]
    Beep,
    #[separator]
    #[item("Quit", cmd = 'Q')]
    Quit,
}

/// How the program came to end.
#[derive(PartialEq)]
enum End {
    Running,
    QuitByKey,
    QuitByMenu,
    TimedOut,
}

#[mac_main]
fn main() {
    init::init_all();
    let mut report = Report::new(p!("Early Hello"), p!("Hello Result"));
    let env = sys_environs();
    report.line(format_args!(
        "machine {} 64K-ROM {} HFS {} color {} WNE {}",
        env.map(|e| e.machine_type()).unwrap_or(0),
        compat::is_64k_rom() as u8,
        compat::has_hfs() as u8,
        compat::has_color_quickdraw() as u8,
        compat::has_wait_next_event() as u8
    ));

    let bar = MenuBar::new();
    let apple = bar.append(APPLE_MENU);
    let file = bar.append(FILE_MENU);
    if let Some(menu) = &apple {
        menu.add_resource_names(*b"DRVR");
    }
    bar.draw();
    report.check(
        apple.is_some() && file.is_some(),
        "menus",
        format_args!("Apple {} items, File {} items", apple.as_ref().map(|m| m.item_count()).unwrap_or(0),
            file.as_ref().map(|m| m.item_count()).unwrap_or(0)),
    );

    let present = report.user_present(10);
    let limit = if present { 40 * 60 } else { 3 * 60 };
    let (mut clicks, mut keys, mut menu_clicks, mut updates) = (0u16, 0u16, 0u16, 0u16);
    let mut typed = [0u8; 8];
    let mut end = End::Running;
    let start = tick_count();
    let mut event = EventRecord::new();
    while end == End::Running {
        if tick_count().wrapping_sub(start) > limit {
            end = End::TimedOut;
            break;
        }
        if !wait_next_event(event_mask::EVERY_EVENT, &mut event, 5) {
            continue;
        }
        match event.what() {
            event_kind::MOUSE_DOWN => match find_window(event.where_()) {
                WindowPart::MenuBar => {
                    menu_clicks += 1;
                    if let Some(choice) = menu_select(event.where_()) {
                        end = command(choice, End::QuitByMenu);
                    }
                    bar.unhighlight();
                }
                WindowPart::Content(_) | WindowPart::Drag(_) => {
                    clicks += 1;
                    report.line(format_args!("click at {},{}", event.where_().h(), event.where_().v()));
                }
                _ => {}
            },
            event_kind::KEY_DOWN | event_kind::AUTO_KEY => {
                let (ch, _) = event.key_codes();
                if event.modifiers().command() {
                    if let Some(choice) = menu_key(ch) {
                        end = command(choice, End::QuitByKey);
                    }
                    bar.unhighlight();
                } else {
                    if (keys as usize) < typed.len() {
                        typed[keys as usize] = ch;
                    }
                    keys += 1;
                }
            }
            event_kind::UPDATE_EVT => {
                if let Event::Update(id) = event.parse() {
                    updates += 1;
                    id.begin_update();
                    id.end_update();
                }
            }
            _ => {}
        }
    }

    let n = (keys as usize).min(typed.len());
    if present {
        report.check(clicks >= 1, "click", format_args!("{} in the window", clicks));
        report.check(&typed[..n] == b"ab", "keys", format_args!("{} typed: {:?}", keys, core::str::from_utf8(&typed[..n]).unwrap_or("?")));
        report.check(
            end == End::QuitByKey || end == End::QuitByMenu,
            "quit",
            format_args!("{}", match end {
                End::QuitByKey => "Command-Q (MenuKey)",
                End::QuitByMenu => "File > Quit (MenuSelect)",
                _ => "none in 40 s",
            }),
        );
    } else {
        report.skip("click, keys, quit", "no one to click and type");
    }
    report.line(format_args!("menu-bar clicks {}, updates {}", menu_clicks, updates));
    let _ = report.finish();
    // Unattended, the window stays 20 s: a runner that reads the guest's RAM
    // (run-std-test.py) looks for the RESULT line every few seconds.
    early_report::pause(if present { 60 } else { 20 * 60 });
}

/// What a menu choice does: Quit ends the loop (as `how`), Beep beeps.
fn command(choice: MenuSelection, how: End) -> End {
    if choice.menu_id == FileMenu::MENU_ID {
        match choice.item {
            3 => return how,
            1 => mac_toolbox_core::sound::sys_beep(2),
            _ => {}
        }
    }
    End::Running
}
