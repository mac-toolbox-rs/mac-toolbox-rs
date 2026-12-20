# The GUI library

`mac-toolbox-gui` is the second way to write an application. A window is an `impl` block with a `ui` function that reads like [egui](https://github.com/emilk/egui):

```rust
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

use mac_toolbox::gui::*;

struct Sound { volume: i16, loud: bool }
struct Counter { clicks: u32, sound: Sound }

#[window(id = 128, title = "Counter")]
impl Counter {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        ui.horizontal(|ui| {
            ui.label("Clicks so far:");
            ui.label(self.clicks);
        });
        if ui.button("Click Me").clicked() {
            self.clicks += 1;
        }
        ui.checkbox(&mut self.sound.loud, "Loud");
        ui.horizontal(|ui| {
            if ui.add(Button::new("OK").default()).clicked() {
                ui.quit();
            }
            if ui.button("Cancel").clicked() {
                self.clicks = 0;
            }
        });
        ui.add(Slider::new(&mut self.sound.volume, 0..=100));
    }
}

impl App for Counter {
    fn new() -> Self {
        Counter { clicks: 0, sound: Sound { volume: 0, loud: false } }
    }

    #[menu_bar]
    fn menus(&mut self, ui: &mut Menus<Self>) {
        ui.apple_menu(|_| {});
        ui.menu_button("File", |ui| {
            if ui.add(Button::new("Quit").shortcut('Q')).clicked() {
                ui.quit();
            }
        });
    }
}

run_app!(Counter);
```

That is the whole program: a window with a number, two buttons, a check box and a slider, a menu bar with the Apple menu (desk accessories included) and File > Quit.

## It does not run as egui does

egui lays out and redraws every widget on every frame. A 68000 at 8 MHz cannot afford that, and the Toolbox already has a manager that draws and tracks a window full of controls from a resource: the Dialog Manager. So `#[window]` does the fixed part **when the program is compiled**:

1. **Layout.** It places every widget, measuring text with the real widths of the system font (Chicago 12, read from the Macintosh Plus ROM).
2. **Resources.** It writes the window as a `DLOG` with its `DITL`, and a `CNTL` for each slider, through the same encoder as the [resource macros](resources.md). The linker puts them in the resource fork.
3. **Code.** In the program, each widget call becomes its item number and the value it shows. `ui` runs once per event: a click is acted on where its widget is written (`if ui.hit == 3`), and at the end each value is compared with what its item last showed. **The Toolbox is called only for an item whose value changed.**

The cost, measured on a Macintosh Plus in Snow against the same dialog written in C (Retro68's `Samples/Dialog`, clang `-Oz`) and in Rust on the raw bindings — the program's own instructions · Toolbox calls, after each `ModalDialog`:

| Event | C | Rust on the bindings | mac-toolbox-gui |
|---|---|---|---|
| Check box click | 29 · 2 | 23 · 2 | 34 · 1 |
| Radio button change | 32 · 2 | 25 · 2 | 50 · 2 |
| Click on the selected radio button | 32 · 2 | 25 · 2 | 27 · 0 |
| Key in the text field | 11 · 0 | 12 · 0 | 18 · 0 |

The declarative version makes *fewer* Toolbox calls than the C, because it never sets a value that has not changed.

## Widgets cannot come and go

Since the window is a resource made at compile time, the set of widgets is fixed. A widget inside an `if`, a loop or a closure of the program's own is a **compile error** — the macro cannot give it an item number. What changes is what widgets show and whether they are enabled:

```rust
ui.add_enabled(!self.name.is_empty(), Button::new("Continue").default());
ui.label(self.status);                  // a number, a Words, a Str<N>
```

Screens that replace each other are a `match`. Each arm's widgets are items of the same dialog; the ones not shown are moved off-screen (`HideDialogItem`) and brought back when their arm is chosen:

```rust
fn ui(&mut self, ui: &mut Ui<Self>) {
    match self.screen {
        Screen::Title => self.title(ui),
        Screen::Market => self.market(ui),
        Screen::Road => self.road(ui),
        Screen::End => self.end(ui),
    }
}

fn title(&mut self, ui: &mut Ui<Self>) {
    ui.paint([456, 200], Scene::Title, |area, port| draw_scene(Scene::Title, area, port));
    ui.label("Six hundred miles of desert lie between you and the coast.");
    if ui.add(Button::new("New Journey").default()).clicked() {
        self.start();
    }
}
```

Helper functions of the same `impl` that take `ui` are written into `ui` by the macro.

## The widgets

| In a window | |
|---|---|
| `label(text)` | Fixed text, a number, a `Words` or a `Str<N>` |
| `button(text)`, `add(Button::new(text).default())` | Push buttons; the default one has the heavy outline and answers Return |
| `checkbox(&mut bool, text)` | A check box |
| `radio_value(&mut value, choice, text)` | One of a group of radio buttons |
| `text_edit_singleline(&mut Str<N>)` | An editable text field |
| `add(Slider::new(&mut value, min..=max))` | A scroll bar used as a slider |
| `add(Image::new(picture))` | A `PICT` |
| `paint([w, h], key, |area, port| …)` | An area the program draws with QuickDraw, redrawn when `key` changes |
| `horizontal`, `vertical` | Layout |
| `add_sized([w, h], …)`, `add_enabled(bool, …)` | Size and state |
| `every(ticks)`, `key_pressed()` | Timers and keys |

| In `#[menu_bar]` | |
|---|---|
| `apple_menu(|ui| …)` | The Apple menu, with the desk accessories after the program's items |
| `menu_button(title, |ui| …)` | A menu |
| `edit_menu()` | The standard Edit menu, for desk accessories and text fields |
| `button`, `add(Button::new(..).shortcut('Q'))`, `add_enabled`, `checkbox`, `separator` | Items |

## What `ui` may do

`ui` and `menus` act through the shell: `quit()`, `beep()`, `random()`, `alert(words)`, `confirm(words)`, `run_dialog(&mut dialog)` for a modal dialog defined with its own `#[window(.., modal)]`, `save_record(prompt, &record)` and `open_record()` for files through Standard File. A saved file is a `Record<N>` with `to_bytes` and `from_bytes`; `from_bytes` returns `None` for a file the program does not accept, so a damaged or foreign file is not trusted.

## Text

`p_rsrc!("Saving")` is a `Words`: the ID of a purgeable `STR ` resource that the macro writes at compile time. The text costs no space in the program's code or data, and the Resource Manager can throw it away when memory is short. Text that changes at run time is a `Str<N>`, a Pascal string with a change stamp: showing it copies nothing, and an unchanged one costs one comparison.

## Tests on the development computer

Built for anything but a Mac, the crate calls a **pretend Toolbox** that keeps what a Mac would show, logs each Toolbox call, and takes the user's actions from a script. `just test-gui` runs the examples that way:

```text title="tests/scripts/counter.script"
click Click Me
click Click Me
after Clicks so far: = 2
calls 1
click Loud
on Loud
click Cancel
after Clicks so far: = 0
click Cancel
calls 0
```

`calls 1` pins how many Toolbox calls an action may take: the second click on Cancel, which changes nothing, must take none.

## Async in a window

With the feature `async`, a window can run tasks. `ui.spawn` returns a `Task` that the window's state owns — dropping it, or replacing it, cancels the task — and `Shared<T>` values that a task updates make `ui` run again when they change:

```rust
#[window(id = 128, title = "Fetch")]
impl Fetch {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        ui.label(self.got.get());                       // a Shared<u32> the task updates
        if ui.add_enabled(!self.job.running(), Button::new("Fetch")).clicked() {
            self.job = ui.spawn(fetch(self.got.clone()));
        }
        if ui.add_enabled(self.job.running(), Button::new("Cancel")).clicked() {
            self.job.cancel();
        }
    }
}
```

[Async and await](async.md) has the rest.

## Limits

- One application window (itself) and its modal dialogs.
- A slider's arrows and page areas do nothing: the Dialog Manager tracks only the thumb.
- `ui.paint` has no off-screen buffer, so an animated area flickers.
- No Apple events yet, so System 7's Finder cannot ask the program to quit.

The three examples in `mac-toolbox-gui/examples/` — `dialog_sample` (one modal dialog), `counter` and `salt_road` (a game: seven screens, menus, alerts, a timer, drawing, saved files) — have been run on a Macintosh Plus with System 3.0.
