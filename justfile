# mac-toolbox-rs justfile
# Build tools for Classic Mac OS Rust development

# Default recipe
default:
    @just --list

# Paths (can be overridden with environment variables)
rust_root := env_var_or_default("RUST_ROOT", "../rust")
llvm_root := env_var_or_default("LLVM_ROOT", "../llvm-project")
rustc := rust_root / "build/aarch64-apple-darwin/stage1/bin/rustc"
lld := llvm_root / "build/bin/ld.lld"
macro_dylib := "target/release/libmac_toolbox_macros.dylib"
sys_rlib := "target/powerpc-unknown-macos9/release/libmac_toolbox_sys.rlib"
toolbox_rlib := "target/powerpc-unknown-macos9/release/libmac_toolbox.rlib"

# Build the proc macro crate (must use same rustc as for compilation)
build-macros:
    RUSTC="{{rustc}}" cargo build --release -p mac-toolbox-macros
    @echo "✓ Built {{macro_dylib}}"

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

# Build a simple test program with #[cfm_main] (no stdlib)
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

# Build and prepare for Mac OS 9 (adds cfrg resource)
build-app source:
    #!/usr/bin/env bash
    set -euo pipefail

    SOURCE="{{source}}"
    NAME="${SOURCE%.rs}"
    NAME="${NAME##*/}"

    just build-test "$SOURCE"

    # Generate cfrg resource
    "{{llvm_root}}/scripts/generate_cfrg_resource.sh" "target/$NAME.pef" "$NAME"

    echo "✓ Ready for Mac OS 9: target/$NAME.pef"

# Stdlib rlib paths
stdlib_dir := rust_root / "build/aarch64-apple-darwin/stage1/lib/rustlib/powerpc-unknown-macos9/lib"
core_rlib := stdlib_dir / "libcore-64acd035231f289d.rlib"
alloc_rlib := stdlib_dir / "liballoc-3dfa8aee57aa252e.rlib"
compiler_builtins_rlib := stdlib_dir / "libcompiler_builtins-894a072800a84c85.rlib"

# Build a program that uses alloc (Vec, Box, String, etc.)
# Usage: just build-alloc-app examples/alloc_test.rs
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

    # Generate cfrg resource
    "{{llvm_root}}/scripts/generate_cfrg_resource.sh" "target/$NAME.pef" "$NAME"

    echo "✓ Built target/$NAME.pef (with alloc)"

# Clean build artifacts
clean:
    cargo clean
    rm -f target/*.o target/*.pef

# Show toolchain info
info:
    @echo "Rust compiler: {{rustc}}"
    @echo "LLD linker: {{lld}}"
    @echo "Macro dylib: {{macro_dylib}}"
    @echo "Toolbox rlib: {{toolbox_rlib}}"
    @test -f "{{rustc}}" && echo "  ✓ rustc exists" || echo "  ✗ rustc not found"
    @test -f "{{lld}}" && echo "  ✓ lld exists" || echo "  ✗ lld not found"
    @test -f "{{macro_dylib}}" && echo "  ✓ macro built" || echo "  ✗ macro not built (run 'just build-macros')"
    @test -f "{{toolbox_rlib}}" && echo "  ✓ toolbox built" || echo "  ✗ toolbox not built (run 'just build-toolbox')"
