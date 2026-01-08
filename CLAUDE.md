# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

mac-toolbox-rs provides safe Rust bindings for Classic Mac OS (System 7-9) development targeting PowerPC. It produces PEF (Portable Executable Format) binaries that run in emulators like SheepShaver.

## Build Commands

```bash
# List all available commands
just --list

# List available examples
just examples

# Build a core example
just build-example <name>              # e.g., just build-example handles

# Build an app framework example
just build-app-example <name>          # e.g., just build-app-example menu_bar

# Build with feature flags
just build-example panic_alert panic_alert

# Complete workflow: build + add resource fork + deploy to emulator
just release <name>

# Type check all crates
just check

# Regenerate FFI bindings (after modifying mac-toolbox-sys/build.rs allowlist)
just regenerate-bindings
```

## Debugging Linker Issues

The custom LLD linker (ld.lld -flavor pef) links PEF binaries. To debug linking:

```bash
# Build with full linker verbosity (command line + internal output)
just build-example-verbose <name>

# Force re-link by cleaning (Cargo won't re-link unchanged binaries)
cargo clean && just build-example-verbose <name>

# Or clean just the example
rm target/powerpc-unknown-macos9/release/examples/<name>*
```

The verbose output shows:

- Input files being linked (ELF objects, XCOFF glue libraries, archives)
- Symbol resolution (undefined symbols, defined symbols, relocations)
- Section processing and garbage collection

Key linker flags configured in `.cargo/config.toml`:

- `-C link-arg=-v` - LLD verbose output
- `-W linker-messages` - rustc surfaces linker stdout/stderr
- `-C save-temps` - preserves intermediate .bc and .o files in target/

## Crate Architecture

```text
mac-toolbox-rs/
├── mac-toolbox-sys      # Raw FFI bindings (bindgen-generated)
├── mac-toolbox-core     # Safe abstractions: handles, strings, windows, events, networking
├── mac-toolbox-app      # High-level app framework with typestate initialization
├── mac-toolbox-macros   # #[mac_main], p!(), m!() proc macros
├── mac-toolbox-rsrc     # Resource fork generation
├── mac-toolbox-rsrc-macros  # Resource definition macros
└── macpak               # CLI tool to apply resource forks to PEF binaries
```

**Dependency flow:** sys → core → app (macros and rsrc are compile-time support)

## Custom Toolchain

This project requires a custom Rust/LLVM toolchain with PowerPC Mac OS 9 support:

- **Custom rustc:** Stage 1 compiler at `/Users/kirk/repos/toolchain-macos9/rust/build/aarch64-apple-darwin/stage1/bin/rustc`
- **Custom linker:** LLD with PEF support at `/Users/kirk/repos/toolchain-macos9/llvm-project/build/bin/ld.lld`
- **Target:** `powerpc-unknown-macos9` (defined in rustc_target)
- **SDK:** Mac Classic headers at `/Users/kirk/repos/toolchain-macos9/mac-classic-sdk/`

## Key Patterns

**Entry point:** Use `#[mac_main]` macro instead of standard `fn main()`:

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

**Resource fork:** Mac OS 9 requires a `cfrg` resource to recognize applications:

```bash
just prepare <name>   # Applies resource fork via macpak
just deploy <name>    # Copies to shared/ with ditto (preserves fork)
```

## Binary Output Location

Built binaries: `target/powerpc-unknown-macos9/release/examples/<name>`

Intermediate files (with `-C save-temps`):

- `.bc` - LLVM bitcode
- `.o` - Object files
- `.thin-lto-*.bc` - LTO intermediate stages
