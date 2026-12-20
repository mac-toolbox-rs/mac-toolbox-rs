#!/usr/bin/env python3
"""Make, or check, mac-toolbox-sys's 68k glue built in advance.

    tools/prebuild-glue.py --write    rebuild prebuilt/m68k/{full,std}/libmtbglue68k.a
    tools/prebuild-glue.py --check    exit 1 when they differ from a fresh build

A user of the crates who has neither clang-retro's clang nor the clang-retro Mac
SDK (a dependency from git or crates.io, built with an installed classic Mac
toolchain) links these instead of compiling src/glue68k.c (mac-toolbox-sys/
build.rs). So that they are always what the sources give, this script does not
compile anything itself: it compiles build.rs with the host's rustc and runs
it, exactly as cargo would, once per variant:

    full   no feature std (or A/UX): the wrappers, glue68k_support.c and the
           SDK's runtime/libc/aslm.c and otnative.c
    std    feature std on classic Mac OS: the wrappers only (the C library has
           the rest)

The objects name their sources by file name only, llvm-ar writes no dates, and
build.rs passes -fno-ident (no .comment naming the repository clang was built
from), so the archives depend neither on where the trees are nor on which
remote clang came from: --check compares bytes.
Run --write after a change to src/glue68k.c (regenerate-bindings), to build.rs,
or to the SDK's sources and headers; `just check` runs --check.

Environment: MAC_CLANG and MAC_SDK as for build.rs (defaults: the sibling
folders clang-retro-llvm/build/bin/clang and clang-retro-mac-sdk), RUSTC (the
host compiler for build.rs; default rustc on the PATH).
"""
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
CRATE = os.path.join(REPO, "mac-toolbox-sys")
PROJECTS = os.path.dirname(REPO)
PREBUILT = os.path.join(CRATE, "prebuilt", "m68k")
VARIANTS = {
    "full": {},
    "std": {"CARGO_FEATURE_STD": "1"},
}


def build(tmp):
    """The two archives, fresh, in tmp/<variant>/libmtbglue68k.a."""
    clang = os.environ.get("MAC_CLANG", os.path.join(
        PROJECTS, "clang-retro-llvm", "build", "bin", "clang"))
    sdk = os.environ.get("MAC_SDK", os.path.join(PROJECTS, "clang-retro-mac-sdk"))
    for what, path in (("clang-retro's clang", clang), ("the clang-retro Mac SDK", sdk)):
        if not os.path.exists(path):
            sys.exit(f"prebuild-glue: no {what} at {path} (set MAC_CLANG / MAC_SDK)")
    script = os.path.join(tmp, "build-script")
    rustc = os.environ.get("RUSTC", "rustc")
    subprocess.run([rustc, "--edition", "2021", "-O", "--crate-name", "build_script_build",
                    os.path.join(CRATE, "build.rs"), "-o", script], check=True)
    out = {}
    for name, extra in VARIANTS.items():
        out_dir = os.path.join(tmp, name)
        os.makedirs(out_dir)
        env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"),
               "CARGO_MANIFEST_DIR": CRATE, "OUT_DIR": out_dir,
               "CARGO_CFG_TARGET_ARCH": "m68k", "CARGO_CFG_TARGET_OS": "macosclassic",
               "MAC_CLANG": clang, "MAC_SDK": sdk, **extra}
        r = subprocess.run([script], env=env, capture_output=True, text=True)
        if r.returncode:
            sys.exit(f"prebuild-glue: build.rs failed for {name}:\n{r.stdout}{r.stderr}")
        lib = os.path.join(out_dir, "libmtbglue68k.a")
        if not os.path.isfile(lib):
            sys.exit(f"prebuild-glue: build.rs made no {lib}")
        out[name] = lib
    return out


def main():
    if sys.argv[1:] not in (["--write"], ["--check"]):
        sys.exit(__doc__)
    with tempfile.TemporaryDirectory(prefix="prebuild-glue-") as tmp:
        fresh = build(tmp)
        stale = []
        for name, lib in fresh.items():
            dest = os.path.join(PREBUILT, name, "libmtbglue68k.a")
            new = open(lib, "rb").read()
            old = open(dest, "rb").read() if os.path.exists(dest) else None
            if sys.argv[1] == "--write":
                os.makedirs(os.path.dirname(dest), exist_ok=True)
                shutil.copyfile(lib, dest)
                print(f"prebuild-glue: {os.path.relpath(dest, REPO)}: {len(new)} bytes"
                      + ("" if old != new else " (unchanged)"))
            elif old != new:
                stale.append(os.path.relpath(dest, REPO)
                             + (" is missing" if old is None else " differs"))
        if stale:
            sys.exit("prebuild-glue: stale: " + "; ".join(stale) +
                     " from a build of the current sources; run tools/prebuild-glue.py --write")
        if sys.argv[1] == "--check":
            print("prebuild-glue: prebuilt/m68k/{full,std}/libmtbglue68k.a match the sources")


if __name__ == "__main__":
    main()
