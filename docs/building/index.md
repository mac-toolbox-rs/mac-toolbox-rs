# Building applications

There are two ways to write a classic Mac application with mac-toolbox-rs, and three ways to keep it live while it works.

## Two styles

<div class="grid cards" markdown>

-   :material-cogs: **The application framework**

    ---

    [`mac-toolbox-app`](app.md): an `Application` trait with `init`, `update`, `idle` and `exit`, typed events and menus, managers checked at compile time. The program draws its windows itself, as a classic Mac program did. Any number of windows, controls, TextEdit, networking.

-   :material-view-dashboard-outline: **The GUI library**

    ---

    [`mac-toolbox-gui`](gui.md): a window is a `ui` function written as for egui — labels, buttons, check boxes, sliders, text fields. `#[window]` lays it out at compile time and turns it into Dialog Manager resources. One window and its modal dialogs; the smallest code.

</div>

Both use the same [resources](resources.md): menus, dialogs, alerts and strings defined in Rust and written into the resource fork by the linker.

## Three ways to do long work

| | [Async and await](async.md) | [Threads](threads.md) | Neither |
|---|---|---|---|
| Runs | On the main thread, between events | On other threads: Thread Manager or Multiprocessing Services | In the event handler |
| Good for | I/O: files, TCP, serial, timers | Computation | Short work |
| Works on | Every Mac, the 128K included | System 7.5 (or the Thread Manager) and later; preemptive on Mac OS 8.6 and 9 with PowerPC | Every Mac |
| May touch the Toolbox | Yes, between awaits | No: sends results to the main thread | Yes |
| Needs | An allocator for spawned tasks (`alloc` or `std`) | `std` | — |

They combine: an `async` task can hand a computation to `spawn_blocking`, which runs it on a thread and awaits the result.

## With or without the standard library

| | Without `std` | With `std` |
|---|---|---|
| Entry point | `#![no_std]`, `#![no_main]`, `#[mac_main] fn main` | A plain `fn main` |
| Allocator | None, `MacAllocator` (`alloc`), or handles | std's (the C library's `malloc`, in the application heap) |
| Files | `files::File`, `aio::fs` | `std::fs`, `aio::fs` |
| Networking | Open Transport and MacTCP (`net`), `aio::net` | `std::net`, `aio::net` |
| Threads | None | `std::thread` |
| Smallest Mac | Macintosh 128K | Macintosh Plus |

[The Rust standard library](std.md) describes what std brings and what it changes; [The smallest Macs](early-macs.md) what it takes to run on a 128K.
