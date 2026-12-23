# mac-toolbox-rs justfile
# Build tools for Classic Mac OS Rust development (PowerPC and 68k)
#
# Quick Start:
#   just build-all                      # Build the crates for both CPUs
#   just build-example NAME             # Build a core example for PowerPC
#   just build-app-example NAME         # Build an app framework example for PowerPC
#   just build-app-example-68k NAME     # The same for 68k
#   just build-gui-example NAME         # Build a mac-toolbox-gui example for PowerPC
#   just build-gui-example-68k NAME     # The same for 68k
#   just build-facade-example NAME      # An example of the mac-toolbox facade crate, PowerPC
#   just build-facade-example-68k NAME  # The same for 68k
#   just test-gui                       # Run the mac-toolbox-gui examples on this computer
#   just build-std-example PKG NAME     # An example that uses std (std_demo, std_counter), PowerPC
#   just build-std-example-68k PKG NAME # The same for 68k
#   just compile-fail                   # The compile-fail suite, both CPUs
#   just smoke [MACHINES] [TOOLCHAIN]   # Every example in QEMU, unattended (smoke/examples.toml)
#   just release NAME                   # Build and deploy (PowerPC)
#
# A build writes two files to target/<target>/release/examples/:
#   NAME       a Mac file with both forks (copy it with ditto)
#   NAME.bin   the same as MacBinary (for hcopy -m and emulators)
# The linker step (tools/mac_link.py) adds the cfrg, SIZE and CODE resources
# and those the mac-toolbox-rsrc macros made; there is no separate step for it.

# Default recipe
default:
    @just --list

# Paths (can be overridden with environment variables)
# The sibling folders (clang-retro-mac-sdk, rust-lang-rust, ...): the folder this
# repository is in, unless CLASSIC_MAC_PROJECTS says otherwise. A user of an
# installed classic Mac toolchain needs none of them (see README.md).
projects := env_var_or_default("CLASSIC_MAC_PROJECTS", parent_directory(justfile_directory()))
sdk_root := env_var_or_default("MAC_SDK", projects + "/clang-retro-mac-sdk")
rust_root := env_var_or_default("RUST_ROOT", projects + "/rust-lang-rust")
shared_dir := env_var_or_default("SHARED_DIR", projects + "/llvm-classic-mac/shared")

# The two targets
ppc := "powerpc-apple-macos9"
m68k := "m68k-apple-macos"
aux := "m68k-apple-aux"

# Build everything from scratch
build-all:
    cargo build --release -p mac-toolbox-macros
    cargo build --release -p mac-toolbox-rsrc-macros
    cargo build --release -p mac-toolbox-base --target {{ppc}}
    cargo build --release -p mac-toolbox-base --target {{m68k}}
    cargo build --release -p mac-toolbox-core --target {{ppc}}
    cargo build --release -p mac-toolbox-app --target {{ppc}}
    cargo build --release -p mac-toolbox-core --target {{m68k}}
    cargo build --release -p mac-toolbox-app --target {{m68k}}
    cargo build --release -p mac-toolbox --target {{ppc}}
    cargo build --release -p mac-toolbox --target {{m68k}}
    @echo "✓ All crates built successfully"

# Regenerate mac-toolbox-sys/src/generated.rs from the SDK's API definitions
# (needs python3 with PyYAML; gen/left-out.txt lists what was left out and why)
regenerate-bindings:
    python3 mac-toolbox-sys/gen/gen_bindings.py --sdk "{{sdk_root}}" --report mac-toolbox-sys/gen/left-out.txt
    @echo "✓ Bindings regenerated at mac-toolbox-sys/src/generated.rs"

# Rebuild mac-toolbox-sys/prebuilt/m68k/{full,std}/libmtbglue68k.a, the 68k glue that users
# without clang-retro's clang and the SDK link, from the current sources (after
# regenerate-bindings or an SDK change). It runs build.rs itself, so the recipe is the same.
prebuild-glue:
    MAC_SDK="{{sdk_root}}" python3 tools/prebuild-glue.py --write

# Fail when the prebuilt 68k glue no longer matches the sources (part of `just check`)
check-glue:
    MAC_SDK="{{sdk_root}}" python3 tools/prebuild-glue.py --check

# Run the echo server that examples/net_check.rs talks to (127.0.0.1:7007, TCP and UDP).
net-echo:
    python3 tools/net-echo.py

# Build an example for one target.
_build package name target features lto:
    #!/usr/bin/env bash
    set -euo pipefail
    CARGO_PROFILE_RELEASE_LTO="{{lto}}" cargo build --package "{{package}}" --example "{{name}}" --release \
        --target "{{target}}" {{ if features != "" { "--features=" + features } else { "" } }}
    echo "✓ Built target/{{target}}/release/examples/{{name}} and {{ if target == aux { "%" + name } else { name + ".bin" } }}"

# Build a core example for PowerPC (event_loop, handles, quickdraw, silly_balls, etc.)
# Usage: just build-example event_loop
# Usage: just build-example panic_alert panic_alert
build-example name features="": (_build "mac-toolbox-core" name ppc features "off")

# Build a core example for 68k
build-example-68k name features="": (_build "mac-toolbox-core" name m68k features "fat")

# Build a core example for PowerPC, showing rustc's linker arguments and the SDK linker's command line
# Usage: just build-example-verbose event_loop
build-example-verbose name features="":
    MAC_LINK_VERBOSE=1 cargo build --package mac-toolbox-core --example {{name}} --release --target {{ppc}} -vv {{ if features != "" { "--features=" + features } else { "" } }}

# Build an app framework example for PowerPC (toolbox_demo, menu_bar, trait_app, etc.)
# Usage: just build-app-example toolbox_demo
build-app-example name features="": (_build "mac-toolbox-app" name ppc features "off")

# Build an app framework example for 68k
build-app-example-68k name features="": (_build "mac-toolbox-app" name m68k features "fat")

# Build a core example as a Toolbox program for A/UX. It writes NAME and %NAME
# (the resources) to target/m68k-apple-aux/release/examples/: copy both.
build-example-aux name features="": (_build "mac-toolbox-core" name aux features "fat")

# Build an app framework example for A/UX
build-app-example-aux name features="": (_build "mac-toolbox-app" name aux features "fat")

# Build a mac-toolbox-gui example for PowerPC (dialog_sample, counter, salt_road)
# Usage: just build-gui-example counter
build-gui-example name features="": (_build "mac-toolbox-gui" name ppc features "off")

# Build a mac-toolbox-gui example for 68k
build-gui-example-68k name features="": (_build "mac-toolbox-gui" name m68k features "fat")

# Build an example of the mac-toolbox facade (the one-dependency crate) for PowerPC
# Usage: just build-facade-example facade_demo
#        just build-facade-example facade_counter gui
build-facade-example name features="": (_build "mac-toolbox" name ppc features "off")

# Build an example of the mac-toolbox facade for 68k (and for A/UX)
build-facade-example-68k name features="": (_build "mac-toolbox" name m68k features "fat")
build-facade-example-aux name features="": (_build "mac-toolbox" name aux features "fat")

# Build an example that uses Rust's standard library (feature std): std is built with it
# (-Zbuild-std) over the SDK's C library (MAC_CLIB, see tools/mac_link.py).
# Usage: just build-std-example mac-toolbox-app std_demo
#        just build-std-example mac-toolbox-gui std_counter
build-std-example package name features="": (_build_std package name ppc features "off")
build-std-example-68k package name features="": (_build_std package name m68k features "fat")

_build_std package name target features lto:
    #!/usr/bin/env bash
    set -euo pipefail
    RUSTC_BOOTSTRAP=1 CARGO_PROFILE_RELEASE_LTO="{{lto}}" cargo build --package "{{package}}" --example "{{name}}" --release \
        --target "{{target}}" --features "std{{ if features != "" { "," + features } else { "" } }}" \
        -Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem
    echo "✓ Built target/{{target}}/release/examples/{{name}} and {{name}}.bin"

# Build a mac-toolbox-gui example for A/UX
build-gui-example-aux name features="": (_build "mac-toolbox-gui" name aux features "fat")

# Run the mac-toolbox-gui examples on this computer, against the pretend Toolbox
# (mac-toolbox-gui/tests/scripts.rs), and the macro crate's own tests
test-gui:
    cargo test -p mac-toolbox-gui -p mac-toolbox-gui-macros
    cargo test -p mac-toolbox-gui --features async --test scripts --test tasks
    cargo test -p mac-toolbox --features gui

# The async layer's tests on this computer (executor, timers, wakers, with a
# fake clock; with std also the thread pool, on real threads):
# mac-toolbox-async/src/tests.rs
test-async:
    cargo test -p mac-toolbox-async --features alloc --lib
    cargo test -p mac-toolbox-async --features std --lib

# Check the 68k code the async layer runs at interrupt level (no A5, registers
# saved, `done` before PENDING before WakeUpProcess): builds aio_net's fat-LTO
# object and reads it with tools/check-irq.py
check-irq:
    #!/usr/bin/env bash
    set -euo pipefail
    # cargo's target folder (CARGO_TARGET_DIR or build.target-dir, else target/)
    dir=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
    # Remove the object and the files cargo checks, or cargo finds the build
    # fresh, writes no object and the check reads none.
    rm -f "$dir"/{{m68k}}/release/examples/aio_net-*
    CARGO_PROFILE_RELEASE_LTO=fat cargo rustc -p mac-toolbox-async --example aio_net --features alloc --release --target {{m68k}} -- --emit=obj
    LLVM_BIN="{{projects}}/clang-retro-llvm/build/bin" python3 tools/check-irq.py "$dir"/{{m68k}}/release/examples/aio_net-*.o

# Smoke tests: build every example (smoke/examples.toml) and run it unattended in QEMU, on the
# q800 (the emulator site's hosted ROM and System 7.5.3 Run disk, from a local checkout of
# mac-toolbox-rs-emulator) and on Mac OS 9.2.1 (the classic-mac library's install CD), with the
# toolchain repository's runner (rust-classic-mac-toolchain/runner, mac-run). Results go to
# target/smoke/results (summary.md, junit.xml, a folder per run).
#   just smoke                                  # +classic-mac, every machine
#   just smoke q800 live                        # the development trees, the q800 only
#   just smoke q800 +classic-mac --filter counter
# Every example in QEMU, unattended (smoke/examples.toml)
smoke machines="q800,os9-ppc,os9-68k" toolchain="+classic-mac" *args="":
    MANIFEST="{{justfile_directory()}}/smoke/examples.toml" OUT="{{justfile_directory()}}/target/smoke" \
        CLASSIC_MAC_PROJECTS="{{projects}}" \
        "{{projects}}/rust-classic-mac-toolchain/scripts/smoke.sh" --toolchain "{{toolchain}}" --machines "{{machines}}" -- {{args}}

# The compile-fail suite (compile-fail/): misuses of handles, locks, ids and
# threads that must not compile, and controls that must, on both CPUs
compile-fail *names:
    tools/compile-fail.sh {{names}}

# Build all examples of the three crates that have them, for both CPUs
build-examples:
    cargo build --package mac-toolbox-core --examples --release --target {{ppc}}
    cargo build --package mac-toolbox-app --examples --release --target {{ppc}}
    cargo build --package mac-toolbox-core --examples --release --target {{m68k}}
    cargo build --package mac-toolbox-app --examples --release --target {{m68k}}
    cargo build --package mac-toolbox-gui --examples --release --target {{ppc}}
    CARGO_PROFILE_RELEASE_LTO=fat cargo build --package mac-toolbox-gui --examples --release --target {{m68k}}
    cargo build --package mac-toolbox --examples --release --target {{ppc}}
    cargo build --package mac-toolbox --example facade_counter --release --target {{ppc}} --features gui
    CARGO_PROFILE_RELEASE_LTO=fat cargo build --package mac-toolbox --examples --release --target {{m68k}}
    CARGO_PROFILE_RELEASE_LTO=fat cargo build --package mac-toolbox --example facade_counter --release --target {{m68k}} --features gui
    @echo "✓ Built all examples"

# No longer needed: the linker step adds the resource fork (see the top of this file)
prepare name fragment_name="":
    @echo "Nothing to do: the build already put the resource fork on {{name}}."

# Copy a built application to the shared directory (for SheepShaver/emulator access)
# Preserves the resource fork using ditto
# Usage: just deploy myapp            # PowerPC
# Usage: just deploy myapp 68k
deploy name cpu="ppc":
    #!/usr/bin/env bash
    set -euo pipefail

    NAME="{{name}}"
    TARGET="{{ if cpu == "68k" { m68k } else { ppc } }}"
    APP="target/$TARGET/release/examples/$NAME"
    DEST="{{shared_dir}}/$NAME"

    if [ ! -f "$APP" ]; then
        echo "Error: $APP not found. Build it first."
        exit 1
    fi
    if [ ! -s "$APP/..namedfork/rsrc" ]; then
        echo "Warning: $APP has no resource fork; use $APP.bin instead."
    fi

    mkdir -p "{{shared_dir}}"
    # Use ditto to preserve resource fork and extended attributes
    ditto "$APP" "$DEST"

    echo "✓ Deployed to: $DEST"

# Build and deploy in one step (core examples, PowerPC)
# Usage: just release event_loop
release name:
    just build-example {{name}}
    just deploy {{name}}

# Build and deploy an app framework example (PowerPC)
# Usage: just release-app toolbox_demo
release-app name:
    just build-app-example {{name}}
    just deploy {{name}}

# Clean build artifacts
clean:
    cargo clean

# Clean and rebuild everything
rebuild: clean build-all

# Show toolchain info
info:
    @echo "=== Toolchain Paths ==="
    @echo "Rust:          {{rust_root}}"
    @echo "Mac SDK:       {{sdk_root}}"
    @echo "Shared dir:    {{shared_dir}}"
    @echo ""
    @echo "=== Status ==="
    @test -x "{{rust_root}}/build/host/stage1/bin/rustc" && echo "  ✓ rustc (stage 1) exists" || echo "  ✗ rustc not found: build rust-lang-rust"
    @test -f "{{sdk_root}}/tools/link/peflink.py" && echo "  ✓ SDK linkers exist" || echo "  ✗ SDK not found"
    @test -d "{{shared_dir}}" && echo "  ✓ shared dir exists" || echo "  ✗ shared dir not found (will be created on deploy)"

# Check built applications' resource forks with Apple's Rez and DeRez
# Usage: just check-resources                 (every built example, both CPUs)
# Usage: just check-resources resource_check  (one example, both CPUs)
check-resources name="*":
    python3 tools/check-resources.py target/{{ppc}}/release/examples/{{name}}.bin target/{{m68k}}/release/examples/{{name}}.bin

# Check that crates compile
check: check-glue
    cargo check -p mac-toolbox-macros
    cargo check -p mac-toolbox-rsrc-macros
    cargo check -p mac-toolbox-rsrc
    cargo check -p mac-toolbox-gui-macros
    cargo check -p mac-toolbox-gui --examples
    cargo check -p mac-toolbox --features gui
    cargo check -p mac-toolbox-base --target {{ppc}}
    cargo check -p mac-toolbox-core --target {{ppc}}
    cargo check -p mac-toolbox-app --target {{ppc}}
    cargo check -p mac-toolbox-gui --target {{ppc}}
    cargo check -p mac-toolbox --target {{ppc}} --features gui --examples
    cargo check -p mac-toolbox-base --target {{m68k}}
    cargo check -p mac-toolbox-core --target {{m68k}}
    cargo check -p mac-toolbox-app --target {{m68k}}
    cargo check -p mac-toolbox-gui --target {{m68k}}
    cargo check -p mac-toolbox --target {{m68k}} --features gui --examples
    cargo check -p mac-toolbox-base --target {{ppc}} --features aio,alloc
    cargo check -p mac-toolbox-base --target {{m68k}} --features aio,alloc
    cargo check -p mac-toolbox-async --target {{ppc}} --examples
    cargo check -p mac-toolbox-async --target {{ppc}} --features alloc --example aio_tasks --example aio_files --example aio_net --example aio_regress --example aio_noinit
    cargo check -p mac-toolbox-async --target {{m68k}} --examples
    cargo check -p mac-toolbox-async --target {{m68k}} --features alloc --example aio_tasks --example aio_files --example aio_net --example aio_regress --example aio_noinit
    cargo check -p mac-toolbox-async --target {{ppc}} --features alloc --example async_many
    cargo check -p mac-toolbox-async --target {{m68k}} --features alloc --example async_many
    cargo check -p mac-toolbox --target {{ppc}} --features gui,async --example async_plus --example async_fetch
    cargo check -p mac-toolbox --target {{ppc}} --features altivec
    cargo check -p mac-toolbox --target {{m68k}} --features altivec
    cargo check -p mac-toolbox-app --target {{ppc}} --features async --example tasks
    cargo check -p mac-toolbox --target {{m68k}} --features gui,async --example async_plus --example async_fetch
    cargo check -p mac-toolbox-app --target {{m68k}} --features async --example tasks
    cargo check -p mac-toolbox-base --target {{aux}}
    cargo check -p mac-toolbox-core --target {{aux}}
    cargo check -p mac-toolbox-app --target {{aux}}
    cargo check -p mac-toolbox-gui --target {{aux}}
    cargo check -p mac-toolbox --target {{aux}} --features gui --examples

# List available examples
examples:
    @echo "=== Core Examples (mac-toolbox-core) ==="
    @echo ""
    @ls -1 mac-toolbox-core/examples/*.rs | xargs -I {} basename {} .rs
    @echo ""
    @echo "=== App Framework Examples (mac-toolbox-app) ==="
    @echo ""
    @ls -1 mac-toolbox-app/examples/*.rs | xargs -I {} basename {} .rs
    @echo ""
    @echo "=== GUI Examples (mac-toolbox-gui) ==="
    @echo ""
    @ls -1 mac-toolbox-gui/examples/*.rs | xargs -I {} basename {} .rs
    @echo ""
    @echo "=== Facade Examples (mac-toolbox) ==="
    @echo ""
    @ls -1 mac-toolbox/examples/*.rs | xargs -I {} basename {} .rs
