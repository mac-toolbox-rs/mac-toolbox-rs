# mac-toolbox-rs justfile
# Build tools for Classic Mac OS Rust development
#
# Quick Start:
#   just build-all              # Build everything from scratch
#   just release FILE           # Build, prepare, and deploy (no heap)
#   just release-alloc FILE     # Build, prepare, and deploy (with Vec/String/Box)
#
# Examples:
#   just release examples/beep_test.rs               # Simple beep → shared/beep_test
#   just release-alloc examples/vec_alloc_test.rs    # With allocator → shared/vec_alloc_test
#
# Step-by-Step Workflow:
#   just build-test FILE        # Compile only (no resource fork)
#   just prepare NAME           # Add cfrg resource fork to target/NAME.pef
#   just deploy NAME            # Copy to shared directory (preserves resource fork)
#   just build-app FILE         # Compile + prepare (all-in-one)
#   just build-alloc-app FILE   # Compile with alloc + prepare
#
# Environment Variables:
#   SHARED_DIR                  # Override shared directory (default: ../llvm-project/shared)
#   RUST_ROOT                   # Rust toolchain root (default: ../rust)
#   LLVM_ROOT                   # LLVM/LLD root (default: ../llvm-project)
#
# Macro Usage:
#   #[cfm_main]           - Includes global allocator (default)
#   #[cfm_main(no_alloc)] - No allocator, smaller binary

# Default recipe
default:
    @just --list

# Paths (can be overridden with environment variables)
rust_root := env_var_or_default("RUST_ROOT", "../rust")
llvm_root := env_var_or_default("LLVM_ROOT", "../llvm-project")
shared_dir := env_var_or_default("SHARED_DIR", "../llvm-project/shared")
rustc := rust_root / "build/aarch64-apple-darwin/stage1/bin/rustc"
lld := llvm_root / "build/bin/ld.lld"
libclang := llvm_root / "build/lib"
macro_dylib := "target/release/libmac_toolbox_macros.dylib"
sys_rlib := "target/powerpc-unknown-macos9/release/libmac_toolbox_sys.rlib"
toolbox_rlib := "target/powerpc-unknown-macos9/release/libmac_toolbox.rlib"

# Build everything from scratch
build-all: build-macros build-toolbox
    @echo "✓ All crates built successfully"

# Build the proc macro crate (must use same rustc as for compilation)
build-macros:
    RUSTC="{{rustc}}" cargo build --release -p mac-toolbox-macros
    @echo "✓ Built {{macro_dylib}}"

# Regenerate FFI bindings (run after modifying build.rs allowlist)
regenerate-bindings:
    #!/usr/bin/env bash
    set -euo pipefail
    LLVM_ABS=$(cd "{{llvm_root}}" && pwd)
    echo "Generating bindings with custom clang..."
    LIBCLANG_PATH="$LLVM_ABS/build/lib" LLVM_ROOT="$LLVM_ABS" cargo build --release -p mac-toolbox-sys
    cp target/release/build/mac-toolbox-sys-*/out/bindings.rs target/bindings.rs 2>/dev/null || \
        cp target/debug/build/mac-toolbox-sys-*/out/bindings.rs target/bindings.rs
    echo "✓ Bindings regenerated at target/bindings.rs"

# Build mac-toolbox-sys bindings for the target (runs bindgen on host, compiles for target)
build-sys:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p target/powerpc-unknown-macos9/release

    # Resolve absolute paths
    LLVM_ABS=$(cd "{{llvm_root}}" && pwd)

    # First run cargo build on the host to generate bindings via build.rs
    LIBCLANG_PATH="$LLVM_ABS/build/lib" LLVM_ROOT="$LLVM_ABS" cargo build --release -p mac-toolbox-sys

    # Copy the generated bindings.rs to a known location
    cp target/release/build/mac-toolbox-sys-*/out/bindings.rs target/bindings.rs 2>/dev/null || \
     cp target/debug/build/mac-toolbox-sys-*/out/bindings.rs target/bindings.rs

    # Now compile mac-toolbox-sys for the target using the pre-generated bindings
    "{{rustc}}" --crate-name mac_toolbox_sys --crate-type rlib \
        --target powerpc-unknown-macos9 \
        -C opt-level=s -C panic=abort \
        --cfg 'feature="pregenerated"' \
        mac-toolbox-sys/src/lib.rs -o "{{sys_rlib}}"
    echo "✓ Built {{sys_rlib}}"

# Build the mac-toolbox runtime crate for the target
build-toolbox: build-sys
    @mkdir -p target/powerpc-unknown-macos9/release
    "{{rustc}}" --crate-name mac_toolbox --crate-type rlib \
        --target powerpc-unknown-macos9 \
        -C opt-level=s -C panic=abort \
        --extern mac_toolbox_sys="{{sys_rlib}}" \
        mac-toolbox/src/lib.rs -o "{{toolbox_rlib}}"
    @echo "✓ Built {{toolbox_rlib}}"

# Build a simple test program with #[cfm_main(no_alloc)] (no heap allocation)
# This produces a PEF binary without resource fork - use build-app for Mac OS 9
# Usage: just build-test examples/beep_test.rs
build-test source: build-macros build-toolbox
    #!/usr/bin/env bash
    set -euo pipefail

    SOURCE="{{source}}"
    NAME="${SOURCE%.rs}"
    NAME="${NAME##*/}"

    echo "Building $NAME..."

    # Compile to object file
    # Need mac_toolbox_sys (rlib), mac_toolbox (rlib), and mac_toolbox_macros (dylib)
    # -L tells rustc where to find dependency rlibs
    "{{rustc}}" --target powerpc-unknown-macos9 \
        -L target/powerpc-unknown-macos9/release \
        --extern mac_toolbox_sys="{{sys_rlib}}" \
        --extern mac_toolbox="{{toolbox_rlib}}" \
        --extern mac_toolbox_macros="{{macro_dylib}}" \
        --emit=obj -C opt-level=s -C panic=abort \
        "$SOURCE" -o "target/$NAME.o"

    # Link to PEF (simple programs only need the object file + imports)
    "{{lld}}" -flavor pef -e __start \
        "target/$NAME.o" -lInterfaceLib -o "target/$NAME.pef"

    echo "✓ Built target/$NAME.pef"
    echo "  Note: Run 'just prepare $NAME' to add Mac OS 9 resources"

# Build and prepare simple program for Mac OS 9 (with cfrg resource fork)
# This produces a complete Mac OS 9 application with resource fork
# Usage: just build-app examples/beep_test.rs
build-app source:
    #!/usr/bin/env bash
    set -euo pipefail

    SOURCE="{{source}}"
    NAME="${SOURCE%.rs}"
    NAME="${NAME##*/}"

    just build-test "$SOURCE"
    just prepare "$NAME"

# Add Mac OS 9 resource fork (cfrg) to a PEF binary
# Required for Mac OS 9 to recognize and run the application
# Usage: just prepare myapp           # For target/myapp.pef
# Usage: just prepare myapp "My App"  # With custom fragment name
prepare name fragment_name="":
    #!/usr/bin/env bash
    set -euo pipefail

    NAME="{{name}}"
    FRAG_NAME="{{fragment_name}}"
    if [ -z "$FRAG_NAME" ]; then
        FRAG_NAME="$NAME"
    fi
    PEF="target/$NAME.pef"

    if [ ! -f "$PEF" ]; then
        echo "Error: $PEF not found. Build first with 'just build-test' or 'just build-alloc-app'"
        exit 1
    fi

    # Generate cfrg resource fork
    "{{llvm_root}}/scripts/generate_cfrg_resource.sh" "$PEF" "$FRAG_NAME"

    echo "✓ Ready for Mac OS 9: $PEF"

# Copy a prepared binary to the shared directory (for SheepShaver/emulator access)
# Preserves resource fork using ditto
# Usage: just deploy myapp
deploy name:
    #!/usr/bin/env bash
    set -euo pipefail

    NAME="{{name}}"
    PEF="target/$NAME.pef"
    DEST="{{shared_dir}}/$NAME"

    if [ ! -f "$PEF" ]; then
        echo "Error: $PEF not found. Build first with 'just build-app' or 'just build-alloc-app'"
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

# Build, prepare, and deploy in one step
# Usage: just release examples/beep_test.rs
release source:
    #!/usr/bin/env bash
    set -euo pipefail

    SOURCE="{{source}}"
    NAME="${SOURCE%.rs}"
    NAME="${NAME##*/}"

    just build-app "$SOURCE"
    just deploy "$NAME"

# Build with alloc, prepare, and deploy in one step
# Usage: just release-alloc examples/vec_alloc_test.rs
release-alloc source:
    #!/usr/bin/env bash
    set -euo pipefail

    SOURCE="{{source}}"
    NAME="${SOURCE%.rs}"
    NAME="${NAME##*/}"

    just build-alloc-app "$SOURCE"
    just deploy "$NAME"

# Stdlib rlib paths
stdlib_dir := rust_root / "build/aarch64-apple-darwin/stage1/lib/rustlib/powerpc-unknown-macos9/lib"
core_rlib := stdlib_dir / "libcore-64acd035231f289d.rlib"
alloc_rlib := stdlib_dir / "liballoc-3dfa8aee57aa252e.rlib"
compiler_builtins_rlib := stdlib_dir / "libcompiler_builtins-894a072800a84c85.rlib"

# Build a program that uses alloc (Vec, Box, String, etc.) and prepare for Mac OS 9
# This includes the global allocator and links with compiler_builtins for memcpy/memset
# Usage: just build-alloc-app examples/vec_alloc_test.rs
build-alloc-app source: build-macros build-toolbox
    #!/usr/bin/env bash
    set -euo pipefail

    SOURCE="{{source}}"
    NAME="${SOURCE%.rs}"
    NAME="${NAME##*/}"

    echo "Building $NAME (with alloc support)..."

    # Use rustc to link - this generates the allocator shims
    # The target spec already has pre_link_args for -flavor pef -e __start
    # and late_link_args for -lInterfaceLib
    "{{rustc}}" --target powerpc-unknown-macos9 \
        -L target/powerpc-unknown-macos9/release \
        -L "{{stdlib_dir}}" \
        --extern mac_toolbox_sys="{{sys_rlib}}" \
        --extern mac_toolbox="{{toolbox_rlib}}" \
        --extern mac_toolbox_macros="{{macro_dylib}}" \
        -C opt-level=s -C panic=abort \
        -C linker="{{lld}}" \
        "$SOURCE" -o "target/$NAME.pef"

    echo "✓ Compiled target/$NAME.pef"

    # Add Mac OS 9 resource fork
    just prepare "$NAME"

# Clean build artifacts
clean:
    cargo clean
    rm -f target/*.o target/*.pef

# Clean and rebuild everything
rebuild: clean build-all

# Show toolchain info
info:
    @echo "=== Toolchain Paths ==="
    @echo "Rust compiler: {{rustc}}"
    @echo "LLD linker:    {{lld}}"
    @echo "LLVM libclang: {{libclang}}"
    @echo "Shared dir:    {{shared_dir}}"
    @echo ""
    @echo "=== Build Artifacts ==="
    @echo "Macro dylib:   {{macro_dylib}}"
    @echo "Sys rlib:      {{sys_rlib}}"
    @echo "Toolbox rlib:  {{toolbox_rlib}}"
    @echo ""
    @echo "=== Status ==="
    @test -f "{{rustc}}" && echo "  ✓ rustc exists" || echo "  ✗ rustc not found"
    @test -f "{{lld}}" && echo "  ✓ lld exists" || echo "  ✗ lld not found"
    @test -d "{{libclang}}" && echo "  ✓ libclang exists" || echo "  ✗ libclang not found"
    @test -d "{{shared_dir}}" && echo "  ✓ shared dir exists" || echo "  ✗ shared dir not found (will be created on deploy)"
    @test -f "{{macro_dylib}}" && echo "  ✓ macro built" || echo "  ✗ macro not built (run 'just build-macros')"
    @test -f "target/bindings.rs" && echo "  ✓ bindings generated" || echo "  ✗ bindings not generated (run 'just regenerate-bindings')"
    @test -f "{{sys_rlib}}" && echo "  ✓ sys built" || echo "  ✗ sys not built (run 'just build-sys')"
    @test -f "{{toolbox_rlib}}" && echo "  ✓ toolbox built" || echo "  ✗ toolbox not built (run 'just build-toolbox')"

# Check that the macro compiles (quick syntax check)
check:
    cargo check -p mac-toolbox-macros

# List available examples
examples:
    #!/usr/bin/env bash
    echo "=== Available Examples ==="
    echo ""
    echo "Simple (no heap allocation) - use 'just build-test':"
    for f in examples/*.rs; do
        if grep -q 'no_alloc' "$f" 2>/dev/null; then
            echo "  $f"
        fi
    done
    echo ""
    echo "With allocator (Vec/String/Box) - use 'just build-alloc-app':"
    for f in examples/*.rs; do
        if ! grep -q 'no_alloc' "$f" 2>/dev/null; then
            echo "  $f"
        fi
    done
