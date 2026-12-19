//! A pretend Toolbox for the development computer. It keeps what a Mac would
//! show (each window's items, the menus), logs every call the program makes,
//! and reads the user's actions, and checks of the result, from a script.
//!
//! A script is lines of text, one action or check each; `#` starts a comment.
//! `script_event` below has the whole list. A program built for this computer
//! takes its script from the file named on its command line; a test gives it
//! with `check`.
use super::{Dialog, Event};
use super::Item as It;
use crate::{Rect, Str, Words};
use std::cell::RefCell;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { Button, CheckBox, Radio, Control, Text, Edit, Picture, Area }
struct Item { kind: Kind, text: String, value: i16, hidden: bool, enabled: bool }
struct Window { title: String, items: Vec<Item> }
struct MenuItem { name: String, enabled: bool, checked: bool }

#[derive(Default)]
struct Sim {
    templates: Vec<(i16, String, Vec<u8>)>,
    windows: Vec<Window>,
    menus: Vec<(String, Vec<MenuItem>)>,
    script: VecDeque<String>,
    randoms: VecDeque<i16>,
    log: Vec<String>,
    /// What the program did in answer to the last script line.
    last: Vec<String>,
    ticks_left: usize,
    ticks_done: usize,
    choice: (i16, i16),
    painting: Option<(i16, usize)>,
    checks: usize,
    failures: usize,
    /// A test is running the program: `finish` does not end the process.
    in_test: bool,
    /// The one file there is: what was last saved.
    file: Option<Vec<u8>>,
    quiet: bool,
    fresh_step: bool,
    /// `wait N`: milliseconds of the tasks' clock still to pass.
    #[cfg(feature = "async")]
    wait_left: u32,
}
thread_local! { static SIM: RefCell<Sim> = RefCell::new(Sim::default()); }
fn sim<R>(f: impl FnOnce(&mut Sim) -> R) -> R { SIM.with(|s| f(&mut s.borrow_mut())) }

impl Sim {
    fn front(&mut self) -> Option<&mut Window> { self.windows.last_mut() }
    fn item(&mut self, dialog: Dialog, item: i16) -> Option<&mut Item> {
        self.windows.get_mut(dialog as usize - 1)?.items.get_mut(item as usize - 1)
    }
    /// How the log names an item: its title, or the fixed text before it.
    fn name(&self, dialog: Dialog, item: i16) -> String {
        let Some(window) = self.windows.get(dialog as usize - 1) else { return format!("item {item}") };
        let Some(it) = window.items.get(item as usize - 1) else { return format!("item {item}") };
        match it.kind {
            Kind::Button | Kind::CheckBox | Kind::Radio if !it.text.is_empty() => format!("item {item} \"{}\"", it.text),
            Kind::Text | Kind::Edit => match window.items.iter().take(item as usize - 1).rev().take(2).find(|i| i.kind == Kind::Text) {
                Some(before) if !before.text.is_empty() => format!("item {item} (after \"{}\")", before.text),
                _ => format!("item {item}"),
            },
            _ => format!("item {item} ({:?})", it.kind).to_lowercase(),
        }
    }
    fn say(&mut self, line: String) { self.log.push(line) }
    fn check(&mut self, ok: bool, what: String) {
        self.checks += 1;
        if ok { println!("      ok: {what}") } else { self.failures += 1; println!("      FAILED: {what}") }
    }
    /// Print what the program did since the last script line, the same line once with a count.
    fn flush(&mut self) {
        let mut seen: Vec<(String, usize)> = Vec::new();
        if self.fresh_step { self.last = self.log.clone(); self.fresh_step = false }
        for line in self.log.drain(..) {
            match seen.iter_mut().find(|(l, _)| *l == line) { Some((_, n)) => *n += 1, None => seen.push((line, 1)) }
        }
        if !self.quiet {
            for (line, n) in seen { if n == 1 { println!("    {line}") } else { println!("    {line}  (x{n})") } }
        }
    }
    /// The item on the screen with this text. `text #2` is the second such.
    fn visible(&self, kinds: &[Kind], text: &str) -> Option<(usize, &Item)> {
        let (text, nth) = match text.rsplit_once(" #") { Some((t, n)) if n.parse::<usize>().is_ok() => (t, n.parse().unwrap_or(1)), _ => (text, 1) };
        self.windows.last()?.items.iter().enumerate().filter(|(_, i)| !i.hidden && kinds.contains(&i.kind) && i.text == text).nth(nth - 1)
    }
}

fn parse_items(data: &[u8]) -> Vec<Item> {
    let word = |at: usize| i16::from_be_bytes([data[at], data[at + 1]]);
    let count = word(0) + 1;
    let (mut at, mut items) = (2, Vec::new());
    for _ in 0..count {
        let left = word(at + 6);
        let (kind, len) = (data[at + 12] & 0x7F, data[at + 13] as usize);
        let text = String::from_utf8_lossy(&data[at + 14..at + 14 + len]).into_owned();
        let kind = match kind { 4 => Kind::Button, 5 => Kind::CheckBox, 6 => Kind::Radio, 7 => Kind::Control, 8 => Kind::Text, 16 => Kind::Edit, 64 => Kind::Picture, _ => Kind::Area };
        let text = if matches!(kind, Kind::Control | Kind::Picture | Kind::Area) { String::new() } else { text };
        items.push(Item { kind, text, value: 0, hidden: left >= 8192, enabled: true });
        at += 14 + len + (len & 1);
    }
    items
}

// ---- what only the development computer has ---------------------------------

pub fn register_dialog(id: i16, title: &str, items: &[u8]) {
    sim(|s| if !s.templates.iter().any(|t| t.0 == id) { s.templates.push((id, title.to_string(), items.to_vec())) })
}
pub fn register_menus(menus: &[(&str, &[&str])]) {
    sim(|s| s.menus = menus.iter().map(|(title, items)| (title.to_string(), items.iter().map(|i| MenuItem { name: i.to_string(), enabled: *i != "-", checked: false }).collect())).collect())
}
fn set_script(text: &str) {
    sim(|s| {
        s.fresh_step = true;
        s.script = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from).collect();
    })
}
/// The script is the file named on the command line, unless a test gave one.
pub fn load_script() {
    if sim(|s| s.in_test) { return }
    let path = std::env::args().nth(1).expect("give the script's path");
    set_script(&std::fs::read_to_string(&path).expect("the script could not be read"));
}
pub fn note(line: String) { sim(|s| s.say(line)) }
/// The program is over: say how the checks went.
pub fn finish() {
    // What is left of the script can only be checks of how the program ended.
    while sim(|s| !s.script.is_empty()) {
        if !matches!(script_event(0), Event::Quit) {
            sim(|s| s.check(false, "the program had ended before this action".into()))
        }
    }
    let (checks, failures, in_test) = sim(|s| { s.flush(); (s.checks, s.failures, s.in_test) });
    println!("\n{checks} checks, {failures} failed");
    if !in_test { std::process::exit(if failures == 0 { 0 } else { 1 }) }
}
/// For a test: run a program's `main` against `script`. Panics if a check of
/// the script fails, or if the program ends before the script does.
pub fn check(script: &str, main: fn()) {
    sim(|s| { *s = Sim::default(); s.in_test = true });
    set_script(script);
    main();
    let (checks, failures, left) = sim(|s| (s.checks, s.failures, s.script.len()));
    assert!(failures == 0, "{failures} of {checks} checks failed (see the output above)");
    assert!(left == 0, "the program ended with {left} lines of the script not yet read");
}

// ---- the calls ----------------------------------------------------------------

pub fn get_new_dialog(id: i16) -> Dialog {
    sim(|s| {
        let (title, items) = s.templates.iter().find(|t| t.0 == id).map(|t| (t.1.clone(), parse_items(&t.2))).expect("no such dialog");
        s.say(format!("GetNewDialog({id}): \"{title}\", {} items", items.len()));
        s.windows.push(Window { title, items });
        s.windows.len() as Dialog
    })
}
pub fn dispose_dialog(_dialog: Dialog) { sim(|s| { s.windows.pop(); s.say("DisposeDialog".into()) }) }
pub fn set_item_value(it: It, value: i16) {
    let (dialog, item) = (it.dialog, it.number);
    sim(|s| { let name = s.name(dialog, item); s.say(format!("{name}: value = {value}")); if let Some(i) = s.item(dialog, item) { i.value = value } })
}
pub fn item_value(it: It) -> i16 { let (dialog, item) = (it.dialog, it.number); sim(|s| s.item(dialog, item).map_or(0, |i| i.value)) }
fn set_shown_text(dialog: Dialog, item: i16, text: String, what: &str) {
    sim(|s| { let name = s.name(dialog, item); s.say(format!("{name}: {what} = \"{text}\"")); if let Some(i) = s.item(dialog, item) { i.text = text } })
}
pub fn set_item_number(it: It, number: i32) { set_shown_text(it.dialog, it.number, number.to_string(), "text") }
pub fn set_item_words(it: It, words: Words) { set_shown_text(it.dialog, it.number, words.text.to_string(), "text") }
pub fn set_item_title(dialog: Dialog, item: i16, words: Words) { set_shown_text(dialog, item, words.text.to_string(), "title") }
pub fn set_item_text<const N: usize>(it: It, text: &Str<N>) { set_shown_text(it.dialog, it.number, String::from_utf8_lossy(text.as_bytes()).into_owned(), "text") }
pub fn item_text<const N: usize>(it: It, into: &mut Str<N>) {
    let (dialog, item) = (it.dialog, it.number);
    let text = sim(|s| s.item(dialog, item).map(|i| i.text.clone()).unwrap_or_default());
    note(format!("item {item}: read its text"));
    into.set(text.as_bytes());
}
pub fn set_item_picture(dialog: Dialog, item: i16, picture: i16) {
    sim(|s| { let name = s.name(dialog, item); s.say(format!("{name}: picture = PICT {picture}")); if let Some(i) = s.item(dialog, item) { i.value = picture } })
}
pub fn set_item_enabled(it: It, on: bool) {
    let (dialog, item) = (it.dialog, it.number);
    sim(|s| { let name = s.name(dialog, item); s.say(format!("{name}: {}", if on { "enable" } else { "dim" })); if let Some(i) = s.item(dialog, item) { i.enabled = on } })
}
pub fn item_enabled(dialog: Dialog, item: i16) -> bool { sim(|s| s.item(dialog, item).map_or(false, |i| i.enabled)) }
fn set_hidden(s: &mut Sim, dialog: Dialog, first: i16, count: i16, hidden: bool) {
    let mut changed = 0;
    for item in first..first + count {
        if let Some(i) = s.item(dialog, item) { if i.hidden != hidden { i.hidden = hidden; changed += 1 } }
    }
    if changed > 0 {
        let range = if count == 1 { format!("item {first}") } else { format!("items {first} to {}", first + count - 1) };
        s.say(format!("{} {range}", if hidden { "hide" } else { "show" }));
    }
}
pub fn show_items(dialog: Dialog, first: i16, count: i16) { sim(|s| set_hidden(s, dialog, first, count, false)) }
pub fn hide_items(dialog: Dialog, first: i16, count: i16) { sim(|s| set_hidden(s, dialog, first, count, true)) }
pub fn switch_items(dialog: Dialog, hide_first: i16, hide_count: i16, show_first: i16, show_count: i16) {
    sim(|s| { set_hidden(s, dialog, hide_first, hide_count, true); set_hidden(s, dialog, show_first, show_count, false) })
}
pub fn begin_paint(_dialog: Dialog, item: i16) -> usize { sim(|s| s.painting = Some((item, 0))); 0 }
pub fn end_paint(_dialog: Dialog, _saved: usize) {
    sim(|s| if let Some((item, calls)) = s.painting.take() { s.say(format!("item {item} (area): drawn again, {calls} QuickDraw calls")) })
}
fn drew() { sim(|s| if let Some((_, calls)) = &mut s.painting { *calls += 1 } else { s.say("DRAWING OUTSIDE AN AREA".into()); s.failures += 1 }) }
pub fn move_to(_x: i16, _y: i16) { drew() }
pub fn line_to(_x: i16, _y: i16) { drew() }
pub fn frame_rect(_rect: Rect) { drew() }
pub fn paint_rect(_rect: Rect) { drew() }
pub fn frame_oval(_rect: Rect) { drew() }
pub fn paint_oval(_rect: Rect) { drew() }
pub fn draw_text<const N: usize>(_text: &Str<N>) { drew() }
pub fn draw_number(_number: i16) { drew() }
pub fn beep() { note("beep".into()) }
pub fn init() {}
/// The pretend Toolbox has no main-thread rule.
#[inline(always)]
pub fn assert_main(_what: &'static str) {}
pub fn flush_events() {}
pub fn select_item_text(_dialog: Dialog, item: i16) { note(format!("item {item}: select its text")) }
pub fn install_outline(_dialog: Dialog, _item: i16) {}
pub fn modal_event() -> Event { next_event(0) }
pub fn alert(words: Words) { note(format!("alert: \"{}\"", words.text)) }
pub fn confirm(words: Words) -> bool {
    sim(|s| {
        s.say(format!("asks: \"{}\"", words.text));
        s.flush();
        let line = s.script.pop_front().unwrap_or_default();
        println!("> {line}");
        match line.as_str() { "answer yes" => true, "answer no" => false, _ => { s.check(false, "the script has to give `answer yes` or `answer no` here".into()); false } }
    })
}
pub fn random() -> i16 { sim(|s| s.randoms.pop_front().unwrap_or(1)) }
fn menu_item(s: &mut Sim, menu: i16, item: i16) -> Option<(String, &mut MenuItem)> {
    let (title, items) = s.menus.get_mut((menu - 128) as usize)?;
    Some((title.clone(), items.get_mut(item as usize - 1)?))
}
pub fn enable_menu_item(menu: i16, item: i16, on: bool) {
    sim(|s| { if let Some((title, i)) = menu_item(s, menu, item) { i.enabled = on; let line = format!("menu {title}: {} \"{}\"", if on { "enable" } else { "dim" }, i.name); s.say(line) } })
}
pub fn check_menu_item(menu: i16, item: i16, on: bool) {
    sim(|s| { if let Some((title, i)) = menu_item(s, menu, item) { i.checked = on; let line = format!("menu {title}: {} \"{}\"", if on { "check" } else { "uncheck" }, i.name); s.say(line) } })
}
pub fn install_menus(_apple: i16) {}
pub fn menu_done() {}
pub fn open_desk_accessory(_menu: i16, item: i16) { note(format!("open desk accessory {item}")) }
/// The pretend Toolbox has no clipboard: the command is only logged.
pub fn edit_command(_dialog: Dialog, item: i16) -> i16 { note(format!("Edit menu item {item}")); 0 }
pub fn menu_select(_how: u32) -> (i16, i16) {
    sim(|s| {
        let (menu, item) = std::mem::take(&mut s.choice);
        if menu == 0 { return (0, 0) }
        match menu_item(s, menu, item) {
            Some((_, i)) if i.enabled => (menu, item),
            _ => { s.say("(that item is dimmed: nothing is chosen)".into()); (0, 0) }
        }
    })
}
/// The file a program's records go to. The pretend Toolbox has one.
pub struct Chosen;
pub fn save_prompt(prompt: Words, _kind: u32, _creator: u32) -> Option<Chosen> { note(format!("save dialog: \"{}\"", prompt.text)); Some(Chosen) }
pub fn open_prompt(_kind: u32) -> Option<Chosen> { note("open dialog".into()); Some(Chosen) }
pub fn write_file(_file: &Chosen, bytes: &[u8]) -> bool { sim(|s| s.file = Some(bytes.to_vec())); true }
pub fn read_file(_file: &Chosen, bytes: &mut [u8]) -> bool {
    sim(|s| match &s.file {
        Some(saved) if saved.len() >= bytes.len() => { bytes.copy_from_slice(&saved[..bytes.len()]); true }
        _ => false,
    })
}

/// The next thing the user does. Script lines that check the screen are done
/// here, between events.
pub fn next_event(sleep: i16) -> Event {
    // With tasks: a pass first, as on a Mac; `wait N` moves the tasks' fake
    // clock on a tick at a time, with a pass after each.
    #[cfg(feature = "async")]
    loop {
        let (polled, owed) = crate::tasks::pass();
        if owed {
            sim(|s| s.fresh_step = true);
            return Event::Tasks;
        }
        // Polled with nothing to show: another pass before the clock moves.
        if polled { continue }
        let step = sim(|s| { let step = s.wait_left.min(17); s.wait_left -= step; step });
        if step == 0 { break }
        mac_toolbox_async::runtime::__host_advance_ms(step);
    }
    let event = script_event(sleep);
    sim(|s| s.fresh_step = true);
    event
}
fn script_event(sleep: i16) -> Event {
    sim(|s| loop {
        if s.ticks_left > 0 {
            if sleep == 0 {
                s.say(format!("(the program stopped asking for the timer after {} of the ticks)", s.ticks_done));
                s.ticks_left = 0;
                continue;
            }
            s.ticks_left -= 1;
            s.ticks_done += 1;
            return Event::Tick;
        }
        s.flush();
        let Some(line) = s.script.pop_front() else { return Event::Quit };
        println!("> {line}");
        let (command, rest) = line.split_once(' ').unwrap_or((&line, ""));
        let rest = rest.trim();
        match command {
            "click" => match s.visible(&[Kind::Button, Kind::CheckBox, Kind::Radio], rest).map(|(n, i)| (n, i.enabled)) {
                Some((n, true)) => return Event::Hit(n as i16 + 1),
                Some((_, false)) => s.check(false, format!("\"{rest}\" is dimmed and cannot be clicked")),
                None => s.check(false, format!("there is no \"{rest}\" to click")),
            },
            "click-area" => match s.windows.last().and_then(|w| w.items.iter().position(|i| !i.hidden && i.kind == Kind::Area)) {
                Some(n) => return Event::Hit(n as i16 + 1),
                None => s.check(false, "there is no area to click".into()),
            },
            "type" => match s.front().and_then(|w| w.items.iter_mut().enumerate().find(|(_, i)| !i.hidden && i.kind == Kind::Edit)) {
                Some((index, field)) => { field.text = rest.to_string(); return Event::Hit(index as i16 + 1) }
                None => s.check(false, "there is no text field to type in".into()),
            },
            "key" => return Event::Key(if rest == "space" { b' ' } else { rest.bytes().next().unwrap_or(0) }),
            "return" => return Event::Key(13),
            "update" => return Event::Update,
            "tick" => {
                if sleep == 0 { s.check(false, "no timer is running".into()); continue }
                s.ticks_left = rest.parse().unwrap_or(1);
                s.ticks_done = 0;
            }
            "wait" => {
                #[cfg(feature = "async")]
                { s.wait_left = rest.parse().unwrap_or(0); return Event::Tasks }
                #[cfg(not(feature = "async"))]
                s.check(false, "`wait` is for programs with tasks (feature `async`)".into());
            }
            "random" => s.randoms.extend(rest.split_whitespace().filter_map(|n| n.parse::<i16>().ok())),
            "quiet" => s.quiet = rest == "on",
            "pull" => { s.choice = (0, 0); return Event::MenuDown(0) }
            "menu" => {
                let (title, name) = rest.split_once('/').unwrap_or((rest, ""));
                let found = s.menus.iter().enumerate().find(|(_, m)| m.0 == title).and_then(|(m, (_, items))| Some((m, items.iter().position(|i| i.name == name)?)));
                match found {
                    Some((m, i)) => { s.choice = (m as i16 + 128, i as i16 + 1); return Event::MenuDown(0) }
                    None => s.check(false, format!("there is no menu item {rest}")),
                }
            }
            // ---- checks of what is on the screen ----
            "title" => { let ok = s.windows.last().map_or(false, |w| w.title == rest); s.check(ok, format!("the front window is \"{rest}\"")) }
            "see" => { let ok = s.windows.last().map_or(false, |w| w.items.iter().any(|i| !i.hidden && i.text == rest)); s.check(ok, format!("\"{rest}\" is on the screen")) }
            "gone" => { let ok = s.windows.last().map_or(false, |w| !w.items.iter().any(|i| !i.hidden && i.text == rest)); s.check(ok, format!("\"{rest}\" is not on the screen")) }
            "after" => {
                let (label, value) = rest.split_once(" = ").unwrap_or((rest, ""));
                let shown = s.visible(&[Kind::Text], label).map(|(n, _)| n).and_then(|n| s.windows.last()?.items.iter().skip(n + 1).find(|i| matches!(i.kind, Kind::Text | Kind::Edit))).map(|i| i.text.clone());
                s.check(shown.as_deref() == Some(value), format!("\"{label}\" is followed by \"{value}\"{}", match &shown { Some(t) if t != value => format!(" (it shows \"{t}\")"), _ => String::new() }))
            }
            "dimmed" | "enabled" => {
                let state = s.visible(&[Kind::Button, Kind::CheckBox, Kind::Radio], rest).map(|(_, i)| i.enabled);
                s.check(state == Some(command == "enabled"), format!("\"{rest}\" is {command}"))
            }
            "on" | "off" => {
                let state = s.visible(&[Kind::CheckBox, Kind::Radio], rest).map(|(_, i)| i.value != 0);
                s.check(state == Some(command == "on"), format!("\"{rest}\" is {command}"))
            }
            "buttons" => {
                let n = s.windows.last().map_or(0, |w| w.items.iter().filter(|i| !i.hidden && i.kind == Kind::Button).count());
                s.check(Some(n) == rest.parse().ok(), format!("{rest} buttons are on the screen{}", if Some(n) == rest.parse().ok() { String::new() } else { format!(" (there are {n})") }))
            }
            "menu-dimmed" | "menu-enabled" | "menu-checked" | "menu-unchecked" => {
                let (title, name) = rest.split_once('/').unwrap_or((rest, ""));
                let item = s.menus.iter().find(|m| m.0 == title).and_then(|m| m.1.iter().find(|i| i.name == name));
                let ok = item.map(|i| match command { "menu-dimmed" => !i.enabled, "menu-enabled" => i.enabled, "menu-checked" => i.checked, _ => !i.checked });
                s.check(ok == Some(true), format!("menu item {rest} is {}", &command[5..]))
            }
            "timer" => s.check((sleep != 0) == (rest == "on"), format!("the timer is {rest}")),
            "did" => { let ok = s.last.iter().any(|l| l.contains(rest)); s.check(ok, format!("that did: {rest}")) }
            "did-not" => { let ok = !s.last.iter().any(|l| l.contains(rest)); s.check(ok, format!("that did not: {rest}")) }
            "calls" => { let n = s.last.len(); s.check(Some(n) == rest.parse().ok(), format!("that took {rest} Toolbox calls{}", if Some(n) == rest.parse().ok() { String::new() } else { format!(" (it took {n})") })) }
            "screen" => if let Some(w) = s.windows.last() {
                println!("      [{}]", w.title);
                for (n, i) in w.items.iter().enumerate().filter(|(_, i)| !i.hidden) {
                    println!("      {:3} {:8} {}{}{}", n + 1, format!("{:?}", i.kind).to_lowercase(), if i.text.is_empty() { String::new() } else { format!("\"{}\"", i.text) },
                        if matches!(i.kind, Kind::CheckBox | Kind::Radio | Kind::Control | Kind::Picture) { format!(" = {}", i.value) } else { String::new() }, if i.enabled { "" } else { " (dimmed)" });
                }
            },
            _ => s.check(false, format!("the script line is not understood: {line}")),
        }
    })
}
