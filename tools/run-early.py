#!/usr/bin/env python3
"""run-early.py: run one program on an emulated Macintosh 128K, 512K or 512Ke and collect what it did.

    run-early.py --machine 128k --system 1.1 --app probe.bin --result "Probe Result" --out runs/p-128k

What it does, with no mouse or keyboard:
  1. copies the system disk of the library to OUT/boot.img (the library is only read);
  2. puts the program on the copy (MFS: tools/mfs.py; HFS, the 800K disks of System 3.x: hfsutils,
     in the System Folder) and names it as the disk's startup program in the boot blocks
     (bbHelloName, what the Finder's "Set Startup" writes): the ROM's boot code launches it in
     place of the Finder, and the Finder starts when it returns;
  3. boots the machine in Snow (through snow-harness's Python package: SNOW_HARNESS_LIB names
     the folder that holds `snow_harness/`, else tools/lib, else an installed module),
     saving a screenshot whenever the picture changes;
  4. stops when the program has returned (the low-memory name of the current application,
     CurApName, changes from the program's name to the Finder's) or --marker is in guest RAM,
     plus --settle; or after --mcycles;
     a system error box (low-memory DSErrCode not 0 after the program started) also ends it;
  5. exports the disk with the guest's writes (OUT/disk-after.moof and .img) and extracts
     each --result file (OUT/result/NAME, the data fork; NAME.rsrc when it has one).

--app is a MacBinary file (what the linker writes as NAME.bin). Without --app the machine
only boots to the Finder. Exit status: 0 when every --result file was read back (or none was
asked for), 1 when one is missing, 3 when the machine showed a system error, 2 for an
infrastructure error. OUT/status.json has the same facts.
"""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

sys.dont_write_bytecode = True
TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
sys.path.insert(0, str(TOOLS / "lib"))
# SNOW_HARNESS_LIB: the folder of the harness package to use. The serial test's loop-back
# needs a Snow with the SCC's local loop-back (WR14 bit 4, Snow a5040e3d); snow-harness's
# pinned Snow (e08f0995) lacks it.
for name in ("SNOW_HARNESS_LIB", "EARLY_SNOW_LIB"):
    if os.environ.get(name):
        sys.path.insert(0, os.environ[name])
import mfs  # noqa: E402

LIBRARY = Path(os.environ.get("CLASSIC_MAC_LIBRARY", "/Users/kirk/repos/classic-mac"))
MACHINES = {
    "128k": ("mac128k", "roms/68k/64k/macintosh-128k/1984-01_28ba61ce_macintosh-128k.rom", 131072),
    "512k": ("mac512k", "roms/68k/64k/macintosh-512k/1984-10_28ba4e50_macintosh-512k.rom", 524288),
    "512ke": ("mac512ke", "roms/68k/128k/macintosh-plus/1986-03_4d1f8172_macplus-v3.rom", 524288),
    "plus1mb": ("plus", "roms/68k/128k/macintosh-plus/1986-03_4d1f8172_macplus-v3.rom", 1048576),
}
SYSTEMS = {
    "1.1": "disks/system-software/system-1.1_finder-1.1g_apr-1984_400k-mfs/system-disk.img",
    "2.0": "disks/system-software/system-2.0_finder-4.1_apr-1985_400k-mfs/system-disk.img",
    "3.2": "disks/system-software/system-3.2_finder-5.3_jun-1986-512ke_800k/system-tools-512ke-v1.0.img",
    "3.0": "disks/system-software/system-3.0_finder-5.1_jan-1986-mac-plus_800k/system-tools.img",
}
# What works: the 64K ROM reads only MFS 400K disks; the 128K ROM reads both.
ALLOWED = {"128k": ("1.1", "2.0"), "512k": ("1.1", "2.0"), "512ke": ("1.1", "2.0", "3.2", "3.0"),
           "plus1mb": ("1.1", "2.0", "3.2", "3.0")}
# Files a test run does not need, removed from an MFS system disk (in this order) to make room.
TRIM = ["Fonts", "Font Mover", "Font/DA Mover", "Imagewriter", "ImageWriter", "Disk Copy",
        "128K Disk Copy", "MiniFinder", "Scrapbook File", "Note Pad File"]
HEADROOM = 16 * 1024            # bytes left free for the program's own files


class Infra(Exception):
    pass


def log(text):
    print(f"[run-early] {text}", flush=True)


def is_hfs(image):
    return image[1024:1026] == b"BD"


def hfs(home, *command, check=True):
    """Runs one hfsutils command with a private HOME (its .hcwd goes there)."""
    env = dict(os.environ, HOME=str(home))
    done = subprocess.run(command, env=env, capture_output=True)
    if check and done.returncode:
        raise Infra(f"{' '.join(map(str, command))}: {done.stderr.decode(errors='replace').strip()}")
    return done


def prepare_disk(args, out):
    base = Path(args.disk) if args.disk else LIBRARY / SYSTEMS[args.system]
    boot = out / "boot.img"
    shutil.copyfile(base, boot)
    boot.chmod(0o644)
    image = boot.read_bytes()
    kind = "hfs" if is_hfs(image) else "mfs"
    if not args.app:
        if kind == "mfs" and args.remove:
            volume = mfs.Volume.load(boot)
            for name in args.remove:
                volume.remove(name)
            volume.save(boot)
            log(f"MFS disk {volume.name!r}: removed {args.remove}")
        return boot, kind, None
    app = mfs.File.from_macbinary(Path(args.app).read_bytes(), args.name)
    if len(app.name.encode("mac_roman")) > 15:
        raise Infra(f"the program's name {app.name!r} is longer than the 15 characters of a boot-block name: "
                    "pass --name")
    if kind == "mfs":
        volume = mfs.Volume.load(boot)
        need = sum(-(-len(f) // volume.alloc_size) * volume.alloc_size for f in (app.data, app.rsrc)) + HEADROOM
        removed = []
        for name in (args.remove or []) + ([] if args.no_trim else TRIM):
            explicit = name in (args.remove or [])
            if (explicit or volume.free_bytes() < need) and volume.find(name):
                volume.remove(name)
                removed.append(name)
        if volume.find(app.name):
            volume.remove(app.name)
        for name in args.result or []:
            if volume.find(name):
                volume.remove(name)
        volume.add(app)
        names = {"startup": app.name}
        if args.launch == "shell":
            names["shell"] = app.name
        volume.set_boot_names(**names)
        volume.save(boot)
        log(f"MFS disk {volume.name!r}: added {app.name!r} ({len(app.data)}+{len(app.rsrc)} bytes), "
            f"removed {removed or 'nothing'}, {volume.free_bytes()} bytes free; startup program set")
    else:
        home = out / "home"
        home.mkdir(exist_ok=True)
        hfs(home, "hmount", boot)
        try:
            folder = args.hfs_folder
            listing = hfs(home, "hls", "-1", folder).stdout.decode("mac_roman", "replace").splitlines()
            for name in [app.name] + (args.result or []):
                if name in listing:
                    hfs(home, "hdel", f"{folder}{name}")
            temp = out / (app.name.replace("/", "_") + ".bin")
            temp.write_bytes(app.to_macbinary())
            hfs(home, "hcopy", "-m", temp, folder)
            temp.unlink()
        finally:
            hfs(home, "humount", check=False)
        blob = bytearray(boot.read_bytes())
        for key in ["startup"] + (["shell"] if args.launch == "shell" else []):
            raw = app.name.encode("mac_roman")
            at = mfs.BOOT_NAMES[key]
            blob[at:at + 16] = bytes([len(raw)]) + raw + bytes(15 - len(raw))
        boot.write_bytes(blob)
        log(f"HFS disk: copied {app.name!r} to {folder!r}; startup program set")
    return boot, kind, app


def collect(args, out, moof, kind, label="disk-after"):
    """Decodes the exported disk and extracts the result files. Returns {name: bytes or None}."""
    (out / f"{label}.moof").write_bytes(moof)
    image, _ = mfs.load_image(out / f"{label}.moof")
    raw = out / f"{label}.img"
    raw.write_bytes(image)
    found = {}
    results = out / "result"
    if args.result:
        results.mkdir(exist_ok=True)
    if is_hfs(image):
        home = out / "home"
        home.mkdir(exist_ok=True)
        hfs(home, "hmount", raw)
        try:
            for name in args.result or []:
                found[name] = None
                for folder in (args.hfs_folder, ":"):
                    target = results / name
                    done = hfs(home, "hcopy", "-r", f"{folder}{name}", target, check=False)
                    if done.returncode == 0:
                        found[name] = target.read_bytes()
                        break
            (out / f"{label}.txt").write_bytes(hfs(home, "hls", "-lR", ":", check=False).stdout)
        finally:
            hfs(home, "humount", check=False)
    else:
        volume = mfs.Volume(image)
        (out / f"{label}.txt").write_text(mfs.describe(volume) + "\n")
        for name in args.result or []:
            f = volume.find(name)
            found[name] = None if f is None else f.data
            if f is not None:
                (results / name).write_bytes(f.data)
                if f.rsrc:
                    (results / (name + ".rsrc")).write_bytes(f.rsrc)
    return found


def perform(sh, mac, step, out):
    """One --do step. Returns the M cycles it ran by itself (wait)."""
    kind, _, rest = step.partition(",")
    log(f"input: {step}")
    if kind in ("click", "dclick", "drag"):
        numbers = [int(n) for n in rest.split(",")]
        if kind == "drag":
            mac.drag(*numbers)
        else:
            mac.click(*numbers)
            if kind == "dclick":
                mac.run(sh.million_cycles(1))
                mac.click(*numbers)
    elif kind == "key":
        *modifiers, name = rest.split("+")
        table = {"cmd": sh.Modifier.COMMAND, "shift": sh.Modifier.SHIFT, "option": sh.Modifier.OPTION}
        mac.key(sh.Key(name), modifiers=tuple(table[m] for m in modifiers))
    elif kind == "type":
        mac.type_text(rest)
    elif kind == "wait":
        mac.run(sh.million_cycles(int(rest)))
        return int(rest)
    elif kind == "shot":
        mac.screenshot(out / f"shot-{rest}.png")
    else:
        raise Infra(f"unknown --do step {step!r}")
    return 0


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--machine", required=True, choices=sorted(MACHINES))
    p.add_argument("--system", default=None, choices=sorted(SYSTEMS), help="system disk of the library")
    p.add_argument("--disk", help="another boot disk image (raw), in place of --system")
    p.add_argument("--app", help="the program, a MacBinary file")
    p.add_argument("--name", help="the program's name on the disk (15 characters at most)")
    p.add_argument("--launch", choices=("startup", "shell"), default="startup",
                   help="startup: boot blocks' startup program, the Finder runs after it (default); "
                        "shell: also the shell, so the program is started again each time it returns")
    p.add_argument("--result", action="append", help="a file the program writes; read back after the run")
    p.add_argument("--marker", help="text in guest RAM that also ends the run (not a literal of the program: its code is in RAM)")
    p.add_argument("--settle", type=int, default=40, metavar="N", help="M cycles to run after the marker (40)")
    p.add_argument("--mcycles", type=int, default=600, metavar="N",
                   help="run for N million guest cycles at most (default 600; about 7.8 M a guest second)")
    p.add_argument("--poll", type=int, default=10, metavar="N", help="look every N million cycles (10)")
    p.add_argument("--do", action="append", default=[], metavar="STEP",
                   help="input for the program, in order, once it is running: click,X,Y  dclick,X,Y  "
                        "drag,X1,Y1,X2,Y2  key,NAME or key,cmd+NAME  type,TEXT  wait,MCYCLES  shot,NAME")
    p.add_argument("--do-after", type=int, default=40, metavar="N",
                   help="M cycles from the program's start to the first --do step (40)")
    p.add_argument("--traps", type=int, default=0, metavar="N",
                   help="record A-line traps from the program's start and, at a system error, write the "
                        "last N to OUT/last-traps.txt (use a small --poll, such as 2, to stop close to it)")
    p.add_argument("--disk2", help="a second disk image for the external drive (raw MFS or HFS)")
    p.add_argument("--result-disk", type=int, choices=(1, 2), default=1, help="where the result files are")
    p.add_argument("--remove", action="append", help="a file to remove from the MFS boot disk copy")
    p.add_argument("--no-trim", action="store_true", help="do not remove bundled files to make room")
    p.add_argument("--hfs-folder", default=":System Folder:", help="where the program goes on an HFS disk")
    p.add_argument("--out", required=True, type=Path, help="run folder (created)")
    args = p.parse_args()

    if not args.disk:
        args.system = args.system or ALLOWED[args.machine][0]
        if args.system not in ALLOWED[args.machine]:
            sys.exit(f"run-early.py: the {args.machine} cannot start from the System {args.system} disk "
                     f"(the 64K ROM reads only 400K MFS disks); use one of {ALLOWED[args.machine]}")
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    for old in list(out.glob("shot-*.png")) + list(out.glob("disk-after*")) + list(out.glob("disk2-after*")):
        old.unlink()
    shutil.rmtree(out / "result", ignore_errors=True)
    os.environ["HOME"] = str(out / "home")          # nothing of the run touches the user's home
    (out / "home").mkdir(exist_ok=True)
    model, rom, ram = MACHINES[args.machine]
    status = {"machine": args.machine, "system": args.system or args.disk, "app": args.app, "results": {}}
    try:
        boot, kind, app = prepare_disk(args, out)
        import snow_harness as sh
        started = time.monotonic()
        with sh.Session.create(model=sh.Model(model), rom=LIBRARY / rom, ram_bytes=ram,
                               mouse_mode=sh.MouseMode.ASSISTED_ABSOLUTE) as mac:
            mac.insert_floppy(sh.FloppyDrive.DRIVE0, boot.read_bytes(), seed=1)
            if args.disk2:
                mac.insert_floppy(sh.FloppyDrive.DRIVE1, Path(args.disk2).read_bytes(), seed=2)
            marker = args.marker.encode("mac_roman") if args.marker else None
            done, last, seen_at, shots, started_at = 0, None, None, [], 0
            steps = list(args.do)
            while done < args.mcycles:
                mac.run(sh.million_cycles(args.poll))
                done += args.poll
                screen = mac.screenshot()
                if screen.rgba_sha256 != last:
                    last = screen.rgba_sha256
                    path = out / f"shot-{done:05d}.png"
                    path.write_bytes(screen.png)
                    shots.append(path.name)
                if marker and seen_at is None and mac.search(marker, 0, ram):
                    seen_at = done
                    log(f"marker in guest RAM after {done}M cycles")
                # DSErrCode ($AF0): the number of the system error ("bomb") box, 0 when there is none.
                error_code = int.from_bytes(mac.read_memory(0xAF0, 2), "big", signed=True)
                if started_at and error_code not in (0, 40) and "system_error" not in status:   # 40: the Welcome box
                    registers = mac.snapshot().registers
                    status["system_error"] = {"id": error_code, "at": done, "pc": f"${registers.pc:x}"}
                    log(f"SYSTEM ERROR ID={error_code:02d} after {done}M cycles (pc ${registers.pc:x})")
                    if args.traps:
                        page = mac.history(traps=True, limit=args.traps)
                        (out / "last-traps.txt").write_text("".join(
                            f"{r.event.cycle:>12} pc ${r.event.pc:06x} ${r.event.opcode:04x} {r.event.name or '?'}\n"
                            for r in page.entries))
                        log(f"the last {len(page.entries)} traps before it: {out / 'last-traps.txt'}")
                    if seen_at is None:
                        seen_at = done
                # CurApName ($910): the program's name while it runs, the Finder's after it returned.
                current = mac.read_memory(0x910, 32)
                current = current[1:1 + min(current[0], 31)]
                if app is not None and not started_at and current == app.name.encode("mac_roman"):
                    started_at = done
                    if args.traps:
                        mac.configure_history(instructions=False, traps=True)
                    log(f"{app.name!r} is running after {done}M cycles")
                if started_at and steps and done >= started_at + args.do_after and "system_error" not in status:
                    done += perform(sh, mac, steps.pop(0), out)
                if started_at and seen_at is None and current != app.name.encode("mac_roman"):
                    seen_at = done
                    log(f"{app.name!r} returned after {done}M cycles (now running: {current.decode('mac_roman')!r})")
                if seen_at is not None and done >= seen_at + args.settle:
                    break
            status.update(mcycles=done, started_at=started_at or None, finished_at=seen_at, shots=shots,
                          host_seconds=round(time.monotonic() - started, 1))
            moof = mac.export_floppy(sh.FloppyDrive.DRIVE0)
            moof2 = mac.export_floppy(sh.FloppyDrive.DRIVE1) if args.disk2 else None
        found = collect(args if args.result_disk == 1 else argparse.Namespace(**{**vars(args), "result": None}),
                        out, moof, kind)
        if moof2 is not None:
            found2 = collect(args if args.result_disk == 2 else
                             argparse.Namespace(**{**vars(args), "result": None}), out, moof2, kind, "disk2-after")
            found = found2 if args.result_disk == 2 else found
        for name, data in found.items():
            status["results"][name] = None if data is None else {
                "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
            log(f"result {name!r}: " + ("MISSING" if data is None else f"{len(data)} bytes -> {out / 'result' / name}"))
        log(f"ran {done}M cycles in {status['host_seconds']} s; {len(shots)} distinct screens, last "
            f"{out / shots[-1] if shots else '-'}")
    except (Infra, mfs.MfsError) as error:
        status["error"] = str(error)
        (out / "status.json").write_text(json.dumps(status, indent=1) + "\n")
        print(f"run-early.py: {error}", file=sys.stderr)
        sys.exit(2)
    (out / "status.json").write_text(json.dumps(status, indent=1) + "\n")
    if "system_error" in status:
        sys.exit(3)
    sys.exit(1 if any(v is None for v in status["results"].values()) else 0)


if __name__ == "__main__":
    main()
