---
hide:
  - navigation
---

# mac-toolbox-rs

<div class="mtb-badges" markdown>
[![built with clang-retro](https://clang-retro.github.io/assets/brand/badges/built-with.svg)](https://clang-retro.github.io/)
[![target: Mac OS](https://clang-retro.github.io/assets/brand/badges/macos.svg)](https://clang-retro.github.io/mac-sdk/)
</div>

mac-toolbox-rs is a set of Rust crates for writing applications for the classic Mac OS: bindings to the Macintosh Toolbox, an application framework and a GUI library. With the classic Mac Rust toolchain, one source builds a 68k application (Macintosh 128K to Mac OS 9) and a PowerPC application (System 7.1.2 to Mac OS 9).

## Why

The classic Mac OS has no memory protection. Every application shares memory with the system, so a stray write in one program can stop the whole machine. The Toolbox also has rules that a programmer had to remember: blocks of memory that move, strings that start with a length byte, an event loop that must keep running, calls that only the main thread may make. C checks none of them, and breaking one usually meant a crash.

Rust's borrow checker and type system can express rules like these. This project writes the Toolbox's rules as Rust types, so that the compiler checks what Mac programmers used to check by hand.

To see why each rule exists, start with [the history](history/index.md). [How Rust solves it](safety/index.md) then takes the rules one at a time.

## Getting started

Link the classic Mac Rust toolchain into rustup, add the crate, and build for either processor:

```bash
rustup toolchain link classic-mac /path/to/the/toolchain
cargo new hello && cd hello
cargo add --git https://github.com/kirkbrauer/mac-toolbox-rs mac-toolbox
cargo +classic-mac build --release --target powerpc-apple-macos9   # or m68k-apple-macos
```

The result is a Mac application with its resource fork, and a MacBinary copy (`.bin`) to move it to a Mac or an emulator. [Getting started](getting-started.md) has a first application, the crate's features, and how to run a program in an emulator.

A window written with the GUI library:

```rust
#![forbid(unsafe_code)]
use mac_toolbox::gui::*;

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

`#[window]` lays the window out when the program is compiled and writes it as `DLOG` and `DITL` resources; the Dialog Manager draws it and tracks the clicks. [Try it](playground.md) runs this program on an emulated Quadra 650 or Power Macintosh 9500.

## Reading order

<div class="grid cards" markdown>

-   :material-history: **1. The classic Macintosh**

    ---

    [From the Lisa to Mac OS 9](history/index.md): what was left out of the Mac to make it affordable, and how that shaped the Toolbox, the Memory Manager, resources, multitasking and the move to PowerPC. Each page shows the C of the time and the mistakes it allowed.

-   :material-shield-check: **2. How Rust solves it**

    ---

    [Each rule as a type](safety/index.md): [handles](safety/handles.md), [Pascal strings](safety/strings.md), [callbacks](safety/bindings.md), [the event loop](safety/event-loop.md) and [the main thread](safety/main-thread.md).

-   :material-application-outline: **3. Building applications**

    ---

    [The application framework](building/app.md), [the GUI library](building/gui.md), [resources](building/resources.md), [async/await](building/async.md), [threads](building/threads.md) and [the standard library](building/std.md).

-   :material-book-open-variant: **4. Reference**

    ---

    [Targets and toolchain](reference/toolchain.md), [testing in emulators](reference/testing.md) and [the project's status](reference/status.md).

</div>

## Targets

| Target | Runs on | What the linker writes |
|---|---|---|
| `m68k-apple-macos` | Macintosh 128K (System 1) to Mac OS 9, any 68000 and up | An application with one `CODE` resource; Toolbox calls are A-line traps |
| `powerpc-apple-macos9` | System 7.1.2 to Mac OS 9, PowerPC | A PEF application; Toolbox calls are imports from InterfaceLib |

The compiler is upstream Rust with a small patch (the targets and an `extern "pascal"` calling convention), built on [clang-retro's LLVM](https://clang-retro.github.io/llvm/). The Toolbox bindings and the linkers come from the [clang-retro Mac SDK](https://clang-retro.github.io/mac-sdk/).
