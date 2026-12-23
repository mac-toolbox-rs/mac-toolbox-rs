//! computer_use: scripts, the pointer and the keyboard in the user's place,
//! and what is on the screen (no std, no `unsafe`).
//!
//! It runs AppleScripts, some of which must fail; clicks and types into its
//! own window; chooses from a menu while that has the Mac to itself; and
//! reads back from the screen what it drew. The checks go to the window and
//! to the file "Computer Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::events::{self, event_mask, wait_next_event, Event, EventRecord};
use mac_toolbox_core::input::{Input, Modifiers, Step};
use mac_toolbox_core::menus::Menu;
use mac_toolbox_core::os::tick_count;
use mac_toolbox_core::p;
use mac_toolbox_core::processes::{come_to_front, is_in_front};
use mac_toolbox_core::quickdraw::{set_port, Point, Rect};
use mac_toolbox_core::screen::ScreenReader;
use mac_toolbox_core::script::{Reach, Script};
use mac_toolbox_core::strings::Pstr255;
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Computer Use"), p!("Computer Result"));
    scripts(&mut report);
    input(&mut report);
    screen(&mut report);
    // Nothing is to happen to a program that is in front, or alone.
    come_to_front();
    report.check(is_in_front() && !events::command_period(), "in front", format_args!("and nobody stops it"));
    let _ = report.finish();
    early_report::pause(60);
}

fn short(bytes: &[u8]) -> Pstr255 {
    let mut text = Pstr255::new();
    text.push_bytes(&bytes[..bytes.len().min(60)]);
    text
}

fn scripts(report: &mut Report) {
    if !Script::is_available() {
        return report.skip("scripts", "this Mac has no scripting");
    }
    let mut names = 0;
    Script::languages(|name| {
        report.line(format_args!("a language: {}", name));
        names += 1;
    });
    let Some(script) = Script::apple_script() else {
        return report.skip("scripts", "this Mac has no AppleScript");
    };
    report.check(names > 0 && Script::language(b"applescript").is_some(), "languages", format_args!("{}", names));

    // What a script may do that reaches nothing.
    let mut run = |name: &str, source: &[u8], reach: Reach, right: &dyn Fn(Result<&[u8], i32>) -> bool| {
        match script.run(source, reach, &mut || true) {
            Ok(text) => text.with_bytes(|text| report.check(right(Ok(text)), name, format_args!("{}", short(text)))),
            Err(error) => {
                let message = error.message.as_ref().map(|text| text.with_bytes(short)).unwrap_or_default();
                report.check(right(Err(error.number)), name, format_args!("{} {}", error.number, message));
            }
        }
    };
    run("a sum", b"2 ^ 10 + 0.5", Reach::Nothing, &|r| r == Ok(b"1024.5"));
    run("a loop", b"set n to 0\rrepeat with i from 1 to 100\rset n to n + i\rend repeat\rn", Reach::Nothing, &|r| r == Ok(b"5050"));
    run("not a script", b"tell me (", Reach::Nothing, &|r| matches!(r, Err(-2741 | -2740)));
    run("by zero", b"1 / 0", Reach::Nothing, &|r| r == Err(-2701));
    const FINDER: &[u8] = b"tell application \"Finder\" to get name of startup disk";
    run("the Finder refused", FINDER, Reach::Nothing, &|r| r.is_err());
    run("a date refused", b"current date", Reach::Nothing, &|r| r == Err(-10004));
    run("a dialog refused", b"display dialog \"Hello\"", Reach::Nothing, &|r| r.is_err());
    run("the Finder", FINDER, Reach::Everything, &|r| r.is_ok_and(|name| !name.is_empty()));
    run("after those", b"6 * 7", Reach::Nothing, &|r| r == Ok(b"42"));

    // A script that runs while another one waits for `go_on` leaves that one
    // with the reach it had.
    let mut inside = None;
    let outside = script.run(b"repeat 3000000 times\rend repeat\rcurrent date", Reach::Nothing, &mut || {
        if inside.is_none() {
            inside = Some(script.run(b"6 * 7", Reach::Nothing, &mut || true).is_ok());
        }
        true
    });
    let number = outside.err().map_or(0, |error| error.number);
    report.check(inside == Some(true) && number == -10004, "one in another", format_args!("{:?}, {}", inside, number));

    let start = tick_count();
    let ended = script.run(b"repeat\rend repeat", Reach::Nothing, &mut || tick_count().wrapping_sub(start) < 60);
    let ticks = tick_count().wrapping_sub(start);
    let number = ended.err().map_or(0, |error| error.number);
    report.check(number == -128 && ticks < 300, "stopping it", format_args!("{} after {} ticks", number, ticks));
}

/// The next click or key within three seconds.
fn next() -> Option<Event> {
    let start = tick_count();
    let mut event = EventRecord::new();
    while tick_count().wrapping_sub(start) < 180 {
        if wait_next_event(event_mask::MOUSE_DOWN_MASK | event_mask::KEY_DOWN_MASK, &mut event, 1) {
            return Some(event.parse());
        }
    }
    None
}

fn input(report: &mut Report) {
    let Some(mut input) = Input::new() else {
        return report.skip("input", "this Mac has no Cursor Device Manager");
    };
    report.check(Input::new().is_none(), "one input", format_args!("no second one"));
    let area = report.scratch_area();
    let _pen = set_port(report.window());
    let at = Point::new(area.left() + 30, area.top() + 20).to_global();
    let click = [Step::MoveTo { x: at.h(), y: at.v() }, Step::Press, Step::Release];
    for step in click {
        input.push(step);
    }
    let there = matches!(next(), Some(Event::MouseDown(mouse)) if mouse.location() == at && !mouse.modifiers().command());
    report.check(there && input.pointer() == (at.h(), at.v()), "a click", format_args!("at {:?}, not {:?}", input.pointer(), at));

    input.push(Step::Hold(Modifiers::COMMAND.with(Modifiers::SHIFT)));
    for step in click {
        input.push(step);
    }
    input.push(Step::Key { character: b'a' });
    input.push(Step::Hold(Modifiers::NONE));
    let both = |mods: events::Modifiers| mods.command() && mods.shift() && !mods.option() && !mods.control();
    let mouse = matches!(next(), Some(Event::MouseDown(mouse)) if both(mouse.modifiers()));
    let key = matches!(next(), Some(Event::KeyDown(key)) if both(key.modifiers()) && key.char_code() == b'a');
    report.check(mouse && key, "modifiers", format_args!("click {}, key {}", mouse, key));

    // More than the system's event queue has room for.
    const TEXT: &[u8] = b"The quick brown fox jumps over the lazy dog, 1234567890 times.";
    let taken = TEXT.iter().all(|&character| input.push(Step::Key { character }));
    let mut same = 0;
    for &character in TEXT {
        match next() {
            Some(Event::KeyDown(key)) if key.char_code() == character && !key.modifiers().command() => same += 1,
            _ => break,
        }
    }
    report.check(taken && same == TEXT.len(), "typing", format_args!("{} of {} characters", same, TEXT.len()));

    // While a menu is shown nothing else of this program runs.
    if let Some(menu) = Menu::create(200, p!("Speed")).filter(|_| Menu::can_pop_up()) {
        for item in [p!("28.8"), p!("33.6"), p!("56K")] {
            menu.append_item(item);
        }
        // Older Systems take the button for released while a click waits.
        events::flush_events(event_mask::EVERY_EVENT, 0);
        for step in &click[..2] {
            input.push(*step);
        }
        next();
        input.push(Step::Wait { milliseconds: 300 });
        input.push(Step::MoveTo { x: at.h() + 20, y: at.v() + menu.size().1 / 3 + 4 });
        input.push(Step::Wait { milliseconds: 300 });
        input.push(Step::Release);
        let chosen = menu.pop_up(at, 1);
        report.check(chosen == Some(2), "a menu", format_args!("{:?}", chosen));
    }

    input.push(Step::Press);
    input.push(Step::Wait { milliseconds: 60_000 });
    let start = tick_count();
    while !events::button() && tick_count().wrapping_sub(start) < 180 {}
    let pressed = events::button();
    input.cancel();
    while !input.is_idle() && tick_count().wrapping_sub(start) < 360 {}
    report.check(pressed && input.is_idle() && !events::button(), "cancel", format_args!("lets go of the button"));
    events::flush_events(event_mask::EVERY_EVENT, 0);

    // What comes after `cancel` is done, and what came before it is not.
    input.push(Step::Wait { milliseconds: 60_000 });
    input.push(Step::MoveTo { x: at.h() + 9, y: at.v() });
    input.cancel();
    input.push(Step::MoveTo { x: at.h() + 5, y: at.v() });
    let start = tick_count();
    while !input.is_idle() && tick_count().wrapping_sub(start) < 180 {}
    report.check(input.pointer() == (at.h() + 5, at.v()), "after cancel", format_args!("at {:?}", input.pointer()));
}

fn screen(report: &mut Report) {
    let Some(screen) = ScreenReader::new() else {
        return report.skip("the screen", "this one cannot be read");
    };
    let area = report.scratch_area();
    let corner = {
        let pen = set_port(report.window());
        pen.erase_rect(&area);
        pen.paint_rect(&Rect::new(area.top() + 10, area.left() + 10, area.top() + 20, area.left() + 40));
        Point::new(area.left(), area.top()).to_global()
    };
    let mut row = [[1u8; 3]; 640];
    let mut dark = [0; 2];
    for (at, down) in [5, 15].into_iter().enumerate() {
        if screen.read_row((corner.v() + down) as u16, &mut row) {
            let from = corner.h() as usize;
            dark[at] = row[from..from + 60].iter().filter(|dot| **dot == [0; 3]).count();
            // The rest is white.
            dark[at] += 1000 * row[from..from + 60].iter().filter(|dot| dot.iter().any(|part| !matches!(part, 0 | 255))).count();
        }
    }
    let below = screen.read_row(screen.height(), &mut row);
    report.check(dark == [0, 30] && !below, "the screen", format_args!("{} by {}, {:?} black", screen.width(), screen.height(), dark));
}
