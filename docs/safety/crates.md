# The crates

```text
mac-toolbox              the facade: the one dependency a program needs; re-exports everything below
│
├── mac-toolbox-app      the application framework: AppBuilder, Application, managers, the event loop
├── mac-toolbox-gui      the GUI library written as for egui; windows become resources at compile time
├── mac-toolbox-async    async/await over the Mac's asynchronous calls: executors, timers, files, TCP, serial
│
├── mac-toolbox-core     mac-toolbox-base, plus menus, dialogs, controls, TextEdit, resources, sound, p!/m!
├── mac-toolbox-base     safe types over the bindings alone: handles, strings, windows, QuickDraw, events,
│                        files, networking, the asynchronous layer (what the standard library builds on)
├── mac-toolbox-sys      the raw bindings, generated from the clang-retro Mac SDK's API definitions
│
├── mac-toolbox-macros       #[mac_main], #[manager], p!(), m!()
├── mac-toolbox-rsrc         resource definitions: menus, dialogs, alerts, windows, strings
├── mac-toolbox-rsrc-macros  the macros behind them; they encode each resource at compile time
├── mac-toolbox-gui-macros   #[window], #[menu_bar], p_rsrc!()
└── macpak                   a host tool: gives a PEF binary built another way its cfrg, SIZE and vers
```

The dependencies run one way: **sys → base → core → app**, with the macro crates as compile-time support. `mac-toolbox-gui` sits beside `mac-toolbox-app` on top of `core`; neither needs the other, and a program uses one or the other style. `mac-toolbox-async` builds on `base`'s asynchronous layer.

## Which crate does what

| Crate | Depends on | Use it for |
|---|---|---|
| `mac-toolbox-sys` | `core` only | Every Toolbox call, type and constant, `unsafe`. Low-memory globals as `LMGet…`/`LMSet…`. |
| `mac-toolbox-base` | `sys` | Handles and handle collections, Pascal strings, windows, QuickDraw, events, files, serial, Open Transport and MacTCP, the `main_thread` rules, the `aio` layer. No proc macros, no allocator, no panic handler — so Rust's standard library can depend on it. |
| `mac-toolbox-core` | `base`, the macro and resource crates | Re-exports `base` under the same paths and adds the managers that need resources: menus, dialogs, controls, TextEdit, the Resource Manager, sound, the panic alert. |
| `mac-toolbox-app` | `core` | `AppBuilder`, the `Application` trait, `Command`, the typed `Event`, managers you get with `ctx.get::<WindowManager>()`. |
| `mac-toolbox-gui` | `core` | `#[window]`, `Ui`, widgets, `#[menu_bar]`, `run_app!`, `run_dialog!`; a pretend Toolbox for tests on the host. |
| `mac-toolbox-async` | `base` | `block_on`, `Executor`, `spawn_local`, `join`, `select`, `timeout`, `sleep`, `interval`, async files, TCP and serial. |

## The facade

`mac-toolbox` re-exports all of them, and every macro, written through the facade, expands to paths inside the facade. A program needs one line in `Cargo.toml`:

```toml
[dependencies]
mac-toolbox = { git = "https://github.com/kirkbrauer/mac-toolbox-rs", features = ["gui", "async"] }
```

| Path | What is there |
|---|---|
| `mac_toolbox::*` | Everything in `mac-toolbox-core` (`handle`, `collections`, `strings`, `windows`, `quickdraw`, `events`, `files`, `resources`, `menus`, `dialogs`, …) |
| `mac_toolbox::prelude::*` | The application framework's prelude, with `#[mac_main]`, `p!`, `m!` and the resource attributes |
| `mac_toolbox::app` | `mac-toolbox-app` (feature `app`, on by default) |
| `mac_toolbox::gui::*` | `mac-toolbox-gui` (feature `gui`): GUI programs import this instead of the prelude |
| `mac_toolbox::aio` | `mac-toolbox-async` (feature `async`) |
| `mac_toolbox::rsrc` | The resource definitions |
| `mac_toolbox::sys` | The raw bindings |

The facade has no code of its own beyond re-exports, so linking it changes nothing in a program. Programs written on the individual crates still build as they always did.

## Features

| Feature | Effect |
|---|---|
| `std` | Fits every crate to Rust's standard library: start-up, the heap and exit belong to the C library std is built on ([The Rust standard library](../building/std.md)) |
| `panic_alert` | A panic shows a stop alert with the message and `src/file.rs:line:column`, with memory set aside so it can be shown even when the heap is full |
| `utf8` | Conversions between UTF-8 and MacRoman at run time (on with `std`) |
| `alloc` | `MacAllocator` as the global allocator without std (`Vec`, `Box`, `String` in the application heap) |
| `gui`, `async`, `app` | The crates above |

## Where the targets differ

The crates have almost no `cfg` in their public API: a program written for one target builds for the others. Inside, each target has its own way to make a call ([Bindings](bindings.md)).
