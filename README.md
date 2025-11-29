# mac-toolbox-rs

Rust bindings and utilities for Classic Mac OS (System 7-9) development.

## Overview

This project provides safe Rust abstractions for Classic Mac OS APIs, including:

- **Handle-based memory management** - `Handle<T>`, `HVec<T>`, and `RawHandle` for working with Mac OS relocatable memory blocks
- **Memory allocator** - A `GlobalAlloc` implementation using Mac OS Memory Manager
- **FFI bindings** - Low-level bindings to Mac OS Toolbox APIs via `mac-toolbox-sys`
- **Proc macros** - The `#[cfm_main]` attribute for defining CFM application entry points

## Project Structure

```
mac-toolbox-rs/
├── mac-toolbox/          # Main library with safe Rust abstractions
│   ├── src/
│   │   ├── lib.rs
│   │   ├── alloc.rs      # GlobalAlloc implementation
│   │   ├── error.rs      # Error types
│   │   └── handle/       # Handle-based memory types
│   │       ├── mod.rs
│   │       ├── raw.rs    # RawHandle
│   │       ├── typed.rs  # Handle<T>
│   │       └── vec.rs    # HVec<T> and hvec! macro
│   └── examples/         # Example applications
├── mac-toolbox-macros/   # Proc macro crate (#[cfm_main])
├── mac-toolbox-sys/      # FFI bindings to Mac OS Toolbox
├── .cargo/config.toml    # Cargo configuration for custom toolchain
└── justfile              # Build recipes
```

## Prerequisites

This project requires a custom Rust toolchain with PowerPC Mac OS 9 support. You'll need:

1. **Custom LLVM** with PEF (Portable Executable Format) backend support
2. **Custom Rust** built with the `powerpc-unknown-macos9` target
3. **Mac OS SDK headers** for generating FFI bindings

### Toolchain Paths

The toolchain is expected at these locations (configurable in `.cargo/config.toml`):

- **Rust**: `/Users/<USER>/repos/toolchain-macos9/rust/build/aarch64-apple-darwin/`
- **LLVM**: `/Users/<USER>/repos/toolchain-macos9/llvm-project/build/`

## Building

### Quick Start

```bash
# Build all examples
just build-examples

# Build a specific example
just build-example beep_test

# Build, add resource fork, and deploy
just release beep_test
```

### Manual Build

```bash
# Build the proc-macro crate (for host)
cargo build --release -p mac-toolbox-macros

# Build the library and examples (for powerpc-unknown-macos9)
cargo build --release -p mac-toolbox --target powerpc-unknown-macos9 --examples
```

### Resource Fork

Mac OS 9 applications require a `cfrg` resource in the resource fork. After building:

```bash
just prepare <example-name>
```

### Deploy to Emulator

Copy the binary to a shared directory for SheepShaver or other emulators:

```bash
just deploy <example-name>
```

## IDE Setup (VSCode)

This project uses a custom Rust toolchain, which requires special configuration for rust-analyzer.

### 1. Install rust-analyzer-no-server Extension

The standard rust-analyzer extension bundles its own server binary. You need the `no-server` variant:

1. Uninstall the regular rust-analyzer extension
2. Download `rust-analyzer-no-server.vsix` from [rust-analyzer releases](https://github.com/rust-lang/rust-analyzer/releases)
3. In VSCode: `Cmd+Shift+P` → "Extensions: Install from VSIX..." → select the downloaded file

### 2. Build Stage 2 Tools

The rust-analyzer and its proc-macro server must be built with the stage 2 compiler to have matching ABI:

```bash
cd /Users/<USER>/repos/toolchain-macos9/rust

# Build stage 2 rust-analyzer (this takes a while)
./x.py build --stage 2 rust-analyzer
```

### 3. Create Library Symlink

The stage2 rust-analyzer needs the rustc_driver library:

```bash
ln -sf /Users/<USER>/repos/toolchain-macos9/rust/build/aarch64-apple-darwin/stage2/lib/librustc_driver-*.dylib \
       /Users/<USER>/repos/toolchain-macos9/rust/build/aarch64-apple-darwin/stage1/lib/
```

### 4. VSCode Settings

The `.vscode/settings.json` should contain:

```json
{
    "rust-analyzer.server.path": "/Users/<USER>/repos/toolchain-macos9/rust/build/aarch64-apple-darwin/stage2-tools-bin/rust-analyzer",
    "rust-analyzer.procMacro.server": "/Users/<USER>/repos/toolchain-macos9/rust/build/aarch64-apple-darwin/stage2-tools-bin/rust-analyzer-proc-macro-srv",
    "rust-analyzer.cargo.path": "/Users/<USER>/repos/toolchain-macos9/rust/build/aarch64-apple-darwin/stage2-tools-bin/cargo",
    "rust-analyzer.procMacro.enable": true,
    "rust-analyzer.cargo.sysroot": "/Users/<USER>/repos/toolchain-macos9/rust/build/aarch64-apple-darwin/stage2",
    "rust-analyzer.cargo.target": null,
    "rust-analyzer.check.allTargets": false,
    "rust-analyzer.check.targets": []
}
```

### Why Stage 2?

- **Stage 0**: The bootstrap compiler (downloaded, e.g., rustc 1.90.0)
- **Stage 1**: Compiler built by stage 0 (your custom rustc 1.91.1-dev)
- **Stage 2**: Compiler built by stage 1 (also 1.91.1-dev, but tools have matching ABI)

Proc-macro crates are compiled for the host system and loaded as dynamic libraries. The proc-macro server validates that dylibs were built with a compatible rustc version. Stage 1 tools are built *by* stage 0, so they expect stage 0's ABI. Stage 2 tools are built *by* stage 1, so they expect stage 1's ABI - which matches what cargo uses to build proc-macros.

## Usage Examples

### Basic Application

```rust
#![no_std]
#![no_main]

use mac_toolbox::beep;
use mac_toolbox_macros::cfm_main;

#[cfm_main]
fn main() {
    beep(5);  // System beep
}
```

### Handle-Based Memory

```rust
use mac_toolbox::handle::{Handle, HVec};
use mac_toolbox::hvec;

#[cfm_main]
fn main() {
    // Single value in a handle
    let h = Handle::new(42u32).unwrap();
    {
        let guard = h.lock();
        assert_eq!(*guard, 42);
    }

    // Vector using hvec! macro
    let v = hvec![1i32, 2, 3].unwrap();
    {
        let guard = v.lock();
        let sum: i32 = guard.iter().sum();
        assert_eq!(sum, 6);
    }

    // Repeated value
    let zeros = hvec![0u8; 100].unwrap();
}
```

## Regenerating FFI Bindings

If you modify the Mac OS API bindings:

```bash
just regenerate-bindings
```

This requires `libclang` from the custom LLVM build.

## Troubleshooting

### rust-analyzer: "proc macro server error: mismatched ABI"

This means the proc-macro server and the compiled proc-macro dylib were built with different rustc versions. Ensure:

1. You're using the `rust-analyzer-no-server` extension
2. All paths in `.vscode/settings.json` point to stage2 tools
3. Clean and rebuild: `rm -rf target/debug && cargo build -p mac-toolbox-macros`

### rust-analyzer: "can't find crate for core"

The stage 2 standard library wasn't built. Run:

```bash
cd /Users/<USER>/repos/toolchain-macos9/rust
./x.py build library --target aarch64-apple-darwin
```

### rust-analyzer: "Library not loaded: librustc_driver"

Create the symlink as described in the IDE setup section.

### Build error: "target specification not found"

Ensure `.cargo/config.toml` points to the custom rustc that has the `powerpc-unknown-macos9` target.

## License

[Add your license here]
