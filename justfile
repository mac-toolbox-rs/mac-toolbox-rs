# mac-toolbox-rs justfile
# Build tools for Classic Mac OS Rust development
#
# Quick Start:
#   just build-all              # Build everything from scratch
#   just build-example NAME     # Build an example (e.g., beep_test)
#   just release NAME           # Build, prepare, and deploy
#
# Examples:
#   just build-example beep_test        # Build beep_test example
#   just release handle_test            # Build + resource fork + deploy
#
# Step-by-Step Workflow:
#   cargo build -p mac-toolbox --example NAME --release  # Compile
#   just prepare NAME                                    # Add cfrg resource fork
#   just deploy NAME                                     # Copy to shared directory

# Default recipe
default:
    @just --list

# Paths (can be overridden with environment variables)
llvm_root := env_var_or_default("LLVM_ROOT", "/Users/kirk/repos/toolchain-macos9/llvm-project")
shared_dir := env_var_or_default("SHARED_DIR", "/Users/kirk/repos/toolchain-macos9/llvm-project/shared")

# Build everything from scratch
build-all:
    cargo build --release -p mac-toolbox-macros
    cargo build --release -p mac-toolbox-rsrc-macros
    cargo build --release -p mac-toolbox-core --target powerpc-unknown-macos9
    cargo build --release -p mac-toolbox-app --target powerpc-unknown-macos9
    @echo "✓ All crates built successfully"

# Regenerate FFI bindings (run after modifying build.rs allowlist)
regenerate-bindings:
    #!/usr/bin/env bash
    set -euo pipefail
    LLVM_ABS=$(cd "{{llvm_root}}" && pwd)
    echo "Generating bindings with custom clang..."
    LIBCLANG_PATH="$LLVM_ABS/build/lib" LLVM_ROOT="$LLVM_ABS" cargo build --release -p mac-toolbox-sys --features bindgen
    # Find the most recently modified bindings.rs (glob may match multiple build dirs)
    BINDINGS=$(ls -t target/release/build/mac-toolbox-sys-*/out/bindings.rs 2>/dev/null | head -1)
    if [ -z "$BINDINGS" ]; then
        BINDINGS=$(ls -t target/debug/build/mac-toolbox-sys-*/out/bindings.rs 2>/dev/null | head -1)
    fi
    if [ -z "$BINDINGS" ]; then
        echo "Error: bindings.rs not found in build output"
        exit 1
    fi
    cp "$BINDINGS" mac-toolbox-sys/src/bindings.rs
    echo "✓ Bindings regenerated at mac-toolbox-sys/src/bindings.rs"

# Build a core example (beep_test, handle_test, pstr_test, panic_test, etc.)
# Usage: just build-example beep_test
# Usage: just build-example panic_test panic_alert
build-example name features="":
    cargo build --package mac-toolbox-core --example {{name}} --release --target powerpc-unknown-macos9 {{ if features != "" { "--features=" + features } else { "" } }}
    @echo "✓ Built target/powerpc-unknown-macos9/release/examples/{{name}}"

# Build a core example with full linker verbosity (shows command line and linker output)
# Usage: just build-example-verbose beep_test
build-example-verbose name features="":
    cargo build --package mac-toolbox-core --example {{name}} --release --target powerpc-unknown-macos9 -vv {{ if features != "" { "--features=" + features } else { "" } }}

# Build an app framework example (menu_bar, trait_app, silly_balls, etc.)
# Usage: just build-app-example menu_bar
build-app-example name features="":
    cargo build --package mac-toolbox-app --example {{name}} --release --target powerpc-unknown-macos9 {{ if features != "" { "--features=" + features } else { "" } }}
    @echo "✓ Built target/powerpc-unknown-macos9/release/examples/{{name}}"

# Build all examples from both crates
build-examples:
    cargo build --package mac-toolbox-core --examples --release --target powerpc-unknown-macos9
    cargo build --package mac-toolbox-app --examples --release --target powerpc-unknown-macos9
    @echo "✓ Built all examples"

# Add Mac OS 9 resource fork to a PEF binary using macpak
# Required for Mac OS 9 to recognize and run the application
# Usage: just prepare myapp           # For target/.../myapp
# Usage: just prepare myapp "My App"  # With custom fragment name
prepare name fragment_name="":
    #!/usr/bin/env bash
    set -euo pipefail

    NAME="{{name}}"
    FRAG_NAME="{{fragment_name}}"
    if [ -z "$FRAG_NAME" ]; then
        FRAG_NAME="$NAME"
    fi
    PEF="target/powerpc-unknown-macos9/release/examples/$NAME"

    if [ ! -f "$PEF" ]; then
        echo "Error: $PEF not found. Build first with 'just build-example $NAME'"
        exit 1
    fi

    # Use macpak to apply resource fork
    # macpak automatically finds target/resources/mac-toolbox.registry
    cargo run -p macpak --bin macpak -- "$PEF" --name "$FRAG_NAME"

    echo "✓ Ready for Mac OS 9: $PEF"

# Copy a prepared binary to the shared directory (for SheepShaver/emulator access)
# Preserves resource fork using ditto
# Usage: just deploy myapp
deploy name:
    #!/usr/bin/env bash
    set -euo pipefail

    NAME="{{name}}"
    PEF="target/powerpc-unknown-macos9/release/examples/$NAME"
    DEST="{{shared_dir}}/$NAME"

    if [ ! -f "$PEF" ]; then
        echo "Error: $PEF not found. Build first with 'just build-example $NAME'"
        exit 1
    fi

    # Check if resource fork exists
    if [ ! -f "$PEF/..namedfork/rsrc" ] || [ ! -s "$PEF/..namedfork/rsrc" ]; then
        echo "Warning: No resource fork found. Run 'just prepare $NAME' first."
        echo "Continuing anyway..."
    fi

    # Create shared directory if it doesn't exist
    mkdir -p "{{shared_dir}}"

    # Use ditto to preserve resource fork and extended attributes
    ditto "$PEF" "$DEST"

    echo "✓ Deployed to: $DEST"

# Build, prepare, and deploy in one step (core examples)
# Usage: just release beep_test
release name:
    just build-example {{name}}
    just prepare {{name}}
    just deploy {{name}}

# Build, prepare, and deploy an app framework example
# Usage: just release-app tcp_client
release-app name:
    just build-app-example {{name}}
    just prepare {{name}}
    just deploy {{name}}

# Clean build artifacts
clean:
    cargo clean

# Clean and rebuild everything
rebuild: clean build-all

# Show toolchain info
info:
    @echo "=== Toolchain Paths ==="
    @echo "LLVM root:     {{llvm_root}}"
    @echo "Shared dir:    {{shared_dir}}"
    @echo ""
    @echo "=== Status ==="
    @test -d "{{llvm_root}}" && echo "  ✓ LLVM root exists" || echo "  ✗ LLVM root not found"
    @test -d "{{shared_dir}}" && echo "  ✓ shared dir exists" || echo "  ✗ shared dir not found (will be created on deploy)"

# Check that crates compile
check:
    cargo check -p mac-toolbox-macros
    cargo check -p mac-toolbox-rsrc-macros
    cargo check -p mac-toolbox-rsrc
    cargo check -p mac-toolbox-core --target powerpc-unknown-macos9
    cargo check -p mac-toolbox-app --target powerpc-unknown-macos9

# List available examples
examples:
    @echo "=== Core Examples (mac-toolbox-core) ==="
    @echo ""
    @ls -1 mac-toolbox-core/examples/*.rs | xargs -I {} basename {} .rs
    @echo ""
    @echo "=== App Framework Examples (mac-toolbox-app) ==="
    @echo ""
    @ls -1 mac-toolbox-app/examples/*.rs | xargs -I {} basename {} .rs
