# mac-toolbox-rs

[![built with clang-retro](https://clang-retro.github.io/assets/brand/badges/built-with.svg)](https://clang-retro.github.io/)
[![target: Mac OS](https://clang-retro.github.io/assets/brand/badges/macos.svg)](https://clang-retro.github.io/mac-sdk/)

Safe Rust bindings and an application framework for the classic Macintosh Toolbox. Documentation: https://mac-toolbox-rs.github.io/ (source: [mac-toolbox-rs.github.io](https://github.com/mac-toolbox-rs/mac-toolbox-rs.github.io)). One source builds for three targets:

| Target | Runs on | Output |
|---|---|---|
| `powerpc-apple-macos9` | System 7.1.2 to Mac OS 9, PowerPC | A PEF application |
| `m68k-apple-macos` | System 3 and later, 68000 and up | An application with one `CODE` resource |
| `m68k-apple-aux` | A/UX 3 | A UNIX program that is also a Toolbox application |

Applications written on the framework need no `unsafe`: every example starts with `#![forbid(unsafe_code)]`.

## Crates

```text
mac-toolbox-sys          Raw bindings, generated from the clang-retro Mac SDK's API definitions
mac-toolbox-base         Safe types over mac-toolbox-sys alone: handles, strings, windows, QuickDraw,
                         events, files, networking (what the standard library port builds on)
mac-toolbox-core         mac-toolbox-base re-exported, plus menus, dialogs, controls, TextEdit, resources
mac-toolbox-app          Application framework: managers, the event loop, the Application trait
mac-toolbox-gui          GUI layer written as for egui: windows and menus become resources at compile time
mac-toolbox-gui-macros   #[window], #[menu_bar] and p_rsrc!() behind it
mac-toolbox-macros       #[mac_main], p!() and m!()
mac-toolbox-rsrc         Resource definitions (menus, dialogs, alerts, windows, strings)
mac-toolbox-rsrc-macros  The macros behind them; they encode each resource at compile time
macpak                   Host tool: gives a PEF binary made some other way its cfrg, SIZE and vers
tools/                   mac_link.py (rustc's linker for all three targets) and test helpers
```

## With an installed toolchain

A classic Mac Rust toolchain (rustc with the targets built in, std prebuilt for both CPUs, and
the linkers, C library and start code inside it) needs none of the folders below and no
`.cargo/config.toml`:

```bash
rustup toolchain link classic-mac /path/to/the/toolchain
cargo new myapp && cd myapp
cargo add --git https://github.com/mac-toolbox-rs/mac-toolbox-rs mac-toolbox-app mac-toolbox-core mac-toolbox-macros mac-toolbox-rsrc
cargo +classic-mac build --release --target powerpc-apple-macos9      # or m68k-apple-macos
```

That is a `#![no_std]` program with `#[mac_main]` (see "An application" below). For one that
also uses Rust's standard library (an ordinary `fn main`, `println!`, `std::fs`, `std::thread`,
`std::net`), give the framework its feature `std`; `mac-toolbox-core` is needed beside it because
the resource macros and `p!` name it:

```bash
cargo add --git https://github.com/mac-toolbox-rs/mac-toolbox-rs mac-toolbox-app --features std
cargo add --git https://github.com/mac-toolbox-rs/mac-toolbox-rs mac-toolbox-core mac-toolbox-rsrc
```

On 68k, `mac-toolbox-sys` then links `prebuilt/m68k/full/libmtbglue68k.a` (with `std`:
`prebuilt/m68k/std/`) instead of compiling its C glue with clang-retro's clang. `just
prebuild-glue` makes both again; `just check-glue` (part of `just check`) fails when they no
longer match the sources.

## What you need (to work on these crates and the toolchain)

The compiler is upstream Rust with a small patch, built against clang-retro's LLVM. The build expects these as sibling folders of this repository:

| Folder | What it is |
|---|---|
| `rust-lang-rust` | github.com/mac-toolbox-rs/rust, branch `main`: upstream Rust plus the three targets and `extern "pascal"` (the classic Mac OS std port is on the local branch `std-macosclassic`, not yet merged) |
| `clang-retro-llvm` | github.com/clang-retro/llvm, built in `build/`. rustc is built against it; its clang assembles the 68k start code and compiles the 68k glue |
| `clang-retro-mac-sdk` | github.com/clang-retro/mac-sdk: the API definitions and the PEF and 68k linkers |
| `libc-classic-mac-aux` | github.com/mac-toolbox-rs/libc, branch `aux` (A/UX only) |
| `toolchain-classic-mac-aux` | github.com/kirkbrauer/toolchain-classic-mac-aux: the A/UX linker and sysroot (A/UX only) |

Build the compiler in `rust-lang-rust` (all parts in one command, or the sysroot loses the ones left out):

```bash
LIBRARY_PATH=/opt/homebrew/lib ./x build --stage 1 library src/tools/rustdoc proc-macro-srv-cli
```

`.cargo/config.toml` is not in git, because it holds absolute paths. Create it with your own:

```toml
[build]
rustc = "/path/to/rust-lang-rust/build/host/stage1/bin/rustc"
rustdoc = "/path/to/rust-lang-rust/build/host/stage1/bin/rustdoc"

[target.powerpc-apple-macos9]
linker = "/path/to/mac-toolbox-rs/tools/mac-link-ppc"

[target.m68k-apple-macos]
linker = "/path/to/mac-toolbox-rs/tools/mac-link-68k"

[target.m68k-apple-aux]
linker = "/path/to/mac-toolbox-rs/tools/mac-link-aux"
```

The `justfile` and `.vscode/settings.json` also name the sibling folders by absolute path; change `projects` at the top of the `justfile` and the paths in the settings file to match. `MAC_SDK`, `MAC_CLANG` and `AUX_TOOLS` override where `tools/mac_link.py` looks.

## Building

```bash
just --list                              # every recipe
just examples                            # the examples

just build-app-example toolbox_demo      # PowerPC
just build-app-example-68k toolbox_demo  # 68k
just build-app-example-aux toolbox_demo  # A/UX

just build-gui-example-68k salt_road     # a mac-toolbox-gui example (also -example and -example-aux)
just test-gui                            # run the mac-toolbox-gui examples on this computer

just check                               # type-check every crate for all three targets
just check-resources                     # check the built resource forks with Apple's Rez and DeRez
```

Plain cargo works too:

```bash
cargo build -p mac-toolbox-app --example toolbox_demo --release --target m68k-apple-macos
```

A build writes `target/<target>/release/examples/<name>` (a Mac file with both forks; copy it with `ditto`) and `<name>.bin` (the same as MacBinary, for `hcopy -m` and emulators). The linker step adds the resource fork; there is no separate step. After rebuilding the compiler, run `cargo clean`.

## An application

```rust
#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox_app::prelude::*;
use mac_toolbox_macros::mac_main;

struct Hello {
    window: Option<WindowHandle>,
}

impl Application for Hello {
    fn new() -> Self {
        Self { window: None }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        let bounds = ctx.screen_bounds().inset_by(50, 50);
        self.window = ctx.get::<WindowManager>().create(&bounds, p!("Hello"), true);
    }

    fn update(&mut self, event: Event, _ctx: &mut Ctx) -> Command {
        match event {
            Event::MouseDown(_) => Command::Quit,
            _ => Command::None,
        }
    }
}

#[mac_main]
fn main() {
    AppBuilder::new().standard().run::<Hello>();
}
```

`mac-toolbox-app/examples/` has complete programs: `trait_app` (the shape above, in full), `toolbox_demo` (menus, a dialog, a scroll bar, a volume lookup), `all_resources` and `resource_check` (every resource type), and `net_check` (Open Transport and MacTCP).

## A window written as for egui

`mac-toolbox-gui` is a second way to write an application, beside `mac-toolbox-app`. A window is a function that says what is in it and what a click does:

```rust
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

use mac_toolbox_gui::*;

struct Counter { clicks: u32 }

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
    }
}
```

It does not run as egui does. `#[window]` lays the window out when the program is compiled and writes it to `DLOG` and `DITL` resources, which the Dialog Manager draws and tracks. What is left in the program is each widget's item number and its value: `ui` runs once for an event, and the Toolbox is called only for an item whose value has changed. On a Macintosh Plus a click on a check box costs 34 of the program's own instructions and one Toolbox call, against 29 and two for the same dialog in C.

`mac-toolbox-gui/examples/` has a dialog, a small application and a game (`salt_road`). The same sources build for this computer against a pretend Toolbox, which is how `just test-gui` tests them. `CLAUDE.md` has the rules, the measurements and what is not done yet.

## Editor

`.vscode/settings.json` sets rust-analyzer up for this compiler, using the server that comes with the VS Code extension. It needs the proc-macro server built by the compiler command above. `CLAUDE.md` explains each setting.

## More

`CLAUDE.md` is the detailed reference: linking, resources, the generated bindings, callbacks, networking, A/UX, old 68k systems, and what has been run on which emulator.

## License

MIT OR Apache-2.0
