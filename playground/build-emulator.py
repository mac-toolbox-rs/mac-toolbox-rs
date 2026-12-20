#!/usr/bin/env python3
"""Builds the emulator the published website's Run buttons use: our Infinite Mac, as a
static site for the folder /emulator/ of https://mac-toolbox-rs.github.io/ (the
repository mac-toolbox-rs/emulator, by default checked out as ../mac-toolbox-rs-emulator).

    python3 playground/build-emulator.py [--infinite-mac ../infinite-mac]
                                         [--out ../mac-toolbox-rs-emulator]

It runs Infinite Mac's production build with INFINITE_MAC_BASE=/emulator/ (our branch
`mac-toolbox-rs` of infinite-mac; see README.md, "The emulator") and copies what the
two Run machines need into the output folder, replacing what was there (except .git):

- the app, as embed.html (GitHub Pages serves /emulator/embed from it), with its
  scripts, styles, the emulator cores and the service worker loader;
- of the ROMs, only the Quadra 650's and the Power Macintosh 9500's;
- of the system disks, only the chunks of "System 7.5.3 (Run) HD" and "System 7.5.3
  (PPC Run) HD" (make-run-disks.py, then Infinite Mac's import-disks.py), in Disk/;
- index.html and 404.html, a page that says what this is and links to the website;
- smoke/apple-scsi-4.3.hda: Infinite Mac's "Device Image Header (Apple SCSI 4.3 Driver)",
  which the toolchain's smoke tests (mac-run, github.com/mac-toolbox-rs/toolchain runner/)
  wrap the 68k Run disk with to boot it in QEMU's Quadra 800 (they check it against their
  runner/assets.lock.json; without this copy they fetch it from Infinite Mac's git).

Then commit and push the output folder, as a new commit: never rewrite its history. The
smoke tests fetch the ROM and the Run disk from the repository at the commit their
assets.lock.json names (raw.githubusercontent.com), which must stay reachable; after a
change to the 68k Run disk, `mac-run assets lock` there takes the new commit. Infinite Mac's own server (a Cloudflare
Worker) is not needed: the chunks are static files, and disks from the website are
read by the page itself (src/defs/cdroms.ts on the branch).
"""
import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROJECTS = HERE.parent.parent
BASE = "/emulator/"
ROMS = ("Quadra-650-", "Power-Macintosh-9500-")
DISKS = ("System 7.5.3 (Run) HD.dsk", "System 7.5.3 (PPC Run) HD.dsk")
LEFT_OUT = {"monkey", "embed-testbed.html", "Covers", "index.html"}

NOTICE = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>mac-toolbox-rs emulator</title>
<style>
  body {{ font: 16px/1.5 system-ui, sans-serif; max-width: 40rem; margin: 4rem auto; padding: 0 1rem;
         color: #26241f; background: #fbf9f3; }}
  a {{ color: #5c4a1e; }}
</style>
</head>
<body>
<h1>mac-toolbox-rs emulator</h1>
<p>This folder is a build of <a href="https://infinitemac.org/">Infinite Mac</a> by Mihai Parparita
that runs the example programs of the <a href="{site}">mac-toolbox-rs website</a>:
a Quadra 650 and a Power Macintosh 9500 with System 7.5.3. Use the Run buttons on the
website's pages, such as <a href="{site}playground/">Try it</a>.</p>
<p>For every other Mac and system, visit <a href="https://infinitemac.org/">infinitemac.org</a>.
Source: <a href="https://github.com/mac-toolbox-rs/emulator">mac-toolbox-rs/emulator</a>.</p>
</body>
</html>
"""

README = """# emulator

[Infinite Mac](https://infinitemac.org/) by Mihai Parparita, built to run the example
programs of the mac-toolbox-rs website: https://mac-toolbox-rs.github.io/emulator/
(GitHub Pages, from `main`). The website's Run buttons embed `embed` with a disk image
from the website, for a Quadra 650 (Basilisk II) or a Power Macintosh 9500 (SheepShaver),
both with System 7.5.3 and the mac-toolbox-rs Run Launcher in Startup Items.

This repository holds only the built files. They are written by
`playground/build-emulator.py` in [mac-toolbox-rs](https://github.com/mac-toolbox-rs/mac-toolbox-rs)
from the branch `mac-toolbox-rs` of [mac-toolbox-rs/infinite-mac](https://github.com/mac-toolbox-rs/infinite-mac),
a fork of [mihaip/infinite-mac](https://github.com/mihaip/infinite-mac) ({commit}).
That build is for the folder `/emulator/`, serves Infinite Mac's disk chunks as static
files instead of through its server, and reads disks from the website directly.

- **Licenses:** Infinite Mac is under the Apache License 2.0 (`LICENSE`). The emulator
  cores in `assets/` are built from Basilisk II and SheepShaver
  ([macemu](https://github.com/mihaip/macemu), GPL 2) and the other emulators Infinite Mac
  includes, each under its own license; their sources are the submodules of
  infinite-mac at the commit above.
- **Apple software:** the ROMs of the Quadra 650 and the Power Macintosh 9500, and System
  7.5.3 (in `Disk/`), are Apple's, as on infinitemac.org.
"""


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--infinite-mac", type=Path, default=PROJECTS / "infinite-mac")
    ap.add_argument("--out", type=Path, default=PROJECTS / "mac-toolbox-rs-emulator")
    args = ap.parse_args()
    im, out = args.infinite_mac.resolve(), args.out.resolve()

    branch = subprocess.run(["git", "-C", im, "branch", "--show-current"],
                            capture_output=True, text=True).stdout.strip()
    if branch != "mac-toolbox-rs":
        sys.exit(f"{im} is on the branch {branch or '(none)'}, not mac-toolbox-rs")
    chunks = set()
    for disk in DISKS:
        manifest = im / "src" / "Data" / f"{disk}.json"
        if not manifest.is_file():
            sys.exit(f"{manifest}: missing; run make-run-disks.py and import-disks.py (README.md)")
        chunks.update(c for c in json.loads(manifest.read_text())["chunks"] if c)
    missing = [c for c in chunks if not (im / "Images" / "build" / f"{c}.chunk").is_file()]
    if missing:
        sys.exit(f"{len(missing)} chunks of the Run disks are not in Images/build: import the disks again")
    if not out.is_dir():
        sys.exit(f"{out}: no such folder (clone github.com/mac-toolbox-rs/emulator there)")

    print("Building Infinite Mac for", BASE)
    subprocess.run(["npx", "vp", "build"], cwd=im, check=True,
                   env=dict(os.environ, INFINITE_MAC_BASE=BASE))
    client = im / "build" / "client"
    if f'src="{BASE}assets/' not in (client / "index.html").read_text():
        sys.exit("the build is not for " + BASE)

    for entry in out.iterdir():
        if entry.name != ".git":
            shutil.rmtree(entry) if entry.is_dir() else entry.unlink()

    def keep(name):
        if name.endswith(".rom"):
            return name.startswith(ROMS)
        return not name.endswith(".hda")

    for entry in client.iterdir():
        if entry.name in LEFT_OUT:
            continue
        if entry.is_dir():
            shutil.copytree(entry, out / entry.name,
                            ignore=lambda folder, names: [n for n in names if not keep(n)])
        else:
            shutil.copy2(entry, out / entry.name)
    shutil.copy2(client / "index.html", out / "embed.html")
    if sum(1 for f in (out / "assets").rglob("*.rom")) != len(ROMS):
        sys.exit("expected exactly the ROMs of " + ", ".join(ROMS))

    (out / "Disk").mkdir()
    for c in chunks:
        shutil.copy2(im / "Images" / "build" / f"{c}.chunk", out / "Disk" / f"{c}.chunk")

    (out / "smoke").mkdir()
    shutil.copy2(im / "src" / "Data" / "Device Image Header (Apple SCSI 4.3 Driver).hda",
                 out / "smoke" / "apple-scsi-4.3.hda")

    site = "https://mac-toolbox-rs.github.io/"
    for name in ("index.html", "404.html"):
        (out / name).write_text(NOTICE.format(site=site))
    (out / ".nojekyll").write_text("")
    shutil.copy2(im / "LICENSE", out / "LICENSE")
    commit = subprocess.run(["git", "-C", im, "rev-parse", "--short", "origin/main"],
                            capture_output=True, text=True).stdout.strip() or "unknown"
    (out / "README.md").write_text(README.format(commit=f"based on its commit {commit}"))

    size = sum(f.stat().st_size for f in out.rglob("*") if f.is_file() and ".git" not in f.parts)
    print(f"{out}: {len(chunks)} disk chunks, {size / 1048576:.0f} MB. Commit and push it.")


if __name__ == "__main__":
    main()
