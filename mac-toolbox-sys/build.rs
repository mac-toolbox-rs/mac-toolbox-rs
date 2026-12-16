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
    // With std (feature `std`) on classic Mac OS the SDK's C library is
    // linked too, and it has the last three itself: only the wrappers are
    // built. (On A/UX std's C library is A/UX's own: nothing changes there.)
    let std_libc = env::var_os("CARGO_FEATURE_STD").is_some()
        && env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("aux");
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
