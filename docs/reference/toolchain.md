# Targets and toolchain

## Targets

| Target | `target_os` | What it builds | Systems |
|---|---|---|---|
| `powerpc-apple-macos9` | `macosclassic` | A PEF application; Toolbox calls are imports from InterfaceLib and the other shared libraries | System 7.1.2 to Mac OS 9 |
| `m68k-apple-macos` | `macosclassic` | An application with one `CODE` resource; Toolbox calls are A-line traps | System 1.1 (Macintosh 128K) to Mac OS 9 (in its 68k emulator) |

The 68k target's name is provisional. Older branches (`mac-toolbox-async` among them) still use the earlier names `powerpc-unknown-macos9` and `m68k-unknown-macosclassic`.

## The compiler

The compiler is upstream Rust with a small patch, built against clang-retro's LLVM fork. The patch adds:

- the targets;
- the `extern "pascal"` calling convention (`#![feature(abi_pascal)]`): Pascal's on 68k — arguments pushed left to right, the callee pops them, room for the result made by the caller — and C's on PowerPC;
- the standard library's port to classic Mac OS, over the clang-retro Mac SDK's C library.

`core` and `alloc` come built for both targets. `std` is built with the program (`-Zbuild-std`), or comes prebuilt in an installed toolchain.

## An installed toolchain

The downloadable toolchain (github.com/kirkbrauer/rust-classic-mac-toolchain) holds rustc, cargo, the standard library prebuilt for both CPUs, and the linkers: `pef-ld` and `code-ld`, LLVM's lld with PEF and `CODE` output, behind a driver that also writes the resource fork. With it a program needs no `.cargo/config.toml`, no SDK and no clang:

```bash
rustup toolchain link classic-mac /path/to/the/toolchain
cargo +classic-mac build --release --target m68k-apple-macos
```

When the linker does the link, it also writes `<name>.xcoff` (PowerPC) or `<name>.elf` (68k) beside the `.bin`: the program's sections, symbols and DWARF, for gdb on the host. The program on the Mac is the same with or without it; `MAC_DEBUG_FILE=0` leaves it out.

## Working on this repository

The repository builds with a compiler made from sibling folders:

| Folder | What it provides |
|---|---|
| `rust-lang-rust` | rustc with the patch (`build/host/stage1`) |
| `clang-retro-llvm` | LLVM, and clang for the 68k start code and the 68k glue |
| `clang-retro-mac-sdk` | The API definitions the bindings are generated from (`defs/*.yaml`), the linkers (`tools/link/`), the simulators |
| `toolchain-macos9/test-programs/rust-std/clib` | The SDK's C library, built, for std programs (`MAC_CLIB`) |
| `libc-classic-mac-aux` | The `libc` crate with the classic Mac OS module, for std |
| `Retro68` | Apple's Rez templates, for `just check-resources` |

`.cargo/config.toml` sets rustc and the linker wrappers (`tools/mac-link-ppc`, `mac-link-68k`). Build the compiler's pieces together — `x` rebuilds the sysroot for what it is asked, so building one alone removes the others:

```bash
LIBRARY_PATH=/opt/homebrew/lib ./x build --stage 1 library src/tools/rustdoc proc-macro-srv-cli
```

After rebuilding the compiler, run `cargo clean` here: cargo does not notice that a compiler with the same version has changed.

### `just` recipes

| Recipe | What it does |
|---|---|
| `just build-example NAME` / `-68k` | Build an example of `mac-toolbox-core` |
| `just build-app-example NAME` / `-68k` | Build an example of `mac-toolbox-app` |
| `just build-gui-example NAME` / `-68k` | Build an example of `mac-toolbox-gui` |
| `just build-std-example PACKAGE NAME` / `-68k` | Build an example with std (`-Zbuild-std`) |
| `just build-example-verbose NAME` | Show rustc's linker arguments and the SDK linker's command line |
| `just check` | Type-check every crate and example for every target, and the prebuilt glue |
| `just check-resources [NAME]` | Check a built application's resource fork with Apple's DeRez and Rez |
| `just test-gui` | Run the GUI examples against the pretend Toolbox on the host |
| `just regenerate-bindings` | Regenerate `mac-toolbox-sys` from the SDK's definitions |
| `just prebuild-glue` | Rebuild the prebuilt 68k glue for users without clang |
| `just release NAME`, `just deploy NAME [cpu]` | Build and copy to the emulator's shared folder with `ditto` |
| `just net-echo` | The TCP and UDP echo server `net_check` talks to |
| `just docs`, `just docs-serve` | Build this site, or serve it at http://127.0.0.1:8000 |

Plain cargo works too:

```bash
cargo build -p mac-toolbox-app --example toolbox_demo --release --target m68k-apple-macos
```

68k builds should use fat LTO (`CARGO_PROFILE_RELEASE_LTO=fat`, which the `-68k` recipes set): it makes an application about a third smaller. PowerPC builds cannot: rustc cannot read LLVM bitcode back out of XCOFF objects, so the workspace profile has `lto = false`.

## Link options

Options reach the linker through rustc, as `-C link-arg=…`:

| Option | Environment | Meaning |
|---|---|---|
| `--mac-name=NAME` | | The application's file name |
| `--mac-creator=CCCC` | | Creator code (default `????`) |
| `--mac-type=TTTT` | | File type (default `APPL`) |
| `--mac-size=KB` | `MAC_SIZE` | The `SIZE` resource's preferred partition |
| `--mac-min-size=KB` | `MAC_MIN_SIZE` | Its minimum (default: the preferred size) |
| `--mac-stack=BYTES` | `MAC_STACK` | The main thread's stack (`K` or `M` suffix; at least 16 KiB). Made by the C library's start-up: std programs on 68k, any program on PowerPC through the `cfrg` |
| `--mac-stack-paint` | `MAC_STACK_PAINT=1` | Paint the stacks so the program can read its peak use (`__mac_stack_peak`) |

The environment forms apply to every program of one build. The linker stops when the values cannot work: a minimum partition that cannot hold the program's data, the stack and 32 KiB of heap.

`#[mac_main(stack = BYTES)]` sets a 68k program's stack without std.

## Editor

`.vscode/settings.json` sets rust-analyzer up for this toolchain:

- **`cargo.sysroot`** is `rust-lang-rust/build/host/stage1`. rust-analyzer finds its proc-macro server there; it has to come from this compiler, because the server of a released toolchain cannot load macros that this compiler built, and every `p!`, `#[mac_main]` and resource macro would be an unresolved-macro error.
- **`cargo.extraEnv`** sets `RUSTUP_TOOLCHAIN` to the stage 0 toolchain (which has cargo) and `RUSTC` to the stage 1 compiler.
- **`cargo.target`** is `powerpc-apple-macos9`, so 68k-only code shows as inactive. Change it, and `check.overrideCommand`, for the 68k view.

## This site

The site is built with MkDocs and Material for MkDocs, as the clang-retro sites are:

```bash
python3 -m venv .venv && .venv/bin/pip install -r .docs/requirements.txt
.venv/bin/mkdocs serve          # http://127.0.0.1:8000
```

The pages are in `docs/`; `mkdocs.yml` has the navigation, `.docs/base.yml` the theme, and `docs/assets/snow-white.css` the colors.
