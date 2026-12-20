//! Builds the 68k C glue (`src/glue68k.c`) into a static library.
//!
//! Some Toolbox calls have no trap on 68k: Apple's static libraries held the
//! code for them, and the clang-retro Mac SDK's headers hold it now, as C.
//! `gen/gen_bindings.py` writes a wrapper for each one; this script compiles
//! them with clang-retro's clang. PowerPC needs nothing here: those calls are
//! imports from the shared libraries.
//!
//! - `MAC_CLANG`: clang-retro's clang (default: `../../clang-retro-llvm/build/bin/clang`)
//! - `MAC_SDK`: the clang-retro Mac SDK (default: `../../clang-retro-mac-sdk`)
//!
//! Without either (a user of the crate, from crates.io or a git dependency, has
//! neither clang-retro's clang nor the SDK beside it), the library built in
//! advance from the same sources is linked instead:
//! `prebuilt/m68k/full/libmtbglue68k.a`, or `prebuilt/m68k/std/libmtbglue68k.a`
//! with the feature `std` on classic Mac OS (only the wrappers, as below).
//! `tools/prebuild-glue.py` makes both by running this script
//! (`just prebuild-glue`), and `just check-glue` fails when they no longer match
//! the sources. Set `MAC_CLANG` or `MAC_SDK` to build from source anyway.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=MAC_CLANG");
    println!("cargo:rerun-if-env-changed=MAC_SDK");
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("m68k") {
        return;
    }

    let here = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let projects = here.join("../..");
    // With std (feature `std`) on classic Mac OS the SDK's C library is
    // linked too, and it has the last three sources below itself: only the
    // wrappers are built. (On A/UX std's C library is A/UX's own: nothing
    // changes there.)
    let std_libc = env::var_os("CARGO_FEATURE_STD").is_some()
        && env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("aux");
    let prebuilt = here.join("prebuilt/m68k").join(if std_libc { "std" } else { "full" });
    let from_source = env::var_os("MAC_CLANG").is_some()
        || env::var_os("MAC_SDK").is_some()
        || projects.join("clang-retro-llvm/build/bin/clang").exists();
    if !from_source && prebuilt.join("libmtbglue68k.a").exists() {
        println!("cargo:rerun-if-changed={}", prebuilt.join("libmtbglue68k.a").display());
        println!("cargo:rustc-link-search=native={}", prebuilt.display());
        println!("cargo:rustc-link-lib=static=mtbglue68k");
        return;
    }
    let clang = env::var_os("MAC_CLANG")
        .map(PathBuf::from)
        .unwrap_or_else(|| projects.join("clang-retro-llvm/build/bin/clang"));
    let sdk = env::var_os("MAC_SDK")
        .map(PathBuf::from)
        .unwrap_or_else(|| projects.join("clang-retro-mac-sdk"));
    let ar = clang.with_file_name("llvm-ar");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let lib = out.join("libmtbglue68k.a");

    // The generated wrappers, this crate's support code, and two of the SDK's
    // own C sources, unchanged: the Apple Shared Library Manager client
    // (aslm.c) and the Open Transport calls made through it (otnative.c).
    let libc = sdk.join("runtime/libc");
    let sources: &[PathBuf] = if std_libc {
        &[here.join("src/glue68k.c")]
    } else {
        &[
            here.join("src/glue68k.c"),
            here.join("src/glue68k_support.c"),
            libc.join("aslm.c"),
            libc.join("otnative.c"),
        ]
    };
    let mut objects = Vec::new();
    for source in sources {
        println!("cargo:rerun-if-changed={}", source.display());
        let obj = out.join(source.file_stem().unwrap()).with_extension("o");
        run(Command::new(&clang)
            .args(["--target=m68k-apple-macos", "-Os", "-ffreestanding", "-fno-builtin"])
            .args(["-ffunction-sections", "-fdata-sections", "-mcmodel=large"])
            // No .comment with clang's version: it names the repository clang
            // was built from, so the prebuilt glue would differ between two
            // builds of the same clang from different remotes (check-glue).
            .arg("-fno-ident")
            // <stdlib.h> and <string.h> for the SDK's sources (no C library).
            .arg("-I")
            .arg(here.join("src/glue68k-include"))
            .arg("-I")
            .arg(sdk.join("include"))
            .arg("-I")
            .arg(&libc)
            .arg("-c")
            .arg(source)
            .arg("-o")
            .arg(&obj));
        objects.push(obj);
    }
    let _ = std::fs::remove_file(&lib);
    run(Command::new(&ar).arg("rcs").arg(&lib).args(&objects));

    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=mtbglue68k");
}

fn run(cmd: &mut Command) {
    match cmd.status() {
        Ok(s) if s.success() => {}
        Ok(s) => panic!("{cmd:?} failed: {s}"),
        Err(e) => panic!("cannot run {cmd:?}: {e} (set MAC_CLANG and MAC_SDK)"),
    }
}
