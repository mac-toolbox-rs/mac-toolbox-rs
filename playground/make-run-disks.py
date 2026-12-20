#!/usr/bin/env python3
"""Makes the system disks the Run buttons boot: copies of Infinite Mac's System 7.5.3
disks with the Run Launcher in Startup Items.

    python3 playground/make-run-disks.py [--infinite-mac ../infinite-mac]

reads   <infinite-mac>/Images/System 7.5.3 HD.dsk and System 7.5.3 (PPC) HD.dsk
writes  <infinite-mac>/Images/System 7.5.3 (Run) HD.dsk and System 7.5.3 (PPC Run) HD.dsk

The launcher is the only item in their Startup Items: anything started after it (the
disks come with Stickies there) would cover the program.

Then, in <infinite-mac>: npm run import-disks minimal (it chunks every disk whose name
has "System" in it). Our Infinite Mac branch defines the two disks (src/defs/disks.ts,
scripts/disks.py) as "System 7.5.3 - Run" and "System 7.5.3 - PowerPC Run".

Needs hfsutils and the launcher (sh playground/launcher/build.sh).
"""
import argparse
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
DISKS = [("System 7.5.3 HD.dsk", "System 7.5.3 (Run) HD.dsk"),
         ("System 7.5.3 (PPC) HD.dsk", "System 7.5.3 (PPC Run) HD.dsk")]


def hfs(home, *cmd):
    done = subprocess.run(cmd, env=dict(os.environ, HOME=home), capture_output=True, encoding="mac_roman")
    if done.returncode:
        raise SystemExit(f"{' '.join(cmd)}: {done.stderr.strip()}")
    return done.stdout


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--infinite-mac", type=Path, default=HERE.parent.parent / "infinite-mac")
    a = ap.parse_args()
    launcher = HERE / "launcher" / "out" / "launcher.bin"
    if not launcher.is_file():
        raise SystemExit(f"{launcher} is missing: run sh playground/launcher/build.sh")
    images = a.infinite_mac / "Images"
    for source, dest in DISKS:
        src, out = images / source, images / dest
        if not src.is_file():
            raise SystemExit(f"{src} is missing")
        shutil.copyfile(src, out)
        with tempfile.TemporaryDirectory(prefix="run-disks-") as home:
            volume = hfs(home, "hmount", str(out)).splitlines()[0]
            folder = ":System Folder:Startup Items"
            listing = hfs(home, "hls", "-1", ":System Folder").splitlines()
            if "Startup Items" not in listing:
                hfs(home, "hmkdir", folder)
            # Stickies starts after the launcher and would cover the program.
            for item in hfs(home, "hls", "-1", folder).splitlines():
                if item != "Run Launcher":
                    hfs(home, "hdel", f"{folder}:{item}")
            hfs(home, "hcopy", "-m", str(launcher), f"{folder}:Run Launcher")
            print(f"{out.name}: {volume}; Startup Items: {hfs(home, 'hls', '-1', folder).splitlines()}")
            hfs(home, "humount")


if __name__ == "__main__":
    main()
