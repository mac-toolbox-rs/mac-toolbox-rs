# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

mac-toolbox-rs provides safe Rust bindings for Classic Mac OS development, for three targets from one source:

- **PowerPC** (`powerpc-unknown-macos9`, System 7.1.2 to Mac OS 9): PEF applications; Toolbox calls are imports from InterfaceLib and the other shared libraries.
- **68k** (`m68k-unknown-macosclassic`): an application with one CODE resource; Toolbox calls are A-line traps made with inline assembly. The framework runs on a Macintosh Plus with System 3 as well as on later Macs.
- **A/UX** (`m68k-unknown-aux`): a UNIX program that is also a Toolbox application. The same 68k bindings; see "A/UX" below.

The compiler is upstream Rust with a small patch, built against clang-retro's LLVM. The bindings and the linkers come from the clang-retro Mac SDK.

## Build Commands

```bash
# List all available commands
just --list

# List available examples
just examples

# Build a core example (PowerPC, or 68k with the -68k recipe)
just build-example <name>              # e.g., just build-example handles
just build-example-68k <name>

# Build an app framework example
just build-app-example <name>          # e.g., just build-app-example toolbox_demo
just build-app-example-68k <name>
just build-app-example-aux <name>      # A/UX (also build-example-aux)

# Build an example of the mac-toolbox facade (the one-dependency crate)
just build-facade-example facade_demo          # also -68k and -aux; facade_counter needs `gui`

# Build a mac-toolbox-gui example, and run all of them on this computer
just build-gui-example <name>          # e.g., just build-gui-example counter
just build-gui-example-68k <name>      # also build-gui-example-aux
just test-gui

# Build with feature flags
just build-example panic_alert panic_alert

# Complete workflow: build + deploy to the emulator's shared folder (PowerPC)
just release <name>

# Type check all crates, for all three targets
just check

# Regenerate the bindings from the SDK's API definitions (needs python3 with PyYAML)
just regenerate-bindings
```

Plain cargo works too: `cargo build -p mac-toolbox-app --example toolbox_demo --release --target m68k-unknown-macosclassic`.

## Linking

rustc's linker for both targets is `tools/mac_link.py` (through `tools/mac-link-ppc` and `tools/mac-link-68k`, set in `.cargo/config.toml`). It takes rustc's `ld`-style arguments and runs the SDK's linkers:

- PowerPC: `peflink.py` (XCOFF objects to PEF). The entry point is `main`.
- 68k: `codelink.py` (ELF objects to one CODE resource), with the SDK's `start.S` first. That start code relocates the program and calls `main`. It is assembled with clang-retro's clang at link time.

It then adds the resources the `mac-toolbox-rsrc` macros defined (see Resources below) and writes `<name>` (a Mac file with both forks) and `<name>.bin` (MacBinary).

A program that uses std (a `libstd-*.rlib` among the inputs, or std's start function in the one object of an LTO build) is linked as the SDK links a C program: the C library's start-up (`start.S -DMAC_LIBC` on 68k, the entry point `__crt_main` on PowerPC) and, after rustc's inputs, `libmacconsole.a`, `libmacos.a`, `libc.a` and `libmacrt.a` from `MAC_CLIB` (default `../toolchain-macos9/test-programs/rust-std/clib/gc`). The framework's `std` feature defines the console functions itself, so `libmacconsole.a`'s window is not used by its programs.

A program built with `panic=unwind` (rustc then passes `-lunwind`; see "Rust's standard library") also gets LLVM's `libunwind.a` from `MAC_UNWIND/<cpu>` (default: beside the C library), before the C library. A `panic=abort` program links exactly as without it.

**In an installed toolchain** (`rustup toolchain link`, see README.md) `mac_link.py` is bundled in `<sysroot>/lib/rustlib/<host>/bin/mac-link/` with the SDK's linkers in `sdk/` beside it, behind two wrappers named `peflink` and `codelink` (the linker names of the built-in targets). It then finds the C library, `libunwind.a` and the 68k start code assembled in advance in `<sysroot>/lib/rustlib/<target>/lib/self-contained/` (from rustc's `-L` folders, the folder of the sysroot's rlibs, or its own place), and needs no SDK, no clang, no `.cargo/config.toml` and no variable; `MAC_SDK`, `MAC_CLIB`, `MAC_CLANG` and `MAC_UNWIND` still win. The Finder info is set with `setxattr(2)` (no `xattr` command). The dev profile links on PowerPC too (incremental builds name rustc's symbol list `*.rustc_link_symbols.<session>.rcgu.o`).

```bash
# Show rustc's linker arguments and the SDK linker's command line
just build-example-verbose <name>

# Force a re-link (cargo does not re-link unchanged binaries)
rm target/powerpc-unknown-macos9/release/examples/<name>*
```

Options go through rustc as `-C link-arg=--mac-name=...`, `--mac-creator=CCCC`, `--mac-type=TTTT`, `--mac-size=KB` (the `SIZE` resource's preferred partition), `--mac-min-size=KB` (its minimum; default `--mac-size`), `--mac-stack=BYTES` (the main thread's stack, with a `K` or `M` suffix allowed, at least 16 KiB; made by the C library's start-up, so std programs only on 68k, any program on PowerPC through the `cfrg`) and `--mac-stack-paint` (the C library paints the stacks, for `__mac_stack_peak`). `MAC_SIZE`, `MAC_MIN_SIZE`, `MAC_STACK` and `MAC_STACK_PAINT=1` in the environment do the same for every program of one build; there `MAC_STACK` and `MAC_STACK_PAINT` are left out with a warning for programs they cannot apply to (A/UX, 68k without std), where the link-arg forms stop the link. The SDK linker stops when the values cannot work: a minimum partition that cannot hold the program (on PowerPC its data section: the code is loaded outside the partition), the stack and 32 KiB of heap. Without `--mac-stack` a std program's main stack is 64 KiB, less in a small partition. `tools/mac_link.py`'s docstring has the details.

Things to know:

- **No cross-crate LTO on PowerPC.** rustc cannot read LLVM bitcode back out of XCOFF objects, so the workspace profile has `lto = false`. The 68k recipes turn it on (`CARGO_PROFILE_RELEASE_LTO=fat`), which makes a 68k application about a third smaller.
- **`tools/mac_link.py` writes the resource fork itself** (`write_fork`), with resource names and attributes. The SDK's writer has neither; it is still used for the MacBinary wrapper.

## Resources

A resource macro (`#[menu_rsrc]`, `#[modal_dialog_rsrc]`, `#[resource(...)]`, and the panic alert that `#[mac_main]` adds) puts the resource's bytes into the compiled crate, as a static in the object file section `.mac_rsrc`. `mac-toolbox-rsrc-macros/src/registry.rs` describes the record. Nothing refers to those statics, so the SDK's linkers leave them out of the program; `tools/mac_link.py` reads them from the object files rustc hands it and writes them to the resource fork.

- **An application gets the resources of the code it is made of:** its own and those of every crate it links, built with the same features and for the same CPU. There is no shared file, so plain `cargo build --examples` is as good as the `just` recipes, and nothing needs clearing or recompiling.
- **Two definitions of one type and ID:** the one earlier on the link line is used (the program's own objects come first), and the link prints a warning if the data differs.
- **A library crate's resources come along** whenever the crate is linked, whether or not the program uses that part of it.
- **Names and attributes:** every resource macro takes `name = "..."` and `purgeable`, `preload`, `locked`, `protected`, `sys_heap` (`= true`). Without them a resource has no name and no attributes.
- **`ditl: SOME_CONST` in a dialog or alert** names a `DITL` by its constant, in this crate or another, defined before or after. The macro leaves the ID's two bytes empty and rustc writes them when it evaluates the static (`registry::Patch`), so a constant of the wrong resource type is a type error. An ID anywhere else (`mbar_def![FILE_MENU.get(), 129]`, an icon item's `id`) may be a constant expression too.
- **One encoder:** `mac-toolbox-rsrc-macros/src/encode.rs` holds every layout, and both macro styles go through it. So do the macros of `mac-toolbox-gui-macros`: a proc-macro crate cannot export functions, so that crate compiles the same `encode.rs`, `registry.rs` and `macroman.rs` with `#[path]`. Its tests compare with bytes Apple's Rez produced. `binary_emitter.rs` reads the `#[resource(...)]` style; it reports a field it does not know or a value it cannot read instead of using a default. Text is MacRoman, and a character MacRoman lacks is an error.
- **Alerts and dialogs before System 7:** the resource ends with the System 7 position word (alerts: the alert position of the main screen; dialogs: centered), which older systems ignore. There the bounds are used as they are, so give them real screen coordinates and not `[0, 0, height, width]`. An `alert!` without `stages` is silent (`0x4444`); `0x5555` beeps.
- **Checking a fork:** `just check-resources [name]` (`tools/check-resources.py`) checks a built application's fork on the host: its structure, that Apple's DeRez decodes every resource with Apple's templates, and that Rez compiles the text back to the same bytes, names and attributes. It needs `/usr/bin/Rez` and `/usr/bin/DeRez` and the templates in `../Retro68/InterfacesAndLibraries/Interfaces/RIncludes` (`MAC_RINCLUDES` names another folder). `examples/resource_check.rs` is the same check on the Mac: it defines every type and lists what the Resource Manager finds.
- **Only the two Mac targets get the statics** (`#[cfg(target_arch = ...)]`), so a host build for rust-analyzer or tests is not affected.
- **The `.bin` file goes beside the program:** in `examples/` for an example, and in the folder above `deps/` for a package's own binary.

## Crate Architecture

```text
mac-toolbox-rs/
├── mac-toolbox          # The facade: the one dependency a program needs; re-exports the crates below and their macros
├── mac-toolbox-sys      # Raw bindings, generated from the clang-retro Mac SDK (gen/gen_bindings.py)
├── mac-toolbox-base     # Safe abstractions over sys alone: handles, strings, windows, QuickDraw, events, files, networking (without std)
├── mac-toolbox-core     # Re-exports base under the same paths; adds menus, dialogs, controls, TextEdit, resources, sound, p!/m!, prelude
├── mac-toolbox-app      # High-level app framework with typestate initialization
├── mac-toolbox-gui      # GUI layer written as for egui; windows and menus become resources at compile time
├── mac-toolbox-gui-macros   # #[window], #[menu_bar], p_rsrc!() behind it
├── mac-toolbox-macros   # #[mac_main], p!(), m!() proc macros
├── mac-toolbox-rsrc     # Resource fork generation
├── mac-toolbox-rsrc-macros  # Resource definition macros
├── macpak               # CLI tool that gives a PEF binary made some other way a cfrg, SIZE and vers (not used by the build; it leaves a file that already has a resource fork alone unless given --replace)
└── tools                # mac_link.py (rustc's linker for all three targets), check-resources.py (Rez/DeRez check), run-on-plus.py (Snow test), net-echo.py (echo server for net_check)
```

**Dependency flow:** sys → base → core → app (macros and rsrc are compile-time support). `mac-toolbox-gui` stands beside `mac-toolbox-app`, on sys and core; neither needs the other. `mac-toolbox` sits on top of all of them (see "The mac-toolbox facade").

**mac-toolbox-base** is the part of core that the standard library port can build on: it depends on `core` and `mac-toolbox-sys` only (no proc-macro crate, no panic handler, no global allocator), and has the feature `rustc-dep-of-std` for a build as a dependency of std (as `libc` has; `mac-toolbox-sys` has it too). core re-exports each of its modules (`pub use mac_toolbox_base::{collections, events, net, quickdraw, strings, ...}`), so `mac_toolbox_core::windows::Window` and every other old path still work; code in base must not use `p!` or `m!`, whose expansion names `::mac_toolbox_core`. Two things stay in core because they need core's other dependencies: `windows::WindowTemplate` (implemented for a `mac_toolbox_rsrc` type; `src/window_template.rs`, re-exported into `windows`) and `alloc::MacAllocator`. The base's `utf8` and `alloc` features are switched on through core's features of the same names.

## The mac-toolbox facade

`mac-toolbox` (folder `mac-toolbox/`, lib `mac_toolbox`) is the crate a program depends on: with it as the only dependency every macro, proc and `macro_rules!`, expands correctly. It has no code of its own beyond re-exports, the preludes and a few `macro_rules!` (no resources, no `#[used]` statics, no build script), so linking it changes nothing in a program.

```toml
[dependencies]
mac-toolbox = { path = "../mac-toolbox-rs/mac-toolbox" }        # features: std, gui, utf8, panic_alert, alloc; default: app
```

**Layout.** The root is `mac-toolbox-core`'s (`pub use mac_toolbox_core::*`, on the Mac targets), so `mac_toolbox_core::x` is `mac_toolbox::x` (and `mac_toolbox_macros::x`, including `manager` with `app`), except `prelude`: `mac_toolbox::prelude` is the facade's (the app prelude with `app`), and core's prelude is `mac_toolbox::core_prelude`; `#[mac_main]`, `#[manager]`, `p!` and `m!` there are the facade's. `app` (feature `app`, a default) is `mac-toolbox-app` plus `#[manager]` and `app::prelude`; `rsrc` is `mac-toolbox-rsrc` with the facade's resource attributes; `gui` (feature `gui`) is `mac-toolbox-gui` with the facade's `#[window]`, `#[menu_bar]`, `p_rsrc!`, `run_app!` and `run_dialog!`. `prelude` is the app prelude (core's without `app`) plus `#[mac_main]`, `p!`, `m!`, `init` and the eight resource attributes; `core_prelude` is core's with the same macros. Gui programs import `mac_toolbox::gui::*` and not the prelude: `Window`, `Menus`, `Rect` and `#[menu_bar]`/`#[window]` mean other things there. `__private` (hidden) holds what the macros' output names: `core`, `sys`, `rsrc`, `app`, `gui`, the three macro crates, and the two helper macros below.

**Features.** `default = ["app"]` (app adds no resources; the linkers drop what is not called). `gui` is not a default, because linking mac-toolbox-gui always brings its stock `ALRT`/`DITL` 20000 and 20001. `std`, `utf8`, `alloc` and `panic_alert` are forwarded to core, app and gui (each only if present). `sys`, `core` and `app` are dependencies on the two Mac CPUs only (sys does not build for the host: E0570, the Pascal ABI), as in mac-toolbox-gui; on the host the facade has `rsrc`, the macros and `gui` with its pretend Toolbox, so `cargo test -p mac-toolbox --features gui` runs `examples/facade_counter.rs` from a script, as `just test-gui` does. `facade_demo` is a Mac program whose items are in a module under `cfg` of the two Mac CPUs; on the host it is an empty `fn main`, so plain `cargo test -p mac-toolbox` and `cargo check -p mac-toolbox --all-features --all-targets` work there.

**How the macros find the facade** (`mac-toolbox-rsrc-macros/src/root.rs`, compiled into all three macro crates with `#[path]`). Each proc macro has a second, hidden entry point, `__facade_<name>` (`__facade_mac_main`, `__facade_manager`, `__facade_p`, `__facade_m`, `__facade_menu`, `__facade_window`, ... in the rsrc and gui macro crates), and the facade re-exports those under the ordinary names. A facade entry runs the ordinary macro and then rewrites each path that starts with `::mac_toolbox_core`, `::mac_toolbox_rsrc`, `::mac_toolbox_sys`, `::mac_toolbox_app` or `::mac_toolbox_gui` to `<root>::core`, `<root>::rsrc`, ... (`root::rebase`, which keeps every other token and span; the `registry::Patch` strings are parsed into tokens before that, so they are rewritten too). The root is `::mac_toolbox::__private`; an attribute's optional first argument `crate = <path>` makes it `<path>::__private`, which a renamed dependency needs (`#[mac_main(crate = mtb)]`), or the program writes `extern crate mtb as mac_toolbox;`. Function-like macros get the root as `$crate` from the facade's `macro_rules!` wrappers (`p!` writes `__facade_p!(($crate::__private) ...)`), and `run_app!`/`run_dialog!` write `#[__facade_mac_main(crate = $crate)]`, so those work under any name. The root is only ever handled as tokens, never as a string, so `$crate` keeps its meaning.

- **The ordinary entry points are untouched**, so code on the individual crates gets the tokens it always got. Checked: every example that `just build-examples` builds, the 68k examples with `lto = fat`, `panic_alert` and the three std examples (66 programs, both CPUs), built from the commit before the facade and after it in the same folder (`-C metadata` follows the package's path): data and resource forks identical.
- **The panic alert** under the facade follows the facade's feature `panic_alert`: `#[mac_main]` writes `<root>::panic_handler!{}`, a macro the facade defines twice under `cfg`. (With `std` nothing is written: `mac-toolbox-base` installs the hook itself, see "Rust's standard library".) The ordinary `#[mac_main]` still writes `#[cfg(feature = "panic_alert")]`, which is checked against the program's own features (and warns `unexpected_cfgs` in a program that has none); facade programs declare no feature and get no warning.
- **The program's own paths** inside a facade macro's input are kept as written: the facade entry renames the crates' names in the program's tokens before the macro runs (`root::protect`), rewrites the output, then renames them back (`root::unprotect`; both in `root::facade_attribute`). So a mixed program that writes `::mac_toolbox_app::AppBuilder` in a `#[mac_main]` body still compiles when the facade's own `app` feature is off. Only what the macro wrote goes through `rebase`.
- **Legacy `p!`/`m!` do not leak through the facade.** Core's `prelude::strings` re-exports core's own `p!`/`m!` (their output names `::mac_toolbox_core`); the facade's `core_prelude::strings` and `app::prelude::strings` are its own modules with the facade's `p!`/`m!`, and every other place (root, `prelude`, `core_prelude`, `app::prelude`, `rsrc`, `gui`) re-exports the facade's macros explicitly over the globs.
- **Mixed programs** (the facade and an individual crate) work: each crate is there once, and the macros used through each path write their own paths.
- **rust-analyzer** needs nothing new (no new proc-macro crate); not tried on a facade program.

What has been run (2026-12-16, toolchain `classic-mac-proto`, zero `.cargo/config.toml`, programs outside the workspace whose one dependency is `mac-toolbox` by path, made with `cargo new` and `cargo add` in a clean environment, std's journey script style): `myapp` (std: a window, menus, `std::fs`, a thread with a channel, `std::net`) on Mac OS 9.2.1 as PowerPC and as 68k (with the runner's echo server), on the Quadra 800 and on the Plus (no thread there, as expected); a no_std window program on the Plus and Mac OS 9; a gui program (no_std, `run_app!`, `#[window]`, `#[menu_bar]`, `p_rsrc!`) on the Quadra 800, Mac OS 9 and the Plus; the panic alert from the facade's feature on the Plus and Mac OS 9; a renamed dependency (`mtb`, `#[mac_main(crate = mtb)]`) on the Plus. A/UX was not built: the toolchain used has no `m68k-unknown-aux` sysroot.

## Toolchain

Sibling folders under `/Users/kirk/repos/classic-mac/projects/`:

- **rustc:** `rust-lang-rust/build/host/stage1/bin/rustc`: upstream Rust plus our patch (the branch `main` of github.com/kirkbrauer/rust-classic-mac, the remote `fork`; upstream is `origin`; the classic Mac OS std port, unwinding included, is on the local branch `std-macosclassic`, checked out and not yet merged, as is this repository's matching work), which adds the three targets and `extern "pascal"`; its standard library for A/UX builds against `libc-classic-mac-aux` (the branch `aux` of github.com/kirkbrauer/libc-classic-mac-aux). `core` and `alloc` are built for all three; `std` cargo builds with the program (`-Zbuild-std`): for A/UX over A/UX's C library, for the two classic Mac OS targets over the SDK's C library (see "Rust's standard library"). After rebuilding the compiler run `cargo clean` here: cargo does not notice that a compiler with the same version has changed. `rustdoc` beside it is for doctests on the host (`cargo test -p <crate> --target aarch64-apple-darwin`). Build everything together, `./x build --stage 1 library src/tools/rustdoc proc-macro-srv-cli` with `LIBRARY_PATH=/opt/homebrew/lib`: `x` rebuilds the sysroot for what it is asked for, so building one alone removes the others (the Mac targets' `core`, `rustdoc`, or rust-analyzer's proc-macro server in `stage1/libexec`).
- **LLVM:** `clang-retro-llvm/build` (clang-retro's fork). rustc is built against it; its `clang` assembles the 68k start code and compiles the 68k glue, two of the SDK's C sources included (`mac-toolbox-sys/build.rs`; `MAC_CLANG` and `MAC_SDK` override the paths).
- **SDK:** `clang-retro-mac-sdk`: `defs/*.yaml` (the API definitions the bindings are generated from), `tools/link/` (the linkers and `imports.json`, the list of what each shared library exports), and the simulators `tools/simppc.py` and `tools/sim68k.py`.
- **Targets:** `powerpc-unknown-macos9`, `m68k-unknown-macosclassic` (the name is provisional) and `m68k-unknown-aux`.

The earlier toolchain (`rust-classic-mac`, `llvm-classic-mac` with `ld.lld -flavor pef`, bindgen over Apple's headers) is no longer used by this project.

## Editor (rust-analyzer)

`.vscode/settings.json` sets rust-analyzer up for this toolchain; the server is the one that comes with the VS Code extension (no `server.path`).

- **Compiler and library sources:** `cargo.sysroot` is `rust-lang-rust/build/host/stage1`. rust-analyzer finds its proc-macro server there (`libexec/rust-analyzer-proc-macro-srv`, built by the command above). It has to come from this compiler: the server of a released toolchain cannot load macros that this compiler built, and without one every `p!`, `#[mac_main]` and resource macro is an unresolved-macro error.
- **cargo:** `cargo.extraEnv` sets `RUSTUP_TOOLCHAIN` to `rust-lang-rust/build/host/stage0` (the cargo the compiler was built with) and `RUSTC` to the stage 1 compiler. Left alone, rust-analyzer sets `RUSTUP_TOOLCHAIN` to the sysroot folder, which has no cargo, and rustup then runs the cargo of whichever nightly is installed. `RUSTC` is needed because rust-analyzer also runs cargo in the library sources, where `.cargo/config.toml` does not apply.
- **Target:** `cargo.target` is `powerpc-unknown-macos9`, so 68k-only code (`#[cfg(target_arch = "m68k")]`) is shown as inactive. For the 68k or A/UX view, change the target there and in `check.overrideCommand`.
- **Check on save** runs `cargo check` on `mac-toolbox-base`, `mac-toolbox-core` and `mac-toolbox-app` (library and examples) for that target.

## Bindings (mac-toolbox-sys)

`src/generated.rs` is written by `gen/gen_bindings.py`; do not edit it by hand. For each call in the SDK's definitions it writes:

- **PowerPC:** an `extern "C"` import with the symbol `__imp_<Name>`, if a shared library exports the call. A result of one or two bytes is read as 32 bits and truncated.
- **68k:** an `#[inline(always)]` function that pushes the arguments as a Pascal caller does (or loads registers) and executes the trap word, a dispatcher's selector included. Communications Toolbox calls put their arguments in a block that A0 points at.
- **68k glue:** calls with no trap of their own (the File Manager's high-level calls such as `FSOpen` and `GetVInfo`, the C-string variants, about 400 in all) are C code in the SDK's headers. The generator writes a wrapper for each to `src/glue68k.c`; `build.rs` compiles that file with clang-retro's clang into a static library that goes into the crate. Without clang-retro's clang beside this repository and with neither `MAC_CLANG` nor `MAC_SDK` set (a user of an installed toolchain), `build.rs` links `prebuilt/m68k/full/libmtbglue68k.a` (or `prebuilt/m68k/std/` with the feature `std`) instead. `tools/prebuild-glue.py` makes both by running `build.rs` itself (`just prebuild-glue`; after `regenerate-bindings`, a change to `build.rs`, `src/glue68k*` or the SDK's sources), and `just check-glue`, part of `just check`, fails when they no longer match a fresh build. Every wrapper takes and returns 32-bit integers (a structure by address), so the two compilers cannot disagree on the call. The 68k linker drops the wrappers a program does not use.
- **68k Open Transport:** the 64 calls the SDK's `runtime/libc/otnative.c` implements (`ot68k-names.h` lists them; every call `mac_toolbox_core::net` uses is among them) are glue wrappers too. `build.rs` compiles that file and `aslm.c` from the SDK, unchanged, into the same library: they reach Apple's 68k Open Transport libraries through the Apple Shared Library Manager. `src/glue68k_support.c` and `src/glue68k-include/` stand in for the C library those two files expect (`atexit`, and the second, MacTCP-based form of each call, which here fails with `kOTNotFoundErr`).

It also writes the types (68k alignment: `#[repr(C, packed(2))]`), constants (`consts::`), and low-memory global accessors (`LMGet...`/`LMSet...`). `gen/left-out.txt` lists what each CPU does not have and why. On 68k that is: the rest of Open Transport (51 utility calls such as `OTInitInetAddress` and the list and timer calls, which are stubs that fail with `kOTNotFoundErr`), and about 80 calls for which the SDK has no 68k code (Navigation Services, the Name Registry and the like; the MacTCP resolver is in `mac_toolbox_core::net::mactcp` instead).

**Callbacks.** A callback type such as `ControlActionProcPtr` is `Option<unsafe extern "pascal" fn(...)>`. `extern "pascal"` is this toolchain's addition to rustc (`#![feature(abi_pascal)]` in the crate that writes the function): the Pascal convention on 68k, the C convention on PowerPC. The Toolbox takes a `...UPP`; make one with the generated `New<Name>UPP(Some(function))`. On PowerPC that builds a routine descriptor (`NewRoutineDescriptor` with the generated `upp<Name>ProcInfo`), on 68k it is the function itself. A callback type is left as an untyped `ProcPtr` when it takes arguments in registers, uses floating point or a result of more than 4 bytes, or names a type the SDK does not define (`gen/left-out.txt` lists them). Application code should not need any of this: `mac_toolbox_core::controls` has the one action procedure there is (see "No `unsafe` in application code" below).

`Point` is a `u32` and `Boolean`, `Style`, `OSType` and `ResType` are unsigned, as the crates above expect. Integer types otherwise follow the SDK (`EventRecord.what` is `i16`, for example).

## Managers and shared libraries

A manager's `shutdown()` runs only if the manager is in the application's set (`ManagerSet::shutdown_all`), so a program links only the code of the managers it uses. An application built with `.standard()` imports from InterfaceLib alone; one built with `.network()` (without std only, see Networking) also imports the Open Transport libraries.

## Networking

**The rule: with the feature `std` a program's networking is `std::net`; without std it is `mac_toolbox_core::net`.** `std::net` works from any thread: the program makes its blocking calls on a worker and sends the outcome to the main thread through `std::sync::mpsc` (`mac-toolbox/examples/net_window.rs`, `mac-toolbox-app/examples/std_demo.rs`). Everything below is the framework's own networking, for programs without std, and with `std` it is not there at all:

- **Not exported.** `mac-toolbox-base` compiles `net` only under `cfg(not(feature = "std"))` and defines the hidden `__with_net! { items }` (the items without std, nothing with it; core re-exports it). Every crate above writes its networking inside that macro: core's `net` re-export and `prelude::net`; the app's `OpenTransport` manager (`manager/optional.rs`), `NetworkManagers`, its `HasManager`/`Contains` impls, the `Network` subsystem (`ctx.get::<OpenTransport>()`), `AppBuilder::network()`, `NetCtx` and their re-exports in `lib.rs` and the prelude; the facade gets all of it through `pub use mac_toolbox_core::*` and `mac_toolbox_app::*`. So the decision is base's feature alone: cargo unifies features per crate, and `std` turned on in base by any crate of the build (the facade's `std`, or core's, app's or gui's) hides the framework's networking in every crate, also in one built without `std` itself (a program on `mac-toolbox-app` without std and `mac-toolbox-core` with std compiles, and `mac_toolbox_app::OpenTransport` is not there). A program that names one of them does not compile: ``cannot find `net` in `mac_toolbox` ``, and rustc suggests `use std::net::TcpStream;` by itself; `AppBuilder::network()`: no method named `network`; `#[manager(depends_on = NetworkManagers)]`: no `NetworkManagers` in `...::app::manager`.
- **The feature hides it, not std itself.** A program with a plain `fn main` that uses std but leaves the framework's `std` feature off still gets `mac_toolbox::net` (it builds and links for both CPUs; tried 2026-12-17, not run): nothing in a library can tell that std is linked. That combination is not supported (the framework is then not fitted to the C library either: start-up, exit, the console); a std program turns `std` on.
- **Not started, not closed, not linked.** No `InitOpenTransport`, no exit hook for Open Transport or MacTCP, no `net::idle` (the event loops never called it anyway). Compared with the commit before (3323d25), every std program is smaller by what of `net` was linked though never called (its panic locations and `assert_main` names, `net::OpenTransport::init`, `net::mactcp::MacTcp::open`, ..., were in the files): PowerPC data fork 4,828 to 4,948 bytes less (`std_core` 404,156 to 399,328, `std_demo` 488,340 to 483,408, `threads_window` 460,208 to 455,260), 68k without LTO resource fork 536 to 584 bytes less (`std_demo` 295,273 to 294,689); with fat LTO the 68k std programs do not link with the installed toolchain `classic-mac-proto` (`codelink`: `undefined symbol free`), at 3323d25 as after this change.
- **Without std nothing changed:** the no_std build of every example (both CPUs, 68k also with fat LTO, `panic_alert`, the facade's) is byte-identical to the commit before. The examples that show `net` (`net_check`, `tcp_client`, `tcp_chat`, `http_simple`, `udp_echo` in mac-toolbox-app, `dns_lookup`, `tcp_client`, `http_simple`, `udp_echo` in mac-toolbox-core) are programs without std (as all those crates' examples, they never built with `std`: `#[mac_main]`'s panic handler clashes with std's); each ends with a `compile_error!` under `cfg(feature = "std")` that says to use `std::net`.
- **A/UX** keeps its networking without std, like the other targets, and loses it with `std` (one rule; checked without std only: the compiler at hand builds no std for A/UX).
- **Run (2026-12-17, the std port's runner):** `net_window` on Mac OS 9.2.1 with `--net` as PowerPC and as 68k: greeting and echo in the window, the echo server saw one TCP connection with the 10 bytes; on the Quadra 800 (no TCP/IP in its System) the window says `NetworkDown` and the program goes on. `net_check` (no_std, the same file as before) on Mac OS 9.2.1 as PowerPC and as 68k with `tools/net-echo.py`: every step `ok`. Compile-fail programs (both CPUs): `mac_toolbox::net::TcpStream`, `net::idle`, `net::mactcp`, `prelude::net`, `core_prelude::net`, `add_manager::<OpenTransport>()`, `.network()`, `ctx.get::<app::OpenTransport>()`, `Application<NetworkManagers>`/`NetCtx`, `app::Network`, `#[manager(depends_on = NetworkManagers)]` with the facade's `std`; `mac_toolbox_core::net` and its `prelude::net` with core's `std`; `mac_toolbox_app::OpenTransport` and `.network()` with app without std and core with it. The controls build: `std::net` from a thread with `std`, the mixed program's `.standard()`, and all of the above in one program without std.

Two interfaces, both for PowerPC and 68k, both run by `examples/net_check.rs`:

- **Open Transport** (`mac_toolbox_core::net`: `OpenTransport`, `TcpStream`, `TcpListener`, `UdpSocket`, `DnsResolver`). PowerPC imports the Open Transport shared libraries; `mac-toolbox-sys/src/ot_glue.rs` is the client glue Apple's static library had (the calls that take the client record). 68k goes through Apple's 68k Open Transport libraries (see Bindings); `InitOpenTransport` fails with `kOTNotFoundErr` on a Mac that has only MacTCP.
- **MacTCP** (`mac_toolbox_core::net::mactcp`: `MacTcp`, `TcpStream`, `UdpSocket`, `Resolver`): the `.IPP` driver's control calls and the `dnrp` name resolver, written in Rust. Open Transport keeps both working, so this runs wherever TCP/IP is set up. Every call waits for the driver and takes a time limit in seconds.

Things to know:

- **A blocking `OTRcv` waits until the whole buffer is full** or the connection ends, so `TcpStream::recv` on a blocking stream asks without blocking and waits itself (`net::idle()` in a loop). Use the same pattern for any other wait that does not return to the event loop.
- **Internet services open with `kDefaultInternetServicesPath` (-3).** A configuration made from `"tcp"` opens too, but its lookups fail with `kOTBadNameErr`.
- **Exit hooks:** `processes::at_exit` registers a function that `exit_to_shell` runs (when `main` returns, on quit, after a panic alert); with `std` a return from `main` or `std::process::exit` runs them too (see "Rust's standard library"; such a program has no `net`, so no hook of it). `OpenTransport::init` registers `CloseOpenTransport`, and `MacTcp::open` registers the release of every stream that still exists. Without that, a program that ends with a MacTCP stream open stops the whole Mac. On 68k `exit_to_shell` also runs `sys::run_exit_functions()`, which ends the program's use of the Shared Library Manager.
- **Error numbers:** XTI errors are -3150 to -3180 (`kOTNoDataErr` is -3162), UNIX-style ones -3200 to -3278; `OTError::from_os_status` maps both.
- **Testing:** `just net-echo` (`tools/net-echo.py`) runs a TCP and UDP echo server on the host at 127.0.0.1:7007, which a guest of QEMU's user network reaches as 10.0.2.2. `net_check` sends a line over each interface, looks up `example.com`, and prints `ok` or `FAILED` per step; the server logs what arrived.

## A/UX

A/UX runs Macintosh applications as UNIX processes, and a UNIX program may call the Toolbox. The target `m68k-unknown-aux` (`target_os = "aux"`) compiles the same 68k code as the classic target, so the trap bindings, the glue and the resource macros are used as they are. What differs is in four places, each under `#[cfg(target_os = "aux")]`:

- **Linking:** `tools/mac-link-aux` (`mac_link.py aux`) runs `aux-link.py --mac` from `../toolchain-classic-mac-aux/` (`AUX_TOOLS` names another folder; github.com/kirkbrauer/toolchain-classic-mac-aux), which links with A/UX's start-up code `maccrt0.o` and its shared Toolbox and C libraries. The resources go to a second file, `%<name>`, beside the program (AppleDouble): copy both to A/UX. A `SIZE` resource is added when the program defines none (`--mac-size=KB`, default 512). `MAC_LINK_MAP=<file>` writes the link map.
- **A5:** every Toolbox trap needs A5 to be the Mac's `CurrentA5`, and a UNIX process does not start that way. `processes::enter()` loads it; `#[mac_main]` calls that first thing, and with `std` the first `init::init_graf` does (the app framework, mac-toolbox-gui and the panic alert start the Toolbox through it). The compiler never uses A5 on this target, so it stays.
- **Exit:** `exit_to_shell` ends with the C `exit` (in A/UX's `maccrt0.o` that is `_exit`), not the `ExitToShell` trap. `abort` is the C library's.
- **QuickDraw globals:** `qd_globals_mut_ptr()` gives A/UX's own (`*__tb_qdVars`, in the shared Toolbox library), not a static of this crate. After a program ends, A/UX closes its windows from another process using the dead program's A5; with the globals in the program's data that was a "bus error" alert after Command-Q.

A program that also wants Rust's standard library is an ordinary `fn main()` (no `#[mac_main]`, no `#![no_std]`) that depends on `mac-toolbox-core` with `std`; the first `init::init_graf` calls `processes::enter()`, so only a Toolbox call before the Toolbox is started needs that call in the program: `../toolchain-classic-mac-aux/rust-toolbox/` is one (it calls `enter()` itself, which does no harm), and that folder's README has what was learned about A/UX and what was run. Give a string to the Toolbox as a Pascal string (`p!`), never through A/UX's C glue, which rewrites the string in place.

Tested on A/UX 3.1.1 (a Macintosh IIx in Snow): `toolbox_demo`, with its menus, About dialog, keys, a mouse click, the scroll bar and its action procedure (an `extern "pascal"` callback), and Command-Q; and `resource_check`. The other 16 examples build for A/UX but were not run there; networking was not tried (the Open Transport glue is linked).

## Rust's standard library (feature `std`)

A program for PowerPC or 68k may use std and the framework together. std runs over the clang-retro Mac SDK's C library (see "Linking"), which then owns start-up, the heap and exit; the framework's crates have a feature `std` (`mac-toolbox-sys`, `-base`, `-core`, `-app`, `-gui`; each turns on the one below) that fits them to it. `examples/std_demo.rs` (mac-toolbox-app), `examples/std_counter.rs` (mac-toolbox-gui) and `examples/std_core.rs` (mac-toolbox-core alone, with an event loop of its own) are the programs; the facade's `examples/threads_window.rs` and `examples/net_window.rs` (a TCP round trip with `std::net` on a worker thread, shown in a window) too. Networking with std is `std::net` only (see Networking).

```toml
[dependencies]
mac-toolbox = { path = "...", features = ["std"] }          # add "panic_alert" for the alert, "gui" for mac-toolbox-gui
[profile.release]
panic = "abort"
```

On the individual crates instead: `mac-toolbox-app` (or `-core`, `-gui`) with `features = ["std"]`, and a feature `panic_alert = ["mac-toolbox-app/panic_alert"]` of the program's own.

```rust
#![forbid(unsafe_code)]                 // no #![no_std], no #![no_main]
use mac_toolbox::prelude::*;
fn main() {                             // a plain `fn main`: no #[mac_main] with std
    mac_toolbox::console::set_output(mac_toolbox::console::Output::Window);   // the default; or File, Discard
    AppBuilder::new().standard().run::<MyApp>();
}
```

Build with `RUSTC_BOOTSTRAP=1 cargo build --release --target <triple> -Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem` (`just build-std-example[-68k] PACKAGE NAME`); 68k with `CARGO_PROFILE_RELEASE_LTO=fat` as usual (`mac_link.py` finds std in the one LTO object by its start function). A new compiler, std or C library needs a fresh target folder: cargo does not notice either under `-Zbuild-std`.

What changes with `std`:

- **Start-up and exit: a plain `fn main`.** The C library's start-up (`__crt_main`) runs the static constructors and then std's `main`, which calls the program's ordinary `fn main` (std has the panic handler and the allocator). No `#[mac_main]`: what it does without std, the framework does by itself:
  - **The panic alert** (feature `panic_alert`): `mac-toolbox-base/src/panic_alert.rs` sets std's panic hook in a static constructor, before `main` (68k: a `.init_array` entry; PowerPC: a function named `__sinit80000000_...`, which `peflink` puts in the constructor table), in every std program. The hook shows the alert when the program's resource file has `ALRT` 32100 (`GetResource` with `SetResLoad(false)`, `HomeResFile` = `CurApRefNum`), and otherwise calls the hook it replaced (std's message, then `abort`). mac-toolbox-core's `panic` module defines the `ALRT`/`DITL` 32100 with `std` (the bytes `#[mac_main]` writes without std), so the feature `panic_alert` is what puts them there. Not a feature of mac-toolbox-base: a feature there changes base's crate hash, and so its symbol names, in programs without std as well, and the PowerPC traceback tables hold those names (tried: the no_std `panic_alert` example then differed in 232 bytes of its data fork). `__mac_console_close`, which every std program links, refers to the constructor so that it is linked without LTO too. The first `init::init_graf` sets the hook as well if it is not set (A/UX, where there is no constructor), but not while a panic is being handled (`set_hook` would panic again; seen before the constructor worked: the program ended with neither message nor alert). The `.init_array` static is a `static mut`: `codelink` takes only a writable `.init_array` into the table, and an immutable static's section is read-only (tried: the constructor did not run). A program that names nothing from `mac_toolbox` does not link it at all (Rust links only the crates a program uses); it then has the SDK's console and std's panic message.
  - **A/UX's environment:** the first `init::init_graf` calls `processes::enter()`.
  - **The `at_exit` hooks** run at the C library's `exit` (a return from `main`, `std::process::exit`), as a static destructor: a `.fini_array` entry on 68k (`static mut`, as above), `__sterm80000000_...` on PowerPC; `at_exit` refers to it so that it is linked. Not through `atexit`: the SDK's C library never calls what `atexit` registered (picolibc puts its caller, `__call_exitprocs`, in a section `.fini_array_onexit`, which neither SDK linker puts in the destructor table; tried on 68k: a hook registered with `atexit` did not run). On A/UX each new hook registers the runner with A/UX's `atexit` (not built: the 68k glue defines an `atexit` of its own, `glue68k_support.c`, which may be the one linked, and whose list only `exit_to_shell` runs). Each hook runs once however the program ends.
  - `processes::exit_to_shell` (also `Command::Quit`, `ui.quit()` and the panic alert) runs the hooks and then `std::process::exit(0)`: std's and the C library's buffers are flushed, the destructors run (the hooks' runner finds none left), the console is closed without waiting, and `ExitToShell` comes last. A panic without the panic alert ends through `abort`, which runs no hook; in a program built with `panic=unwind` the main thread's panic unwinds out of `main` and ends through `exit`, so the hooks run (tried, both CPUs), and another thread's panic ends only that thread.
  - `#[mac_main(std)]` is still accepted and gives the function back unchanged (`with_alloc` with `std` is still a compile error); `run_app!`/`run_dialog!` write a plain `fn main`.
- **Toolbox start-up.** `init::init_graf` and the other `init_*` calls (and `init::init_all`, `windows::init_windows`) start each manager the first time only, and the app framework's managers and `mac-toolbox-gui` go through them. `quickdraw::init_graf(ptr)` is the raw `InitGraf` and is not to be called in a std program. (`mac-toolbox-core/src/app.rs`, the typestate `MacApp`, is not compiled: `lib.rs` has no `mod app`.) The console window may start QuickDraw, the Font and the Window Manager before the program does (a `println!` before `AppBuilder`); either way there is one set of QuickDraw globals, the framework's, and the order stays InitGraf, InitFonts, InitWindows, InitMenus, TEInit, InitDialogs, InitCursor. Memory start-up is the C library's and comes before all of this: `__crt_main` sizes the main stack (`SetApplLimit`), grows the heap to its limit (`MaxApplZone`) and calls `MoreMasters` four times, before std's and the program's `main`; the framework calls none of them.
- **`println!`** (`mac_toolbox_core::console`, the C library's `__mac_console_write/read/close`, defined in `mac-toolbox-base/src/console.rs`; the program's objects come before the C library on the link line, so the SDK's console window is not linked). The SDK's window started the Toolbox with globals of its own, drew into whatever port was current and was redrawn by nobody: tried with a first version of `std_demo`, the text landed on the Plus's menu bar and the Quadra 800 stopped with a bus error. `set_output` before the first output chooses: `Output::Window` (the default: a window at the bottom of the screen, a third of its height at most; the port is saved and restored around each write; the framework's event loops redraw it), `Output::File` ("NAME Output" in the program's folder, CR line ends, as the SDK's console file) or `Output::Discard`. Standard input is always at its end. The window waits for a key at the end ("[Finished: press a key or click]") when it shows text written after the program last asked for an event (the user may not have seen it) and the program did not end through `exit_to_shell`. "Asked for an event" is any of the framework's event calls: `events::wait_next_event`, `get_next_event`, `yield_to_threads`, the app framework's and mac-toolbox-gui's loops, the modal dialog calls; each calls `console::mark_seen()`, which a program whose own loop calls the Toolbox directly calls too. So a "hello", std's panic message before `abort` and the stack overflow report wait; a program that returns from `main` (or calls `std::process::exit`) after its event loop does not, unless it printed after its last event (or in an exit hook). It is an ordinary window to the program's event loop: a click in it reaches the program's mouse-down code (`std_demo` would drag it like its own; not tried).
- **Threads** (`mac-toolbox-base/src/main_thread.rs`, re-exported as `mac_toolbox::main_thread`). On Mac OS 8.6 and 9 a PowerPC program's `std::thread` threads are Multiprocessing Services tasks (preemptive, on any processor); elsewhere they are the Thread Manager's cooperative threads (none on a Plus: `thread::Builder::spawn` gives `WouldBlock`, `thread::spawn` panics). A task must not call the Toolbox, so **only the main thread calls the Toolbox, on every system** (one rule, so a program tested on a Quadra behaves on Mac OS 9):
  - **Compile time.** Every type through which the Toolbox is reached is neither `Send` nor `Sync`: `RawHandle`, `Handle`, `HVec`, `Hrc`, `MacString` and `StringHandle` have `impl !Send` (where their old `unsafe impl Send` was; a raw pointer inside makes them `!Sync`), windows, dialogs, controls and TextEdit hold raw pointers, and the zero-sized marker `main_thread::MainThreadOnly` (`impl !Send`/`!Sync`, `feature(negative_impls)` in base) is a field of `QuickDraw`, `OpenTransport` and `MacTcp` (without std), `Types`/`Resources`, `MenuBar` (a tuple struct now, so `MenuBar` can no longer be written as a value), the app's `AppContext` and `AppBuilder`, the pens; mac-toolbox-gui's `Cx`/`Ui` and `Port` hold a `PhantomData<*const ()>`. The compiler then says "`MainThreadOnly` cannot be sent between threads safely" (or names the pointer, or "`Handle<u32>` cannot be sent ..."). What stays `Send`: plain data, `MacAllocator`, the app managers' zero-sized handles, `Command`, the gui's `Str`, `Words`, `Response`, `Rect`, `console::Output`.
  - **Run time (feature `std`).** `main_thread::assert_main(what)` at the start of each free function and constructor that takes no such value (grep `assert_main` for the list; it covers events, drawing, cursor, `init_*`, the handle constructors and temporary memory, `mem`, files, resources, `sys_beep`, alerts and modal dialogs, menus, windows, `processes::at_exit`, the console's public functions, the app framework's managers and `AppBuilder::new`, the gui's `run_app`/`run_dialog`/`Port::begin`). Off the main thread it panics: "sound::sys_beep called off the main thread: only the main thread may call the Toolbox (send it what to do through a std::sync::mpsc channel)" (`#[track_caller]`: the location is the program's call). The main thread is told by its stack: `ApplLimit..CurStackBase`, read by the static constructor that also installs the panic hook (`record_main_stack`); a task's or a cooperative thread's stack is elsewhere. Without std, `assert_main` is empty and `is_current()` is `true`. Exceptions: `processes::exit_to_shell` off the main thread is `std::process::exit(0)`; the panic hook shows std's message, not the alert, for a thread's panic; the console's own window code starts QuickDraw through unchecked `init_*_any_thread` (the C library has the main thread write a thread's output).
  - **Getting results back: plain std.** A worker sends through `std::sync::mpsc` (or `Arc<Mutex<..>>`, atomics); the program keeps the `Receiver` and empties it with `try_recv` in `Application::idle` (mac-toolbox-app), in the window's `ui` (mac-toolbox-gui: while threads run, each pass of the loop with no event runs `ui` with item 0 and not `ticked()`, `Event::Pass`; with none running, or a C library that does not count them, such a pass comes every 15 ticks, which is what reads a result sent just before its thread ended; a timer asked for before stays due when it was. A modal window's filter gives one pass more after the last thread ended), or before each `wait_next_event` of its own loop. No message type, no sender wrapper.
  - **The loops' sleep.** `main_thread::sleep_ticks(idle)`: 0 once after a `wake()` (the call uses the wake up; the framework's loops call the hidden `loop_sleep_ticks`, which leaves it for their `take_wake`), at most `THREAD_SLEEP_TICKS` (1) while `threads_running()` is above 0, `idle` otherwise. mac-toolbox-app's loop (which slept 1 tick already) and mac-toolbox-gui's (up to 15 ticks when nothing is due) use it; a loop of the program's own calls it. `threads_running()` is the C library's `__mac_threads_running()` (MP: the live task count; cooperative: threads not done); mac-toolbox-base has a weak definition returning -1 (`None`: the loops sleep as before), which the C library's replaces. The C library function is not in clang-retro-mac-sdk yet: the patch is `0001-threads-running.patch` in this work's scratch folder (`threadsafe/patches/`), adding it to `runtime/libc/thread.c`, `mp.c` and `macos.h`.
  - **`main_thread::wake()`** (optional, any thread): marks a wake and calls nothing (the loop's next sleep is 0, the gui runs `ui`). It does not call `WakeUpProcess`: that is not on Apple's list of calls a preemptive task may make (an earlier state of this work called it from tasks; several hundred calls on Mac OS 9.2.1 in QEMU showed no ill effect, but only that was tried). So on Mac OS 9 a result is seen at the end of the loop's sleep, one tick at most while a thread runs; with cooperative threads the mark is seen as soon as the worker waits.
  - **Modal dialogs.** With std and threads running, `Alert`/`StopAlert`/..., `ModalDialog` (core) and the gui's modal loop and stock alerts pass a filter proc (`main_thread::modal_filter`) that yields to threads and marks the console seen on null events, and on update events for the program's other windows (these come without end while a window behind the dialog wants drawing, and no null event comes meanwhile); the gui's also ends the call with item 0 so `ui` can read the channel: at once after a `wake`, once a tick while threads run, and once more after the last thread ended (what it sent just before is read then). Return and Enter press the default item, as the system's own filter does; Escape and Command-period are not handled by it while threads run. The gui's modal loop was run on Mac OS 9.2.1 and a Quadra 800 (a worker printing and sending into a modal window); the alerts' filter was not.
  - A cooperative thread that computes without ever waiting (`sleep`, a lock, a channel's `recv`, I/O) holds the whole program up (68k, and PowerPC without MP): `examples/threads_window.rs`'s spinner freezes the Quadra 800 for its 12 s; on Mac OS 9 it does not.
- **Quitting from an idle handler or a timer:** `events::post_app_event(1, message)` comes back as `Event::Unknown { what: 12, message }`, where the program can return `Command::Quit` as its menu does.
- **Memory.** `Vec`, `Box`, `String` use std's allocator, the C library's `malloc` (`NewPtr` in the application heap; blocks of 64 KB and more from temporary memory when the heap is full). Handles (`Handle`, `HVec`) and `MacAllocator` (`Vec::new_in(MacAllocator)`) work as before, in the same heap. The partition and the main stack are link options (see "Linking"); the C library checks the stack at each `malloc`, thread yield and thread exit and stops the program with "stack overflow" when less than 8 KiB is left (cooperative: a recursion that neither allocates nor yields is not caught). `std_demo` linked with `MAC_SIZE=1024 MAC_MIN_SIZE=768 MAC_STACK=128K` is a row of the std port's `run-all.py` (`tbx-sized-*`).
- **68k glue.** With `std`, `mac-toolbox-sys` builds only the generated wrappers: `aslm.c`, `otnative.c` and `atexit` come from the C library (`libmacos.a`, `libc.a`), so there is one Shared Library Manager client. (The C library's `exit` does not run what `atexit` registered, its Shared Library Manager clean-up included: see "Start-up and exit".) `abort` is the C library's too (without `std` it is `mac-toolbox-sys`'s, a bare `ExitToShell`), so that a panic or `abort` closes the console through `_exit`. On A/UX the feature changes nothing in `mac-toolbox-sys`.
- **No change without `std`:** `toolbox_demo` and `silly_balls`, both CPUs, built before and after these changes are identical apart from the MacBinary header's dates and CRC. After the thread-safety change (2026-12-16) every no_std example of the build set (`scripts/build-set.sh` of that work) has the same fork sizes; the fat-LTO 68k ones, `panic_alert` on 68k and all of mac-toolbox-gui's are identical, and the others (the core and app examples without LTO, both CPUs) differ only in panic locations' line numbers (4-byte words; the `assert_main` lines moved the code below them in base's source files).
- **Unwinding.** The targets' default is `panic=abort`, and the framework's programs are built so. A program may opt in to unwinding (`catch_unwind`, `Drop` during a panic, `JoinHandle::join` returning `Err` for a thread that panicked): `RUSTFLAGS="-C panic=unwind"` with `-Zbuild-std=std,panic_unwind -Zbuild-std-features=compiler-builtins-mem,panic-unwind` and the profile's `panic = "unwind"` (cargo never passes `-C panic=unwind` itself), or a toolchain whose std is built for unwinding. A panic that reaches an `extern "pascal"` callback aborts there ("panic in a function that cannot unwind"), so the unwinder never walks Toolbox frames. About 55 KB more per program. The std port's `toolchain-macos9/test-programs/rust-std/README.md` ("Unwinding") has the details and the tests.
- **A stack overflow before any other output** (`std_demo` built with `STD_DEMO_OVERFLOW=1`, the `tbx-overflow` rows): the C library's report is the console's first line, written with less than its 8 KiB reserve left; `console.rs` opens its window in that space on all four machines (os9 both CPUs, q800, the Plus), and the window then waits with "[Finished: press a key or click]".

Tested (`std_demo`, in the std port's runner `toolchain-macos9/test-programs/rust-std/run-std-test.py`, by its marker in RAM and by screenshots): Mac OS 9.2.1 in QEMU as PowerPC and as 68k (file on the runner's `std-test` volume, time, collections, a thread through a channel, a line from the runner's echo server over `std::net`), a Quadra 800 with 7.6.1 (the same without network: `NetworkDown`), a Macintosh Plus with System 3.0 (no threads, no network, both shown in the window); `File > Quit`'s code (from a timed quit) leaves to the Finder with no prompt on all three; `Output::File` read back from the Plus's floppy and the Quadra's disk; `Output::Discard`; the panic alert from std's hook; without `panic_alert`, std's panic message in the console window, which then waits with "[Finished: press a key or click]" (os9 both CPUs, q800, the Plus). `std_counter` (mac-toolbox-gui) and `std_core` (mac-toolbox-core alone, printing before `init_all`) on the same three machines.

Tested with a plain `fn main` (2026-12-16, programs outside the workspace whose only dependency is `mac-toolbox`, built in release for both targets, run in the same runner): an app with `std::fs`, a thread and `std::net` on Mac OS 9.2.1 as PowerPC and as 68k (the line from the echo server came back) and on the Plus; a panic before any Toolbox call with `panic_alert` shows the stop alert with the message and `src/main.rs:line:col` (os9 PowerPC, the Plus, the Quadra 800), and without `panic_alert` std's message in the console window, which waits (os9 PowerPC, the Plus); a program that opens a window, registers an `at_exit` hook that writes a file and returns from `main`, or calls `std::process::exit(0)`: the hook ran once (the file read back from the volume) and the Finder came back with no key wait (os9 PowerPC, the Plus, the Quadra 800), while the same program printing after its last event waits; a mac-toolbox-gui program through `run_app!` (its window and text on os9 as 68k, the Quadra 800 and the Plus; as PowerPC on os9 it shows its window and then stops with "error type 7", as the same program built from the commit before this change does, so not caused by it; `std_counter` runs there); a "hello" that writes only `println!` waits with "[Finished: press a key or click]" (os9 PowerPC, the Plus), whether it names `mac_toolbox` or not (one that names nothing of it gets the SDK's console, which waits the same way). A/UX was not built (no `core` for `m68k-unknown-aux` in this toolchain).

Threads tested (2026-12-16; toolchain `classic-mac-proto`, std from the MP worktree, the C library with the patch above; the std port's runner): `mac-toolbox/examples/threads_window.rs` (facade only, plain `fn main`, `#![forbid(unsafe_code)]`) on Mac OS 9.2.1 PowerPC: `threads_running()` = 2, the window live beside the spinner (38 000 to 47 000 x 65 536 turns in 12 s, idle called about 440 times in 9 s, the longest pause between two `idle` calls 0.35 s, at the start), 40 results drawn, send to drawn 20 to 39 ms on average (120 to 370 ms at most) without wake, 14 to 19 ms (25 to 50 ms at most) with (four runs; QEMU's timing varies); with the C library without the patch (`None`) the same. On a Quadra 800 (7.6.1, 68k, cooperative): the window stays still for the spinner's 12 s (the longest pause 12.0 s), then all 40 results, 17 to 20 ms on average without wake and 3 to 6 ms with. On a Macintosh Plus (System 3.0): "no threads on this Mac: WouldBlock" in the window, the program goes on. A probe of the sleep (a counting worker, a worker sending every 137 ms, 4 s per setting, two runs, os9): mean send to read 0.2 ms at 0 ticks, 6 ms at 1, 13 at 2, 28 at 4, 60 at 8, 200 at 30 (3.6 to 4 ms at 30 with `wake`), and the counter's speed equal within 1 % in all of them and with the main thread blocked. The run-time check (`sys_beep`, `Handle::new`, `paint_rect` from a spawned thread, `panic=unwind`, `join` gives the message) on os9 PowerPC and the Quadra 800; with `panic=abort`, std's message in the console, which waits. Compile-fail programs (a window, a dialog, a handle, an `HVec`, a menu, `QuickDraw`, `OpenTransport` (before it went from std programs, see Networking), `AppBuilder` into `thread::spawn`; the app's context and the gui's `ui` in `thread::scope`; `MenuBar` as a value) fail on both targets; the control (a channel, and `spawn(|| sys_beep(1))`, which compiles and panics at run time) builds.

A/UX with `std` (where std is over A/UX's own C library and `println!` goes to the terminal; `console` is not there): all five crates check with `--features std`, and `std_counter` links. Run on A/UX 3.1.1 in Snow by the work that added the feature (2026-12-16, its screenshots in that work's scratch folder; not re-run after the merge): `std_counter` opens its window, prints "no thread (Unsupported)" to the CommandShell and quits with Command-Q (status 0). It makes neither a thread nor a channel there: a `std::sync::mpsc` channel made and dropped in a Toolbox program on A/UX takes a bus error (two probes: with a channel, crash; with the same `println!` and `io::Error` but no channel, no crash; not investigated further, a matter for A/UX's std).

The framework's networking (`net`, Open Transport and MacTCP) and `std::net` never meet in one program: with `std` the first is not there (see Networking).

Not done yet: `std::sync::mpsc` on A/UX in a Toolbox program (a bus error, see above); modal dialog loops (`DialogManager::modal`, `run_dialog!`) do not redraw the console (they yield to threads only through the filter above, while threads run; not tried in an emulator); the panic alert's `ALRT` is at 0,0 before System 7 (as without std); a menu chosen with the mouse in the emulators (the runner cannot click; the timed quit runs the menu's code); clicks in the console window, which reach the program's own mouse-down code.

## Old 68k systems

`mac_toolbox_core::compat` says whether the Mac has Color QuickDraw and `WaitNextEvent`. Window creation and the event loop fall back to `NewWindow` and `GetNextEvent` when it does not. Other calls are not checked: `Gestalt`, color drawing and anything newer than the machine will crash on a Macintosh Plus.

## mac-toolbox-gui

A window is an `impl` block with a `ui` function that reads like egui; the program is what is left of it after `#[window]` has taken the fixed parts out. `mac-toolbox-gui/src/lib.rs` has the introduction and `examples/` three programs: `dialog_sample` (one modal dialog, the program the crate is measured with), `counter` (the smallest application) and `salt_road` (a whole game: seven screens, menus, alerts, a timer, drawing, saved files).

```rust
#[window(id = 128, title = "Counter")]          // also: at = (left, top), modal
impl Counter {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        ui.horizontal(|ui| { ui.label("Clicks so far:"); ui.label(self.clicks); });
        if ui.button("Click Me").clicked() { self.clicks += 1; }
        ui.checkbox(&mut self.sound.loud, "Loud");
    }
}
impl App for Counter {
    fn new() -> Self { .. }
    #[menu_bar]
    fn menus(&mut self, ui: &mut Menus<Self>) { ui.apple_menu(|ui| {}); ui.menu_button("File", |ui| { .. }); }
}
run_app!(Counter);                               // or run_dialog!(Sample { .. }) for one modal dialog
```

- **What the macro does** (`mac-toolbox-gui-macros/src/window.rs`): it lays the widgets out, with the real widths of the system font (`chicago.rs`: Chicago 12, read from the Macintosh Plus ROM), and writes a `DLOG`, a `DITL` and a `CNTL` for each slider through the resource encoder. In the program each widget call is replaced by its item number. A click is acted on where the widget is written (`if ui.hit == N`), and at the end of `ui` each value is compared with what its item last showed (the `Shown` tuple); the Toolbox is called only for a difference. Item handles are looked up once and kept (`Handles`).
- **Widgets cannot come and go.** A widget inside an `if`, a loop or a closure of the program's own is a compile error. A `match` whose arms hold widgets is a set of screens: the other arms' items start off-screen and are swapped with `ShowDialogItem`/`HideDialogItem`. Helper functions of the same `impl` block that take `ui` (`self.stock(ui, ..)`) are written into `ui` by the macro. `ui.buttons(max, list)` is up to `max` buttons titled from a list.
- **The widgets:** `label` (fixed text, a number, or `Words`), `button`, `add(Button::new(..).default())`, `add_sized([w, h], ..)`, `add_enabled(bool, ..)`, `checkbox`, `radio_value`, `text_edit_singleline` (a `Str<N>`), `Slider::new(&mut value, min..=max)`, `Image::new(Picture)`, `paint([w, h], key, |area, port| ..)`, `horizontal`/`vertical`, `every(ticks)`, `key_pressed()`. In `menus`: `apple_menu`, `menu_button`, `edit_menu`, `button`, `add(Button::new(..).shortcut('Q'))`, `add_enabled`, `checkbox`, `separator`.
- **What a `ui` or `menus` function may do** (`Shell`; `ui.close()` ends a modal dialog): `quit`, `beep`, `random`, `alert(words)`, `confirm(words)`, `run_dialog(&mut dialog)`, `save_record(prompt, &record)`, `open_record()`. The alerts are `ALRT`/`DITL` 20000 and 20001, which the crate defines, so every program that links it has them. A saved file is a `Record<N>`: the program writes `to_bytes` and `from_bytes`, which returns `None` for a file it does not accept (no `unsafe`, and no trusting a file).
- **Text:** `p_rsrc!("text")` is a `Words`, the ID of a purgeable `STR ` resource (20000 up, one per distinct text). The IDs are counted for each crate on its own, so use it in the application's crate only. Text the program changes is a `Str<N>`: a Toolbox string with a change stamp, so showing it copies nothing and an unchanged one costs one comparison.
- **Running:** a modal dialog is `ModalDialog` in a loop with the one call of `ui`. An application has its own loop (`toolbox/mac.rs`, `next_event`): `WaitNextEvent` where the system has it and `GetNextEvent` with `SystemTask` where not, `DialogSelect` for the window, `MenuSelect`/`MenuKey`, desk accessories from the Apple menu, and the standard Edit menu for desk accessories and the window's text field.
- **Painting** (`ui.paint`): the area is wiped and drawn when the window is redrawn, when it appears and when `key` changes. There is no off-screen buffer, so an area that is animated flickers.
- **An application's crate** depends on `mac-toolbox` with the feature `gui` alone and imports `use mac_toolbox::gui::*;` (`mac-toolbox/examples/facade_counter.rs`). Written on the crate itself instead, it depends on `mac-toolbox-gui` and on `mac-toolbox-core` (what `#[mac_main]` writes names it) and declares the feature `panic_alert`. Either way it forbids `unsafe` like any other.
- **Testing on this computer:** built for anything but a Mac, the crate calls a pretend Toolbox (`toolbox/host.rs`) that keeps what a Mac would show, logs each Toolbox call and takes the user's actions from a script (`click Loud`, `type Hello`, `menu File/Quit`, `on Loud`, `calls 1`, ...; `script_event` has the list). `tests/scripts.rs` runs the three examples and `tests/programs/narrow.rs` that way: `just test-gui`. A check such as `calls 1` pins how many Toolbox calls an action takes.
- **What it costs.** `dialog_sample` against Retro68's `Samples/Dialog/dialog.c` (clang `-Oz`) and the same program written on the raw bindings, on a Macintosh Plus in Snow, counted with breakpoints after each `ModalDialog` (the program's own instructions · Toolbox calls):

  | Event | C | Rust on the bindings | mac-toolbox-gui |
  |---|---|---|---|
  | Check box click | 29 · 2 | 23 · 2 | 34 · 1 (55 · 2 the first time) |
  | Radio button change | 32 · 2 | 25 · 2 | 50 · 2 (73 · 3 the first time) |
  | Click on the selected radio button | 32 · 2 | 25 · 2 | 27 · 0 |
  | Key in the text field | 11 · 0 | 12 · 0 | 18 · 0 |
  | Open | 72 · 15 | 83 · 15 | 208 · 15 |
  | Quit | 16 · 1 | 61 · 1 | 182 · 2 |

  `CODE 1` is 912, 968 and 3,348 bytes. The m68k back end's output changes a good deal with small changes to the source, so measure again after touching `runtime.rs` or what the macro writes.
- **What has been run:** all three examples on the Plus (System 3.0), with every part of `salt_road`: screens, menus by mouse and by Command key, a desk accessory, Cut and Paste in a field, both alerts, the timer, painting, Save As and Open. PowerPC and A/UX builds link and their resources pass `check-resources`, but have not been run.
- **Not done yet:** `Image`/`Picture` items have not been run on a Mac (nothing in the repo makes a `PICT`); a slider's arrows and page areas do nothing, since the Dialog Manager only tracks the thumb; an application has one window (itself) and its modal dialogs; a window larger than the screen is not reported (the Plus has 512 by 342); there are no Apple events, so the Finder of System 7 cannot ask the program to quit.

## No `unsafe` in application code

An application written on `mac-toolbox-core` and `mac-toolbox-app` should not need `unsafe`, `sys::` calls or a `static mut`. Every example starts with `#![forbid(unsafe_code)]`, which the compiler enforces (the framework's macros pass it), so an example that needs `unsafe` is a sign that the framework lacks an API: add it to the framework, not to the example. What covers the things examples used to do by hand:

- **Callbacks from the Toolbox:** `ControlId::track_with(point, |control, part| ...)` (also on `ControlHandle` and `ControlHit`) takes an ordinary closure, which may borrow and change the caller's state. `ControlHit::track_scroll(point, line, page, |value| ...)` does a whole scroll bar: arrows, page areas and thumb. Behind both is one `extern "pascal"` function in `controls.rs` that calls the closure of the `track_with` in progress; its UPP is made once.
- **Controls:** `WindowManager::create_scroll_bar`/`create_button`/..., `find_control`, `draw_controls`; `ControlHandle::value`/`set_value`.
- **Strings made while the program runs:** `Pstr255::from_content(bytes)`, `push`, `push_bytes`, `Pstr255::from(p!("..."))`, and `write!(buffer, ...)`. Text written with `write!` is stored as MacRoman (`?` for a character MacRoman lacks; without the `utf8` feature, for any non-ASCII character). `pstr` and the buffers implement `Display`. Keep a string in the struct that shows it (`Option<Pstr255>`), not in a `static mut` buffer.
- **Buffer contents:** `buffer.as_bytes()` is the characters, as for any `pstr`; `as_raw_buffer()` is the whole array with the length byte.
- **Resources:** `mac_toolbox_core::resources`: `types()`, `of_type(ResType::new(b"WIND"))`, `Resource::get`/`get_named`, `.info()`, `.size()`, `.attrs()`, `.with_data(|bytes| ...)`, `string_from_list(id, index)`.
- **Volumes:** `mac_toolbox_core::files::default_volume()` (`GetVInfo`), with `error::OsError` for calls that return an `OSErr`.
- **Menus, dialogs, windows, icons:** `Menu::insert_as_popup()` and `item_count()`; `dialogs::DialogBox::from_resource(id)` for a dialog that stays until dropped; `windows.create_from_template(WINDOW_ID)` with a `WIND` resource's ID; `port.plot_icon(&rect, id)`.
- **Allocators:** `mac_toolbox_core::alloc::MacAllocator` is always there and is an `Allocator` too: `Vec::new_in(MacAllocator)`.
- **With std** (see "Rust's standard library"): `console::set_output` for where `println!` goes, `events::post_app_event` to reach `update` from `idle`, `events::yield_to_threads` for an event loop of the program's own.

`mac-toolbox-app/examples/common/network_helpers.rs` is a module of helpers that no example includes yet (`#[path = "common/network_helpers.rs"] mod network_helpers;` would). It is in a subfolder because cargo takes every file directly in `examples/` for a program, and this one has no `main`.

## Key Patterns

**Dependency:** a program depends on `mac-toolbox` alone (see "The mac-toolbox facade"); the examples of the other crates use those crates directly.

**Entry point:** without std, use the `#[mac_main]` macro instead of a standard `fn main()` (it exports `main`, which the Code Fragment Manager or the 68k start code calls). With the feature `std` the entry point is a plain `fn main()` with no attribute (see "Rust's standard library"):

```rust
#![no_std]
#![no_main]

#[mac_main]
fn main() { ... }
```

**Memory:** Prefer handle-based types over global allocator:

- `Handle<T>`, `HVec<T>`, `HHashMap<K,V>` - relocatable memory blocks
- Use `#[mac_main(with_alloc)]` only if you need Vec/Box/String

**Strings:**

- `p!("text")` - compile-time Pascal string (length-prefixed, max 255)
- `m!("text")` - compile-time MacRoman string

**Resource fork:** the build puts it on the application (see Linking). `just deploy <name>` copies the file to the shared folder with `ditto`, which keeps the fork.

## Testing

```bash
# The SDK's simulators: quick, but they fake only some Toolbox calls
python3 ../clang-retro-mac-sdk/tools/simppc.py target/powerpc-unknown-macos9/release/examples/<name>.bin
python3 ../clang-retro-mac-sdk/tools/sim68k.py target/m68k-unknown-macosclassic/release/examples/<name>.bin

# A Macintosh Plus with System 3.0 in Snow (needs the snow_harness Python module)
python3 tools/run-on-plus.py ../snow-harness/fixtures/private/mac-plus-system3.json \
    /Users/kirk/repos/classic-mac target/m68k-unknown-macosclassic/release/examples/toolbox_demo.bin out/
```

For Mac OS 9 in QEMU, copy the `.bin` files to an HFS image with `hcopy -m` and attach it as a CD. The `mac-toolbox-gui` examples were run on the Plus with scripts of clicks and keys through `snow_harness` directly (see that section). What has been run this way: `toolbox_demo` and `resource_check` on Mac OS 9.2 (both CPUs), on the Plus and on A/UX, and `net_check` on Mac OS 9.2 (both CPUs; 68k code runs there in the system's 68k emulator). Screenshots are not kept in the repository. QEMU's `system_reset` does not revive a guest that has stopped: quit QEMU and start it again.

## Binary Output Location

Built applications: `target/<target>/release/examples/<name>` and `<name>.bin`
