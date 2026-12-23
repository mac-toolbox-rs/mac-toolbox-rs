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
mac-toolbox              The one dependency a program needs: re-exports the crates below and their macros
mac-toolbox-sys          Raw bindings, generated from the clang-retro Mac SDK's API definitions
mac-toolbox-base         Safe types over mac-toolbox-sys alone: handles, strings, windows, QuickDraw,
                         events, files, networking without std (what the standard library port builds on)
mac-toolbox-core         mac-toolbox-base re-exported, plus menus, dialogs, controls, TextEdit, resources
mac-toolbox-app          Application framework: managers, the event loop, the Application trait
mac-toolbox-gui          GUI layer written as for egui: windows and menus become resources at compile time
mac-toolbox-async        async/await over the Mac's own asynchronous calls: executors, timers, files,
                         TCP (Open Transport or MacTCP), serial; no threads, from the 128K to Mac OS 9
mac-toolbox-altivec      AltiVec on a G4: fast loops over pixels, and loops of the program's own, that give
                         the same results on a Mac without it
mac-toolbox-getrandom    Random numbers for the crates that use getrandom, in std programs
mac-toolbox-gui-macros   #[window], #[menu_bar] and p_rsrc!() behind it
mac-toolbox-macros       #[mac_main] (the entry point without std), p!() and m!()
mac-toolbox-rsrc         Resource definitions (menus, dialogs, alerts, windows, strings)
mac-toolbox-rsrc-macros  The macros behind them; they encode each resource at compile time
macpak                   Host tool: gives a PEF binary made some other way its cfrg, SIZE and vers
tools/                   mac_link.py (rustc's linker for all three targets) and test helpers
```

## Quick start: one dependency

A program depends on `mac-toolbox` alone; it re-exports the other crates and their macros
(`#[mac_main]`, `p!`, the resource attributes, `run_app!`, ...), and every macro works with
it as the only dependency. It is used **by path**, from a clone of this repository (from git,
`cargo add --git https://github.com/mac-toolbox-rs/mac-toolbox-rs mac-toolbox` names the same
crate):

```bash
cargo new myapp && cd myapp
cargo add --path ../mac-toolbox-rs/mac-toolbox                    # a no_std program (System 3 and up)
cargo add --path ../mac-toolbox-rs/mac-toolbox --features std     # or: one that uses Rust's std
cargo +classic-mac build --release --target powerpc-apple-macos9      # or m68k-apple-macos
```

```toml
[dependencies]
mac-toolbox = { path = "../mac-toolbox-rs/mac-toolbox", features = ["std"] }
```

| Feature | What it does |
|---|---|
| `app` (default) | The application framework (`Application`, `AppBuilder`, the managers, `#[manager]`) |
| `gui` | `mac-toolbox-gui`: windows and menus written as for egui (`use mac_toolbox::gui::*`) |
| `std` | The program also uses Rust's standard library; its entry point is a plain `fn main`, and its networking is `std::net` (see "With Rust's standard library") |
| `utf8` | MacRoman and UTF-8 (`encoding`, `Display`, `chars()`) |
| `panic_alert` | A panic shows a stop alert with its message; the program declares no feature of its own |
| `alloc` | Reserved, no effect yet (a program without std gets an allocator from `#[mac_main(with_alloc)]`) |

With the default features the program stays `#![no_std]` and runs on a Macintosh Plus with
System 3. What is where: `mac_toolbox::*` is `mac-toolbox-core` (`windows`, `quickdraw`,
`events`, `menus`, `strings`, `files`, `net` (without std), `init`, `sys`, ...), `mac_toolbox::app` the app
framework, `mac_toolbox::rsrc` the resource macros and types, `mac_toolbox::gui` the gui layer,
and `use mac_toolbox::prelude::*;` the app prelude with `#[mac_main]`, `p!`, `m!`, `init` and
the resource attributes. A path `mac_toolbox_core::x` or `mac_toolbox_macros::x` is
`mac_toolbox::x`, and `mac_toolbox_app::x` is `mac_toolbox::app::x`, with one exception:
`mac_toolbox_core::prelude` is `mac_toolbox::core_prelude`, because `mac_toolbox::prelude` is
the app prelude (it binds `QuickDraw` to the app framework's manager, not to core's type).

If the dependency is renamed (`mtb = { package = "mac-toolbox", ... }`), `p!`, `m!`,
`p_rsrc!`, `run_app!` and `run_dialog!` still work; an attribute then takes `crate = mtb` as its
first argument (`#[mac_main(crate = mtb)]`, `#[menu_rsrc(crate = mtb, id = 129, title = "File")]`),
or the program writes `extern crate mtb as mac_toolbox;` at its root.

The individual crates (`mac-toolbox-app`, `mac-toolbox-core`, ...) still work as dependencies,
as before; a program that uses them names `mac-toolbox-core` too, because the macros used
directly from them write paths into it.

**The toolchain.** This needs a classic Mac Rust toolchain linked into rustup (`rustup
toolchain link classic-mac /path/to/the/toolchain`): rustc with the targets built in, std
prebuilt for both CPUs, and the linkers, C library and start code inside it. Such a toolchain
is built from the sibling folders below (github.com/mac-toolbox-rs/toolchain builds the
downloadable one; its `install.sh` links it into rustup as `classic-mac`). With it, a
program needs none of the sibling folders and no `.cargo/config.toml`.

On 68k, `mac-toolbox-sys` then links `prebuilt/m68k/full/libmtbglue68k.a` (with `std`:
`prebuilt/m68k/std/`) instead of compiling its C glue with clang-retro's clang. `just
prebuild-glue` makes both again; `just check-glue` (part of `just check`) fails when they no
longer match the sources.

## What you need (to work on these crates and the toolchain)

The compiler is upstream Rust with a small patch, built against clang-retro's LLVM. The build expects these as sibling folders of this repository:

| Folder | What it is |
|---|---|
| `rust-lang-rust` | github.com/mac-toolbox-rs/rust, branch `main`: upstream Rust plus the three targets, `extern "pascal"` and the port of std to classic Mac OS (MP threads, unwinding) |
| `clang-retro-llvm` | github.com/mac-toolbox-rs/llvm (a fork of clang-retro/llvm), branch `main`, built in `build/`. rustc is built against it; its clang assembles the 68k start code and compiles the 68k glue |
| `clang-retro-mac-sdk` | github.com/mac-toolbox-rs/mac-sdk (a fork of clang-retro/mac-sdk), branch `main`: the API definitions, the PEF and 68k linkers, and the Mac half of the C library std runs over |
| `clang-retro-picolibc` | github.com/clang-retro/picolibc: the portable half of that C library |
| `libc-classic-mac-aux` | github.com/mac-toolbox-rs/libc, branch `aux` (checked out as the local branch `macosclassic`): the `libc` crate std is built against, for A/UX and classic Mac OS |
| `toolchain-macos9/test-programs/rust-std/clib` | the C library a std program links (`MAC_CLIB` is its `gc/`), built by `clib/build.sh` from clang-retro-mac-sdk, clang-retro-picolibc and clang-retro-llvm. It must be the MP library of mac-sdk `main`: std reads errno through `__mac_errno_location`, which an older C library lacks |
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

The `justfile` finds the sibling folders as this repository's parent folder (`CLASSIC_MAC_PROJECTS` overrides it); `.vscode/settings.json` names them by absolute path, so change the paths there to match. `MAC_SDK`, `MAC_CLANG` and `AUX_TOOLS` override where `tools/mac_link.py` looks.

## Building

```bash
just --list                              # every recipe
just examples                            # the examples

just build-app-example toolbox_demo      # PowerPC
just build-app-example-68k toolbox_demo  # 68k
just build-app-example-aux toolbox_demo  # A/UX

just build-gui-example-68k salt_road     # a mac-toolbox-gui example (also -example and -example-aux)
just test-gui                            # run the mac-toolbox-gui examples on this computer
just build-facade-example facade_demo    # an example of the mac-toolbox crate (also -68k and -aux;
                                         #   facade_counter needs the feature: ... facade_counter gui)

just build-std-example mac-toolbox-app std_demo      # a program that uses std (PowerPC;
just build-std-example-68k mac-toolbox-app std_demo  #   RUSTC_BOOTSTRAP=1, -Zbuild-std)

just check                               # check-glue, then type-check every crate for all three targets
just check-resources                     # check the built resource forks with Apple's Rez and DeRez
just compile-fail                        # the compile-fail suite: misuses that must not compile, both CPUs
```

Plain cargo works too:

```bash
cargo build -p mac-toolbox-app --example toolbox_demo --release --target m68k-apple-macos
```

A build writes `target/<target>/release/examples/<name>` (a Mac file with both forks; copy it with `ditto`) and `<name>.bin` (the same as MacBinary, for `hcopy -m` and emulators). The linker step adds the resource fork; there is no separate step. After rebuilding the compiler, run `cargo clean`. The downloadable toolchain's cargo is newer and has another folder layout: there the `.bin` file of an example is `target/<target>/release/<name>.bin`.

## An application

```rust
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

Its only dependency is `mac-toolbox`. `mac-toolbox/examples/facade_demo.rs` is a fuller one written the same way (menus, an About box, a `STR#`, a manager of its own). `mac-toolbox-app/examples/` has complete programs on the individual crates: `trait_app` (the shape above, in full), `toolbox_demo` (menus, a dialog, a scroll bar, a volume lookup), `all_resources` and `resource_check` (every resource type), and `net_check` (Open Transport and MacTCP).

## The first Macs: 128K, 512K, 512Ke

A program without std runs on every 68k Mac from the Macintosh 128K (System 1.1) on; the
same binary runs on later machines. Rust's standard library needs a Macintosh Plus with 1 MB
or more.

| Machine | Systems | Rust | Networking |
|---|---|---|---|
| 128K, 512K (64K ROM) | 1.1, 2.0 | without std | serial ports (`serial`); AppleTalk has no API yet |
| 512Ke (128K ROM, 512 KB) | 1.1 to 3.2 | without std | serial; AppleTalk has no API yet |
| Plus (1 MB) and later | 3.0 and later | std possible | serial; TCP/IP with MacTCP (System 6/7) or Open Transport |

Without std a program manages its memory itself (handles, `HVec`, `mem`; `#[mac_main(with_alloc)]`
for `Vec` and `Box`), and uses the framework's `files` (create, read, write, seek, rename, delete,
list, type and creator, Standard File), `resources::ResFile` (preferences files) and `serial`.
Calls the oldest ROM lacks fall back at run time. A 128K leaves about 75 KB for the program's
code and its heap together; keep `core::fmt` (`{:?}` above all) out of small programs. When the
heap is full, the framework's windows, controls, TextEdit records, dialogs, menus and Standard
File dialogs come back `None` (the ROM itself would crash), and with `panic_alert` a panic still
shows its alert (3 KB is set aside for it at start). A 2 KB memory reserve, which a grow-zone
function gives to the Toolbox when the heap is full (never to the program's own allocations),
lets closing, disposing and drawing finish then too (`mem::reserve_intact`,
`mem::set_reserve_size`); while the Toolbox has used it up, the program's own allocations and
resource loads are refused until it is back (`mem::low_space`). Opening a `ResFile` never
changes the current resource file, so the program's own resources stay found, and a `Resource`
of a closed file reads as empty; the bytes `with_data` lends stay while it runs (a `ResFile`
dropped inside it is closed afterwards). `#[mac_main]` makes the stack 12 KB on a 128K and 16 KB
on the other Macs whose System gives 8 KB (before the heap grows, from the heap);
`#[mac_main(stack = 20480)]` asks for another size, `mem::stack_left()` and `mem::stack_peak()`
measure it.
`mac-toolbox-core/examples/early_*.rs` test all of this; `tools/run-early.py` runs a program
in Snow on these machines and reads its result file back (CLAUDE.md, "Old 68k systems").

## With Rust's standard library

With the feature `std` a program is an ordinary Rust program: no `#![no_std]`, no `#![no_main]`,
and `main` is a plain `fn main` with no attribute (std's start-up calls it):

```rust
#![forbid(unsafe_code)]

use mac_toolbox::prelude::*;

fn main() {
    println!("hello from println!");               // the console window
    AppBuilder::new().standard().run::<Hello>();   // the Hello above
}
```

`#[mac_main]` is only for programs without std. What it does there, the framework does by itself
with std: with `panic_alert` a panic shows the stop alert (the hook is installed before `main`
runs), on A/UX the first start of the Toolbox enters the Macintosh environment, and the
`processes::at_exit` hooks run when `main`
returns or the program calls `std::process::exit`, as after `File > Quit`. The console window
that `println!` opens waits at the end for a key ("[Finished: press a key or click]") only when
it shows text that was written after the program last asked for an event: a "hello" waits, a
program that returns from `main` after its event loop does not. The window draws std's UTF-8 as
MacRoman (`é`, curly quotes, `€` as the Mac shows them; a character MacRoman lacks as `?`; bytes
that are not UTF-8 as they are), also when one write ends inside a character; `Output::File`
keeps the bytes as written. `#[mac_main(std)]` is still
accepted and changes nothing. `run_app!` and `run_dialog!` write a plain `fn main` with `std`.

### Threads

On Mac OS 8.6 and 9 a PowerPC program's `std::thread` threads are preemptive Multiprocessing
Services tasks, which must not call the Toolbox (QuickDraw, windows, menus, dialogs, events, the
Memory Manager's handles, resources). Elsewhere (68k, older PowerPC systems) they
are the Thread Manager's cooperative threads; the framework applies the same rule there, so a
program behaves the same everywhere. **Only the main thread calls the Toolbox**, and the
framework enforces it:

- **The compiler.** Every type through which the Toolbox is reached (windows, ports, `Handle`,
  `HVec`, `MacString`, `QuickDraw`, menus, controls, dialogs, the app's
  context, the gui's `Ui`) is neither `Send` nor `Sync`: moving one into `thread::spawn` or
  using it from a `thread::scope` thread is a compile error ("cannot be sent between threads
  safely").
- **At run time.** A Toolbox function that takes no such value (`sound::sys_beep`,
  `Handle::new`, the drawing functions, `init::init_all`, `events::wait_next_event`, ...)
  panics when a thread calls it: "sound::sys_beep called off the main thread: only the main
  thread may call the Toolbox (send it what to do through a std::sync::mpsc channel)".

A worker hands its results over with plain std: a `std::sync::mpsc` channel (or an
`Arc<Mutex<..>>`, an atomic). The program keeps the `Receiver` and empties it where its loop
gives it a turn: in `Application::idle`, in a gui window's `ui` (which runs on each pass of the
loop while threads are running, and about four times a second when none is, so a thread's last
result is read too), or before each `wait_next_event` of a loop of its own.

```rust
fn init(&mut self, ctx: &mut Ctx) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let answer = compute();                     // no Toolbox here
        let _ = tx.send(answer);
        mac_toolbox::main_thread::wake();           // optional: no sleep before the next look
    });
    self.rx = Some(rx);
}

fn idle(&mut self, _ctx: &mut Ctx) {
    if let Some(answer) = self.rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
        self.answer = answer;
        self.window.inval_rect(&self.bounds);       // drawn at the next update
    }
}
```

While any thread the program made is running, the framework's loops sleep at most one tick in
`WaitNextEvent` (`main_thread::sleep_ticks`, which a loop of the program's own uses too), so a
result is read within a tick or so; with no thread running they sleep as long as before.
`main_thread::wake()` after a send makes the loop's next sleep 0, and from a Mac OS 9 task also ends
the sleep the loop is in (through the C library's own waker task, where the system allows it). Measured on Mac OS 9.2.1 in QEMU:
a result reaches the main thread 6 ms after it is sent on average with a one-tick sleep (200 ms
with the 30 ticks a loop with nothing to do might sleep), and a worker computing flat out loses
nothing measurable to the shorter sleep. `mac-toolbox/examples/threads_window.rs` (a window, a
worker that spins without ever yielding and one that sends results; `#![forbid(unsafe_code)]`)
shows it: on Mac OS 9 the window stays live beside the spinner; on a Quadra the cooperative
spinner holds the Mac until it stops; on a Macintosh Plus `thread::Builder::spawn` fails and the
window says so. The loop's short sleep needs the C library's `__mac_threads_running`; with a C
library that lacks it the loops sleep as before (the app framework's loop sleeps one tick anyway).

### Networking

**With `std`, use `std::net`; without `std`, use `mac_toolbox::net`.** `std::net` works from
any thread, so a program makes its blocking calls (`TcpStream::connect_timeout`, `read`,
`write_all`) on a worker and sends the outcome to the window through a `std::sync::mpsc`
channel, as above (`mac-toolbox/examples/net_window.rs`: a TCP round trip shown in a window;
`mac-toolbox-app/examples/std_demo.rs` does the same beside other checks). The framework's own
networking, `mac_toolbox::net` (Open Transport and MacTCP: `OpenTransport`, `TcpStream`,
`UdpSocket`, `DnsResolver`, `mactcp`, `net::idle`) with the app framework's `OpenTransport`
manager, `NetworkManagers`, `NetCtx`, `AppBuilder::network()` and the `Network` subsystem, is for
programs without std (main thread only, waiting by polling: `net_check`, `tcp_client` and the
other examples in `mac-toolbox-core/examples/` and `mac-toolbox-app/examples/`). With `std` it is
not there at all: naming it is a compile error (rustc then suggests `use std::net::...`),
nothing of it is started or closed at exit, and none of it is linked. The `std` feature of
`mac-toolbox-base` decides, so `std` turned on by any crate of the build hides it everywhere.
It is the feature that hides it, not the use of std: a program that uses std has to turn `std`
on (as above). Left off, `mac_toolbox::net` still compiles and links into such a program, which
is not a supported combination.

### std's API, not the framework's

With `std` a program uses std for what std does, and the framework's own version is not public
(naming it is a compile error, ``function `exit_to_shell` is private``, with a warning beside it
that names the std API):

| Without std | With std |
|---|---|
| `processes::exit_to_shell()` | `std::process::exit(0)`, or return from `main` |
| `os::get_date_time()` | `std::time::SystemTime::now()` |
| `os::tick_count()`, `AppContext::tick_count()` | `std::time::Instant` |
| `os::delay(ticks)` | `std::thread::sleep(duration)` |
| `files::default_volume()`, `volume_on_drive()`, `VolumeInfo` | `std::env::current_dir()` (the application's folder) and `std::fs` |
| `mac_toolbox::net` | `std::net` |
| `MacAllocator` as `#[global_allocator]`, `#[mac_main(with_alloc)]` | std's allocator |

Not quite the same: `std::process::exit` leaves the console window waiting for a key when the
program printed after its last event (`console::mark_seen()` first ends at once, as
`exit_to_shell` did); `SystemTime` is UTC where `get_date_time` was the Mac's local clock, and std
has no local time; std has no call for a volume's free space; and Rust's line end is `"\n"`, the
Toolbox's `"\r"`. For those the framework has calls of its own, public with and without std:

```rust
let now = os::local_date_time(SystemTime::now());   // os::DateTime: year, month, ..., day_of_week (local)
let offset = os::gmt_offset();                       // seconds east of UTC, daylight saving included
let zone = os::location();                           // Option<os::Location>: the control panel's setting now
let disk = files::volume_stats_of("/Macintosh HD")?; // name, ref_num, free_bytes, total_bytes, block_size, locked
let here = files::volume_stats(0)?;                  // by reference number (0: the current volume)
te.insert(mstr::from_bytes(&strings::to_macroman(&strings::to_mac_line_ends(&text))?));
```

`gmt_offset`, `local_date_time`, `DateTime` and the volume calls work on any thread (the offset is
the zone the C library made `SystemTime` UTC with, read on the main thread at start-up, so
`local_date_time(SystemTime::now())` is what the Mac's clock says); `location` reads parameter RAM
now and is the main thread's. The volume calls give the volume's whole sizes (`PBXGetVolInfo`,
found at run time; `PBHGetVInfo` before System 7.5.2) and are made on the main thread for
whichever thread asks, as the C library makes a thread's `std::fs` calls. Without std the clock is local already: `DateTime::from_mac_seconds(get_date_time())`.

`processes::at_exit`, the machine queries (`os::sys_environs`, ...), the Memory Manager's handles
and collections, Pascal strings and every Toolbox call stay, and so do the Toolbox's own tick
values: an event's `when()`, `double_click_time()` and `caret_time()` are ticks (1/60 s) and
compare with each other; the framework's event loop, `wake_every` and the caret go by `TickCount`
as before. Time a std program measures itself is `Instant`, and its pauses are `thread::sleep`
(which lets the program's other threads run; `os::delay` stopped them).

On 68k that needs a C library whose clock cannot go back (clang-retro-mac-sdk 33e97e4): a
Quadra's `Microseconds` trap, which `Instant` and `thread::sleep` read, now and then gives one
reading 83 ms ahead and the next back. With that C library `Instant` is monotonic and a sleep is
never short (checked on a Quadra 800 and Mac OS 9). **A 68k program linked against an older C
library, such as the one bundled with a toolchain built from sources before mac-sdk a81355b,
still sees the jump, and with std the framework no longer has `tick_count` or `delay` to fall
back on.** PowerPC was never affected.

### Toolbox interop

**std types on any thread, Toolbox types on the main thread, convert on the main thread.** A
worker makes `String`, `Vec<u8>` and `std::fs` data and sends it through `std::sync::mpsc`; the
main thread turns it into the Toolbox's types:

```rust
let title = Pstr255::try_from(text.as_str())?;      // all or nothing: TextError::{TooLong, Unmappable}
window.set_title(&title);
port.draw_string(&Pstr255::from_str_lossy(&line));  // as much as fits, `?` for a missing character
menu.set_item_text(1, &title);
te.insert(mstr::from_bytes(&strings::to_macroman(&file_text)?));
let h = HVec::<u8>::try_from(bytes.as_slice())?;    // or RawHandle::try_from_bytes(&bytes)
dialogs::param_text(&[&title]);
let back = String::from(&*title);                   // and Vec::from(&h), resource.to_vec()
```

A conversion changes no ASCII character, so line ends are converted by choice:
`strings::to_mac_line_ends(&text)` makes each `"\n"` (and `"\r\n"`) the Mac's `"\r"` for TextEdit,
dialog text and Mac text files, and `strings::from_mac_line_ends` turns text from them back.
`p!`/`m!` and the resource macros use the same Mac OS Roman table as the run-time conversions
(base's `encoding.rs`), so `p!("“")` equals `Pstr255::try_from("“")`.
The Toolbox's text is Mac OS Roman, one byte a character, 255 at most in a Pascal string; with
`std` the feature `utf8` is on, so every Mac OS Roman character converts both ways. The full list
is in `strings::toolbox_interop`; `mac-toolbox/examples/interop_window.rs` uses each one.

### Locking handles

Handles (`RawHandle`, `Handle<T>`, `HVec<T>`, the string types, `HHashMap`, resources) are the
Memory Manager's relocatable blocks: they can move whenever memory is allocated. To use the bytes
in place, lock the block with a guard:

- `lock()` / `lock_mut()` (and `try_` forms) lock the block where it is (`HLock`), for short
  access that allocates nothing while the guard lives.
- `lock_high()` / `lock_high_mut()` first move the block to the top of the application heap
  (`MoveHHi`), then lock it, for a lock that lives long, that is held while memory is allocated, or
  that lends the data to threads. Apple's advice: move high only then, because compaction slides
  unlocked blocks back down, so moving high before every short lock copies the block each time.

Each guard saves the block's state (`HGetState`) and puts it back when it drops (`HSetState`), so
an outer lock, a purgeable flag or a lock by the Toolbox survives it. The guards take `&mut` of the
handle (or collection), so while one lives the borrow checker refuses a second `lock_mut`,
`resize`, `push`, `make_purgeable`, `set_flags`, `move_high` and dropping the handle. `with`
(`with_bytes` for a `RawHandle`) lends the contents to a closure through `&self` and can nest.
`Hrc` is shared, so its guards count: the first locks, the last puts the state back, and a
`lock_mut` beside another guard panics (`try_lock_mut` gives `None`), as `RefCell` does. The raw
`unsafe fn lock_raw` / `unlock_raw` are for code that hands a master pointer to the Toolbox.
A locked `HVec` is iterated through its guard, `for x in &v.lock()` or `for x in &mut
v.lock_mut()`, so no item can outlive the lock. A value that needs more alignment than a block has
(`handle::BLOCK_ALIGN`: 2 on the 68k, 8 on PowerPC; a `#[repr(align(16))]` type, say) cannot live
in a handle: that is refused at compile time. So is `make_purgeable` on a `Handle<T>` whose `T`
needs drop (a `Vec`, a `String`, another handle): a purge skips the destructor, so what the value
owns would leak.
(`lock` replaced an older `lock` API whose guards always unlocked on drop, and `lock_high` was
called `lend` before 2026-12-19.)

### Handles and threads: lock high or pin

**Pool memory or handles.** With `std`, `Vec`, `Box` and `String` come from the C library's
`malloc` (the pool): fixed blocks, any thread may use them, and they are the right thing for most
data. Handles are the main thread's (they are not `Send`), and they are what the Toolbox takes and
gives. A large buffer (`RawHandle::try_new_large`) comes from temporary memory when the system has
it (System 7 and later; the application heap otherwise), so it does not need a bigger `SIZE`
partition. There are two ways to let threads work on a handle's bytes:

- **Lock high** (borrow, scoped): `lock_high()` / `lock_high_mut()` on `RawHandle`, `Handle<T>`
  and `HVec<T>`. The guard dereferences to a slice that `std::thread::scope` workers can borrow.
  The guard and the handle stay on the main thread (the guard is neither `Send` nor `Sync`). The
  scope ends the workers before the guard puts the state back. A resource's own handle belongs to
  the Resource Manager and is not locked this way: `Resource::to_handle()` copies its data into a
  handle the program owns, to lock or pin.
- **Pin** (hand over): `pin()` consumes a `RawHandle`, `HVec<T>` or `Handle<T>` (`T: Send +
  'static`) and gives a `Pinned<[u8]>`, `Pinned<[T]>` or `Pinned<T>`. It moves the block high,
  locks it and makes it unpurgeable. `Pinned` is `Send` (and `Sync` when `T` is), has a fixed
  length and no Memory Manager methods, so a long-running worker can own it while the window
  stays live. `unpin()` (main thread only) gives the handle back with its old state.
  `Pinned::<[u8]>::try_new_buffer(len)` does both steps for a large buffer. A `Pinned` dropped on
  another thread (or by a panic there, with `panic=unwind`) is handed back to the main thread.
  That needs no allocation and no Toolbox call. The main thread disposes of it at its next wait
  (the framework's event calls and loops, the console's waits), and at exit. One still held by a
  worker at exit is not disposed of by the program: the application heap goes with it, and the
  Process Manager frees its temporary memory.

**Lock high, briefly.** A locked block in the middle of the heap splits the free space, and later
allocations may fail. Lock for the length of one job; pin only while a worker really holds the
data. Both move the block to the top of the heap first (`MoveHHi`; not for temporary memory,
which is in another heap), so a lock leaves the rest of the heap free to compact.
`mac-toolbox/examples/pin_lend.rs` does all three (four scoped workers, a pinned buffer handed to a
worker and back, a resource's copy checksummed on a worker).

## A window written as for egui

`mac-toolbox-gui` is a second way to write an application, beside `mac-toolbox-app`. A window is a function that says what is in it and what a click does:

```rust
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

use mac_toolbox::gui::*;          // mac-toolbox with the feature `gui`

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

`mac-toolbox-gui/examples/` has a dialog, a small application and a game (`salt_road`), written on `mac-toolbox-gui` directly (`use mac_toolbox_gui::*;`); `mac-toolbox/examples/facade_counter.rs` is the counter through `mac-toolbox`. The same sources build for this computer against a pretend Toolbox, which is how `just test-gui` tests them. `CLAUDE.md` has the rules, the measurements and what is not done yet.

## async/await

`mac-toolbox-async` runs futures over the Mac's own asynchronous calls: the File Manager's and the Device Manager's calls with a completion routine (the 64K ROM has them), MacTCP's and Open Transport's, the Serial Driver's, and the Time Manager. A completion routine marks its call done and a small executor on the main thread polls the future that waited for it, so no threads are needed and the same code runs on a Macintosh 128K and on Mac OS 9:

```rust
#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use core::{pin::pin, time::Duration};
use mac_toolbox_async::{fs::File, io::IoBuffer, time::sleep, Executor};
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    let ticker = pin!(async {
        for _ in 0..5 { sleep(Duration::from_millis(100)).await; /* draw a dot */ }
    });
    let saver = pin!(async {
        let buf = IoBuffer::new(4096).expect("memory");
        if let Ok(mut f) = File::create("Log").await {
            let (_written, _buf) = f.write_owned(0, buf).await;   // the call owns the buffer until done
            let _ = f.close().await;
        }
    });
    let mut ex = Executor::<2>::new();          // no allocator: the tasks live on this stack
    ex.spawn(ticker).ok();
    ex.spawn(saver).ok();
    ex.run();
}
```

With an allocator (or std) there are `spawn_local` (and `try_spawn_local`, which gives the future back when memory is short) and `JoinHandle`, channels, `Notify`, `io::BufReader`, `join_all` and `select_all` (a wake polls only the child it is for); with std also a thread pool (`aio::pool`, below) and `spawn_blocking` (at most `BLOCKING_THREADS` threads at once; more closures wait their turn). A read or write future dropped in flight (by `select` or `timeout`) abandons its call, so a retry never gets the old call's result; `block_on` may be nested inside tasks as deep as the stack allows. Without an allocator the tasks live on the stack: about 400 bytes plus each future's own size while it runs (CLAUDE.md, "Stack (68k)"). Crates written for any executor work too: futures-util's `join!`, `select_biased!`, `FuturesUnordered` and `buffer_unordered`, and async-lock's `Mutex` and `Semaphore` have run on a Macintosh Plus. `select`, `join`, `timeout`, `sleep` and `interval` work everywhere. A future dropped while its call is in flight never leaves the system writing into freed memory: the call's block (and an owned buffer) is freed after the call completes. With std, `std::fs` and `std::net` stay the blocking APIs and `aio::fs`/`aio::net` are the asynchronous ones beside them. `CLAUDE.md` ("Async (aio)") has the design, what dropping does per source, and what has been run on which Mac.

In a window (`mac-toolbox` with the features `gui` and `async`), `ui.spawn` starts a task in the window's own event loop and gives a `Task` that ends it when dropped; the task changes `Shared` values and the window shows them (`ui` runs again only when a value it shows changed or a task ended):

```rust
async fn fetch(view: View) -> io::Result<()> {
    let mut s = timeout(Duration::from_secs(5), TcpStream::connect("10.0.2.2:47652")).await??;
    let greeting = timeout(Duration::from_secs(10), read_line(&mut s)).await??;
    view.greeting.set(Str::from_str(&greeting));                   // shown by the next `ui`
    fs::write("Feed", greeting.as_bytes()).await                    // the File Manager, asynchronously
}

#[window(id = 128, title = "Async Feed")]
impl Feed {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        ui.label(&self.view.greeting.get());
        if ui.add_enabled(!self.job.running(), Button::new("Fetch")).clicked() {
            self.job = ui.spawn(fetch(self.view.clone()));
        }
        if ui.add_enabled(self.job.running(), Button::new("Cancel")).clicked() { self.job.cancel(); }
    }
}
```

`ports/async_feed` is such an app written as a user would (its own crate, `mac-toolbox` its one dependency); `mac-toolbox/examples/async_plus` does timers, files and serial in a window on a Macintosh Plus without std, and `async_fetch` downloads into a file with progress on Mac OS 9.

In an `Application` (`mac-toolbox` with the feature `async`; `app` is a default) `ctx.spawn` starts a task in the application's event loop and gives the same `Task`, which the application keeps: dropping it ends the task. A task reaches the application through an `AppHandle`, whose `update` runs a closure with `&mut self` and the context between two events and gives back its result. With std, `pool::map` spreads work that computes over the thread pool:

```rust
let app = ctx.handle(self);
self.render = ctx.spawn(async move {                                // replaces, and so cancels, the last one
    let rows = pool::map(0..HEIGHT, move |y| scene.row(y)).await;   // off the main thread, in order
    let bytes = app.update(|me, ctx| me.show(rows, ctx)).await;     // on it, with the Toolbox
    if let Err(e) = fs::write("Picture", &bytes).await {
        app.update(move |me, ctx| me.report(e, ctx)).await;
    }
});
```

The pool (`aio::pool`: `run`, `run_with`, `map`) fits itself to the Mac. With Multiprocessing Services (Mac OS 8.6 and 9 on PowerPC) it runs one preemptive thread per processor. Where threads are cooperative it runs one, and the window gets its turn between two items of `map` or when a long closure asks `job.cancelled()`. On a Macintosh Plus, which has no threads, the closures run in the task itself, one item per pass of the event loop. Dropping the future cancels what has not begun. `spawn_blocking` has threads of its own, for closures that wait and do not compute. `mac-toolbox/examples/pool_window.rs` draws a Mandelbrot set this way, and `mac-toolbox-app/examples/tasks.rs` is a small program without std.

## AltiVec

`mac-toolbox-altivec` (the feature `altivec` of `mac-toolbox`, as `mac_toolbox::altivec`) uses the vector unit of a PowerPC G4 from code without `unsafe`. The program asks nothing about the processor: on a Mac without AltiVec, 68k ones included, the same calls give the same pixels with ordinary instructions.

```rust
use mac_toolbox::altivec::pixels;
use mac_toolbox::quickdraw::PixelBuffer;

let mut buffer = PixelBuffer::<u32>::new(320, 240)?;   // an offscreen world of 32-bit pixels
buffer.with_pixels(|buffer| {
    for (row, picture) in buffer.rows_mut().zip(picture.chunks_exact(320)) {
        pixels::blend32(row, picture, 128);            // half of each
    }
});
buffer.copy_to(&pen, 0, 0);
```

`pixels` has fills, blends, "over" with alpha, sprites with a transparent color and conversions between 16 and 32 bits. A loop of the program's own, on numbers as well as pixels, is written once with [pulp](https://github.com/sarah-quinones/pulp) (`mac_toolbox::altivec::pulp`, with an AltiVec backend added) and run with `mac_toolbox::altivec::dispatch`. `mac-toolbox-altivec/examples/altivec_fade.rs` is a small program with both pictures and a window. Rust's `std::simd` (nightly) works inside `dispatch` as well.

Large tables of numbers go in temporary memory, outside the program's partition: a `TempBuffer` (`mac_toolbox::memplan`) starts at a multiple of 16 bytes. Seen as `mac_toolbox::altivec::Aligned<[f32; 4]>`, its numbers are loaded with one AltiVec instruction per vector instead of four.

**It needs a toolchain whose LLVM marks the vector registers for Mac OS 9 (VRSAVE).** With an older one a program that has threads gets wrong pixels now and then. In a program with std an older toolchain is recognized, and AltiVec is not used.

## Editor

`.vscode/settings.json` sets rust-analyzer up for this compiler, using the server that comes with the VS Code extension. It needs the proc-macro server built by the compiler command above. `CLAUDE.md` explains each setting.

## More

`CLAUDE.md` is the detailed reference: linking, resources, the generated bindings, callbacks, networking, A/UX, old 68k systems, and what has been run on which emulator.

## License

MIT OR Apache-2.0
