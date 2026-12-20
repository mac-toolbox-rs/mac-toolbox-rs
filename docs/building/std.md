# The Rust standard library

A program for PowerPC or 68k can use Rust's standard library and the framework together: `println!`, `String`, `HashMap`, `std::fs`, `std::net`, `std::thread`, `std::time`. std is ported to classic Mac OS (`target_os = "macosclassic"`) as a Unix-like target over a C library. That C library is part of the clang-retro Mac SDK: picolibc for the portable half, and a Mac layer that maps files to the File Manager, sockets to Open Transport, threads to the Thread Manager or Multiprocessing Services, and the heap to the Memory Manager.

!!! note "Where things are"
    The std port is on the branch `std-macosclassic` of the compiler and of this repository. A plain `fn main` (without `#[mac_main(std)]`), the `mac-toolbox` facade and `main_thread` are on the branch `mac-toolbox-async`, not yet merged. This page describes the latter.

## A first program

```toml
[dependencies]
mac-toolbox = { path = "...", features = ["std", "panic_alert"] }   # "gui" for mac-toolbox-gui

[profile.release]
panic = "abort"
```

```rust
#![forbid(unsafe_code)]                  // no #![no_std], no #![no_main], no #[mac_main]

use std::collections::HashMap;
use std::fs;
use std::time::Instant;

fn main() -> std::io::Result<()> {
    let start = Instant::now();
    let text = fs::read_to_string("Notes")?;              // in the application's folder
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_default() += 1;
    }
    let mut top: Vec<_> = counts.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1));
    for (word, n) in top.iter().take(10) {
        println!("{n:5}  {word}");
    }
    println!("{} ms", start.elapsed().as_millis());
    Ok(())
}
```

That is an ordinary Rust program, and it runs on a Macintosh Plus as well as on Mac OS 9. `println!` writes to a console window the framework opens; when the program ends, the window waits for a key or click so the output can be read.

Build it with `-Zbuild-std`: cargo builds std for the target along with the program.

```bash
RUSTC_BOOTSTRAP=1 cargo build --release --target powerpc-apple-macos9 \
    -Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem
```

In this repository, `just build-std-example PACKAGE NAME` (and `build-std-example-68k`) do the same. A new compiler, std or C library needs a fresh target folder: cargo does not notice either under `-Zbuild-std`.

## With the framework

The framework's crates have a feature `std` that fits them to the C library, which then owns start-up, the heap and exit. An application is the same as without std, with a plain `fn main`:

```rust
#![forbid(unsafe_code)]

use mac_toolbox::console::{self, Output};
use mac_toolbox::prelude::*;

fn main() {
    console::set_output(Output::Window);   // the default; or Output::File, Output::Discard
    AppBuilder::new().standard().run::<MyApp>();
}
```

What std changes:

| | Without `std` | With `std` |
|---|---|---|
| Entry | `#[mac_main] fn main`, called by the 68k start code or the Code Fragment Manager | The C library's start-up, then std's `main`, then the program's |
| Memory start-up | The framework: `MaxApplZone`, `MoreMasters` | The C library: the main stack (`SetApplLimit`), `MaxApplZone`, `MoreMasters`, before `main` |
| Panic | `#[mac_main]`'s panic handler | std's, with the framework's hook for the alert (feature `panic_alert`) |
| Heap | Handles; `MacAllocator` if asked for | `Vec`, `Box`, `String` through the C library's `malloc`: `NewPtr` in the application heap, and blocks of 64 KB and up from temporary memory when the heap is full. Handles work as before, in the same heap |
| Exit | `ExitToShell` | `std::process::exit` or a return from `main`: std's and the C library's buffers are flushed, `atexit` functions and the framework's `at_exit` hooks run, then `ExitToShell` |
| Console | None | `println!` to a window, a file or nowhere |

The Toolbox is still started the same way, once: the managers start in Apple's order (`InitGraf`, `InitFonts`, `InitWindows`, `InitMenus`, `TEInit`, `InitDialogs`, `InitCursor`) the first time anything needs them — the console window included, if the program prints before it makes its own windows. There is one set of QuickDraw globals.

## The console

The SDK's own console window started the Toolbox with globals of its own, drew into whatever port was current, and was redrawn by nobody. With a first version of the framework's `std_demo`, its text landed on the Plus's menu bar, and the Quadra 800 stopped with a bus error. So the framework defines the C library's console functions itself (the program's objects come before the C library on the link line), and `console::set_output` chooses, before the first output:

- **`Output::Window`** (the default): a window at the bottom of the screen, a third of its height at most. The current port is saved and restored around each write, and the framework's event loops redraw it like any other window.
- **`Output::File`**: "*Name* Output" in the program's folder, with CR line ends.
- **`Output::Discard`**.

Standard input is always at its end.

## std's API, where std has one

With `std`, the framework's own versions of what std does are hidden, so there is one way to do each thing. Naming one is a compile error whose deprecation note names the std call:

| Framework, without `std` | With `std` |
|---|---|
| `processes::exit_to_shell` | `std::process::exit`, or return from `main` |
| `os::get_date_time`, `os::tick_count` | `std::time::SystemTime`, `Instant` |
| `os::delay` | `std::thread::sleep` |
| `files::default_volume`, `VolumeInfo` | `std::env::current_dir()` and `std::fs` (relative paths start in the application's folder) |
| `net` (Open Transport, MacTCP) | `std::net` (or `aio::net`) |
| `MacAllocator` as `#[global_allocator]`, `#[mac_main(with_alloc)]` | std's allocator (`MacAllocator` stays as an `Allocator` for `Vec::new_in`) |

What std lacks, the framework keeps public, with and without std:

- **Local time.** `SystemTime` is UTC: the C library subtracts the Map control panel's zone. `os::local_date_time(SystemTime::now())` gives the Mac's clock as a `DateTime` again, and `os::gmt_offset()` the zone.
- **Volumes.** std has no call for free space: `files::volume_stats_of(path)` gives a `VolumeStats` (name, free and total bytes as `u64`, block size, locked). It uses `PBXGetVolInfo` where the system has it, because the old `PBHGetVInfo` reports free space above the total on volumes over 2 GB.
- **Line ends.** A classic Mac text file ends lines with CR. `strings::to_mac_line_ends` and `from_mac_line_ends` convert on purpose; nothing converts behind the program's back.
- **Everything of the Toolbox**: the Memory Manager's types, Pascal strings and their conversions, `processes::at_exit`, the machine queries, and every Toolbox call.

### Strings across the line

std's strings are UTF-8; the Toolbox's are MacRoman with a length byte. The conversions are fallible where they must be, and change no ASCII character:

```rust
let name: String = std::fs::read_to_string("Name")?;

let title = Pstr255::try_from(name.as_str())?;      // Err: too long, or a character MacRoman lacks
window.set_title(&title);

let lossy = Pstr255::from_str_lossy(&name);          // '?' for what does not fit
let back: String = String::from(&title);             // MacRoman to UTF-8, always works

let bytes = strings::to_macroman(&name)?;            // Vec<u8> for a file a Mac program will read
```

The rule for threads is the same as for every Toolbox type: **std types on any thread, Toolbox types on the main thread, convert on the main thread.** A worker builds a `String`; the main thread makes a `Pstr255` of it and draws it.

## Threads, files and the network

- **`std::thread`** is a Multiprocessing Services task on Mac OS 8.6 and 9 with PowerPC, a Thread Manager thread elsewhere, and nothing on a Plus. See [Threads](threads.md).
- **`std::fs`** is the File Manager. Paths are `Volume:Folder:File` or Unix-style `/Volume/Folder/File`; a relative path starts in the File Manager's default directory, which is the application's folder unless the program changes it with `set_current_dir`. With preemptive threads, the C library runs a task's file calls on the main thread at its next wait, as Apple's rules for tasks require.
- **`std::net`** is Open Transport. Without TCP/IP, a connect gives `ErrorKind::NetworkDown`.
- **`std::time`** reads `UpTime` where DriverServicesLib has it, else the `Microseconds` trap (System 7 and later on 68k), else the tick count: a sixtieth of a second on System 6 and earlier.

## Memory and the stack

The partition and the main stack are link options: `--mac-size`, `--mac-min-size` and `--mac-stack` ([Toolchain](../reference/toolchain.md#link-options)). Without `--mac-stack` the main stack is 64 KiB, less in a small partition. The C library checks the stack at each `malloc`, thread yield and thread exit, and stops the program with "stack overflow" when less than 8 KiB is left. That check is cooperative: a deep recursion that neither allocates nor yields is not caught — on a Mac without memory protection it overwrites the heap.

The linker refuses values that cannot work: a minimum partition that cannot hold the program's data, the stack and 32 KiB of heap.

## Panics and unwinding

The targets' default is `panic = "abort"`, and the framework's programs are built so. With the feature `panic_alert`, a panic shows a stop alert with its message and `src/main.rs:line:column`; without it, std's message goes to the console window, which waits.

A program may opt in to unwinding, for `catch_unwind`, `Drop` during a panic, and `JoinHandle::join` returning `Err` for a thread that panicked:

```bash
RUSTFLAGS="-C panic=unwind" RUSTC_BOOTSTRAP=1 cargo build --release --target powerpc-apple-macos9 \
    -Zbuild-std=std,panic_unwind -Zbuild-std-features=compiler-builtins-mem,panic-unwind
```

with `panic = "unwind"` in the profile as well (cargo never passes `-C panic=unwind` itself). The linker then adds LLVM's `libunwind`, about 55 KB. A panic that reaches an `extern "pascal"` callback aborts there ("panic in a function that cannot unwind"), so the unwinder never walks through Toolbox frames.

## Quitting from idle code

A menu choice returns `Command::Quit`. From an idle handler or a timer, post an application event and quit when it comes back:

```rust
fn idle(&mut self, _ctx: &mut Ctx) {
    if self.done() {
        events::post_app_event(1, 0);
    }
}

fn update(&mut self, _ctx: &mut Ctx, event: Event) -> Command {
    match event {
        Event::Unknown { what: 12, .. } => Command::Quit,     // app1Evt
        // …
        _ => Command::None,
    }
}
```

## What has been run

In the std port's runner (`run-std-test.py`; QEMU and Snow), judged by a marker the program leaves in memory and by screenshots:

| Machine | `std_demo` (framework + std) |
|---|---|
| Mac OS 9.2.1, PowerPC and 68k (QEMU) | A file, the time, collections, a thread through a channel, a line from an echo server over `std::net` |
| Quadra 800, System 7.6.1 (QEMU) | The same; the network is `NetworkDown` |
| Macintosh Plus, System 3.0 (Snow) | No threads, no network, both reported in the window |

On all three, Quit leaves for the Finder with no prompt; `Output::File` was read back from the Plus's floppy and the Quadra's disk; the panic alert comes from std's hook. `std_counter` (the GUI library with std) and `std_core` (`mac-toolbox-core` alone, with an event loop of its own) ran on the same three.

## What is not done

- **68k std with fat LTO does not link** in some programs (`undefined symbol pthread_mutex_destroy`), and without LTO 68k std code can meet the m68k back end's sret bug. See [Status](../reference/status.md).
- On 68k, a C library older than the fix for the `Microseconds` trap (which now and then reads 83 ms ahead and then back) makes `Instant` go backwards. The toolchain's bundled C library must have the fix.
- `std::process::exit` and a return from `main` leave the console window waiting when the program printed after its last event; call `console::mark_seen()` first to end at once.
- Modal dialog loops do not redraw the console window.
