#!/usr/bin/env python3
"""Runs the early_* test programs on the early Macs, N times each, two emulators at a time.

    early-matrix.py --apps DIR --out DIR [--runs 3] [--programs hello,files] [--machines 128k-1.1,512ke-3.2]

Each run is one run-early.py call (a fresh copy of the system disk, the program as the
startup program, input steps where the program needs them). A run passes when the
program returned, no system error box appeared, and its result file, read back from
the disk image, ends with "RESULT n/n PASS". The summary goes to
OUT/summary.json and summary.md; each run's folder is OUT/PROGRAM/MACHINE/run-K. APPS
holds the linker's MacBinary files (early_hello.bin, ...; by default
target/m68k-unknown-macosclassic/release/examples). The serial program's loop-back needs
SNOW_HARNESS_LIB (see run-early.py).
"""
import argparse
import concurrent.futures
import json
import os
import re
import subprocess
import sys
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
APPS = TOOLS.parent / "target/m68k-unknown-macosclassic/release/examples"
OUT = Path("early-runs")

# Clicks: one anywhere to say someone is there (then the program's own steps).
PRESENT = ["click,100,100", "wait,10"]
PROGRAMS = {
    "hello": ("early_hello.bin", "Early Hello", "Hello Result",
              PRESENT + ["click,300,200", "type,ab", "key,cmd+q"]),
    "memory": ("early_memory.bin", "Early Memory", "Memory Result", []),
    # Standard File's Cancel buttons: MFS layout (Systems 1 and 2), then HFS (System 3).
    "files": ("early_files.bin", "Early Files", "Files Result",
              {"mfs": PRESENT + ["shot,sf-open", "click,273,148", "wait,5", "shot,sf-save", "click,231,132"],
               "hfs": PRESENT + ["shot,sf-open", "click,377,221", "wait,5", "shot,sf-save", "click,334,216"]}),
    "resources": ("early_resources.bin", "Early Resources", "Resources Result", []),
    "toolbox": ("early_toolbox.bin", "Early Toolbox", "Toolbox Result", ["wait,40", "shot,alert", "key,return"]),
    "serial": ("early_serial.bin", "Early Serial", "Serial Result", []),
}
MACHINES = {
    "128k-1.1": ("128k", "1.1"),
    "128k-2.0": ("128k", "2.0"),
    "512k-1.1": ("512k", "1.1"),
    "512k-2.0": ("512k", "2.0"),
    "512ke-1.1": ("512ke", "1.1"),
    "512ke-2.0": ("512ke", "2.0"),
    "512ke-3.2": ("512ke", "3.2"),
    "plus1mb-3.0": ("plus1mb", "3.0"),
}


def run_one(label, program, machine, k):
    app, name, result, steps = PROGRAMS[program]
    model, system = MACHINES[machine]
    out = OUT / program / machine / f"run-{k}"
    if out.exists():
        subprocess.run(["rm", "-rf", str(out)], check=True)
    command = [sys.executable, "-B", str(TOOLS / "run-early.py"), "--machine", model, "--system", system,
               "--app", str(APPS / app), "--name", name, "--result", result, "--poll", "5", "--traps", "200",
               "--out", str(out)]
    if system == "2.0":
        command += ["--remove", "MiniFinder"]
    if isinstance(steps, dict):
        steps = steps["hfs" if system.startswith("3") else "mfs"]
    for step in steps:
        command += ["--do", step]
    proc = subprocess.run(command, capture_output=True, text=True, timeout=600)
    out.mkdir(parents=True, exist_ok=True)
    (out / "runner.log").write_text(proc.stdout + proc.stderr)
    text = ""
    path = out / "result" / result
    if path.exists():
        text = path.read_bytes().decode("mac_roman").replace("\r", "\n")
    m = re.search(r"RESULT (\d+)/(\d+) (PASS|FAIL)", text)
    ok = proc.returncode == 0 and m is not None and m.group(3) == "PASS"
    fails = [line for line in text.splitlines() if line.startswith("FAIL")]
    skips = [line for line in text.splitlines() if line.startswith("SKIP")]
    return {"program": program, "machine": machine, "run": k, "rc": proc.returncode, "ok": ok,
            "result": m.group(0) if m else None, "fails": fails, "skips": skips,
            "peak": (lambda p: p.groups() if p else None)(re.search(r"heap peak (\d+) bytes; free now (\d+)", text)),
            "out": str(out)}


def main():
    global APPS, OUT
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--programs", default=",".join(PROGRAMS))
    parser.add_argument("--machines", default=",".join(MACHINES))
    parser.add_argument("--apps", type=Path, default=APPS)
    parser.add_argument("--out", type=Path, default=OUT)
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    APPS, OUT = args.apps.resolve(), args.out.resolve()
    jobs = [(None, p, m, k) for p in args.programs.split(",") for m in args.machines.split(",")
            for k in range(1, args.runs + 1)]
    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=min(args.jobs, 2)) as pool:
        for r in pool.map(lambda j: run_one(*j), jobs):
            results.append(r)
            print(f"{r['program']:10} {r['machine']:12} run {r['run']}: {'PASS' if r['ok'] else 'FAIL'} "
                  f"rc={r['rc']} {r['result']} {' | '.join(r['fails'])}", flush=True)
    folder = OUT
    folder.mkdir(parents=True, exist_ok=True)
    old = []
    summary = folder / "summary.json"
    if summary.exists():
        old = [r for r in json.loads(summary.read_text())
               if (r["program"], r["machine"], r["run"]) not in {(x["program"], x["machine"], x["run"]) for x in results}]
    allr = old + results
    summary.write_text(json.dumps(allr, indent=1))
    programs = list(dict.fromkeys(r["program"] for r in allr))
    machines = [m for m in MACHINES if any(r["machine"] == m for r in allr)]
    lines = ["| program | " + " | ".join(machines) + " |", "|---|" + "---|" * len(machines)]
    for p in programs:
        cells = []
        for m in machines:
            rs = [r for r in allr if r["program"] == p and r["machine"] == m]
            cells.append(f"{sum(r['ok'] for r in rs)}/{len(rs)}" if rs else "-")
        lines.append(f"| {p} | " + " | ".join(cells) + " |")
    (folder / "summary.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
