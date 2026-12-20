# Getting started

## With an installed toolchain

The classic Mac Rust toolchain is rustc with the Mac targets built in, the standard library prebuilt for both CPUs, and the linkers, C library and start code inside it. Link it into rustup and a program needs no `.cargo/config.toml`:

```bash
rustup toolchain link classic-mac /path/to/the/toolchain
cargo new hello && cd hello
cargo add --git https://github.com/kirkbrauer/mac-toolbox-rs mac-toolbox
cargo +classic-mac build --release --target powerpc-apple-macos9   # or m68k-apple-macos
```

`mac-toolbox` is the one dependency a program needs: it re-exports every crate of the framework and their macros. Its features choose what comes in:

| Feature | What it adds |
|---|---|
| `app` (default) | The application framework: `AppBuilder`, the `Application` trait, managers |
| `gui` | The egui-style GUI library: `#[window]`, `#[menu_bar]`, `run_app!` |
| `async` | `async`/`await` over the Mac's asynchronous calls (`mac_toolbox::aio`) |
| `std` | Rust's standard library: a plain `fn main`, `println!`, `std::fs`, `std::thread`, `std::net` |
| `panic_alert` | A panic shows a stop alert with the message and source line |
| `utf8`, `alloc` | UTF-8 conversions; a global allocator without std |

!!! note
    The `mac-toolbox` facade crate, the `async` feature and the threads work are on the branch `mac-toolbox-async` and not yet merged. On `main` a program depends on the individual crates instead (`mac-toolbox-app`, `mac-toolbox-core`, `mac-toolbox-macros`, `mac-toolbox-rsrc`), as [the crates](safety/crates.md) describes.

## A first application

Without the standard library a program is `#![no_std]` and `#![no_main]`, and `#[mac_main]` marks its entry point (the Code Fragment Manager on PowerPC, or the 68k start code, calls it):

```rust title="src/main.rs"
#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use mac_toolbox::prelude::*;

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

With the feature `std` the same program is an ordinary Rust program: no `#![no_std]`, no `#![no_main]`, no `#[mac_main]`, just `fn main()`.

## What the build writes

A build writes two files to `target/<target>/release/`:

- `hello`, a Mac file with a data fork **and a resource fork**, as macOS keeps them. Copy it with `ditto` or `cp`; git and `zip` drop the resource fork.
- `hello.bin`, the same file as MacBinary, for `hcopy -m` onto an HFS disk image and for emulators.

There is no separate resource step. The resource macros put each resource's bytes in the object files, and the linker gathers them into the fork, together with a `SIZE` resource (the memory partition) and, on PowerPC, the `cfrg` that tells the Code Fragment Manager where the code is. [Resources at compile time](building/resources.md) has the details.

Link options go through rustc:

```bash
RUSTFLAGS="-C link-arg=--mac-creator=HELO -C link-arg=--mac-size=1024" \
    cargo +classic-mac build --release --target m68k-apple-macos
```

| Option | Meaning |
|---|---|
| `--mac-name=NAME` | The application's name |
| `--mac-creator=CCCC`, `--mac-type=TTTT` | Its creator and file type (default `????` and `APPL`) |
| `--mac-size=KB`, `--mac-min-size=KB` | The `SIZE` resource's preferred and minimum partition |
| `--mac-stack=BYTES` | The main thread's stack (std programs, and any PowerPC program) |

## Running it

- **A real Mac:** put the `.bin` on a disk image with `hcopy -m` (hfsutils), or decode it on the Mac with StuffIt Expander or BinHex.
- **Mac OS 9 or System 7 in QEMU:** copy the `.bin` files to an HFS image and attach it as a CD.
- **A Macintosh Plus or 128K in Snow:** see [testing in emulators](reference/testing.md).

## Working on the library itself

The crates build with a compiler made from sibling folders: `rust-lang-rust` (the patched rustc), `clang-retro-llvm` (LLVM and clang), and `clang-retro-mac-sdk` (the bindings' source and the linkers). [Targets and toolchain](reference/toolchain.md) lists them and the `just` recipes.

```bash
just --list                              # every recipe
just build-app-example toolbox_demo      # PowerPC
just build-app-example-68k toolbox_demo  # 68k
just build-gui-example-68k salt_road     # a mac-toolbox-gui example
just test-gui                            # run the GUI examples on this computer
just check                               # type-check every crate for every target
just docs-serve                          # this site, at http://127.0.0.1:8000
```
