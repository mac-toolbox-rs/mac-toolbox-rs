#!/usr/bin/env python3
"""The compile server for the docs site's Run buttons.

    python3 playground/server.py [--port 8740]

POST /api/compile with JSON {"source": "...", "cpu": "m68k" | "ppc", "name": "Counter"}
writes the source to template/src/main.rs, builds it with this repository's toolchain
(the same cargo, rustc and linker as `just build-gui-example`), and puts the program on
a 800K HFS disk named "Run". The answer is JSON:

    {"ok": true, "log": "...", "disk": "/runs/<id>/run.dsk", "program": "Counter",
     "code_bytes": 5128, "seconds": 1.2}

or, when the build fails, {"ok": false, "log": "<rustc's messages>"}. GET /runs/<id>/run.dsk
serves the disk with CORS and byte ranges, as an emulator in another page fetches it.

Only for this computer: it binds 127.0.0.1, builds one program at a time, and runs the
compiler on whatever source it is sent (a program can read files with include_bytes!).
Hosting it for others needs a sandbox; see README.md.
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
import threading
import time
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
TEMPLATE = HERE / "template"
TARGET = HERE / "target"
RUNS = HERE / "runs"
TARGETS = {"m68k": "m68k-apple-macos", "ppc": "powerpc-apple-macos9"}
MAX_SOURCE = 256 * 1024
BUILD_TIMEOUT = 180
KEEP_RUNS = 20
DISK_KB = 800           # an 800K HFS volume: room for any example, small to fetch and to publish
ANSI = re.compile(r"\x1b\[[0-9;]*m")

build_lock = threading.Lock()


def mac_name(name):
    """A file name the Finder accepts: no colon, 1 to 31 characters. ASCII only, as
    hfsutils takes the name's bytes as they are (UTF-8 here, MacRoman on the Mac)."""
    name = "".join(c if " " <= c <= "~" and c != ":" else "-" for c in name or "")
    return name.strip()[:31] or "Program"


def hfs(home, *cmd):
    """Runs an hfsutils command. hfsutils keeps its current volume in $HOME/.hcwd."""
    done = subprocess.run(cmd, env=dict(os.environ, HOME=str(home)), capture_output=True, text=True)
    if done.returncode:
        raise RuntimeError(f"{cmd[0]}: {done.stderr.strip() or done.stdout.strip()}")
    return done.stdout


def make_disk(binfile, name, out):
    """An HFS volume "Run" with the program on it, as a raw disk image."""
    with tempfile.TemporaryDirectory(prefix="playground-hfs-") as home:
        with open(out, "wb") as f:
            f.truncate(DISK_KB * 1024)
        hfs(home, "hformat", "-l", "Run", str(out))
        hfs(home, "hcopy", "-m", str(binfile), f":{name}")
        hfs(home, "humount")


def code_bytes(binfile):
    """The data fork plus resource fork lengths from the MacBinary header."""
    head = Path(binfile).read_bytes()[:128]
    return int.from_bytes(head[83:87], "big") + int.from_bytes(head[87:91], "big")


def compile_program(source, cpu, name):
    target = TARGETS[cpu]
    name = mac_name(name)
    started = time.monotonic()
    with build_lock:
        (TEMPLATE / "src" / "main.rs").write_text(source)
        env = dict(os.environ, CARGO_TERM_COLOR="never", CARGO_TERM_VERBOSE="false",
                   CARGO_PROFILE_RELEASE_LTO="fat" if cpu == "m68k" else "off")
        cmd = ["cargo", "rustc", "--release", "--quiet", "--target", target, "--target-dir", str(TARGET),
               "--bin", "playground", "--", f"-Clink-arg=--mac-name={name}"]
        try:
            done = subprocess.run(cmd, cwd=TEMPLATE, env=env, capture_output=True, text=True,
                                  timeout=BUILD_TIMEOUT)
        except subprocess.TimeoutExpired:
            return {"ok": False, "log": f"The build took longer than {BUILD_TIMEOUT} seconds and was stopped."}
        log = ANSI.sub("", done.stderr).replace(str(TEMPLATE) + "/", "")
        if done.returncode:
            return {"ok": False, "log": log}
        binfile = TARGET / target / "release" / "playground.bin"
        run_id = uuid.uuid4().hex[:12]
        folder = RUNS / run_id
        folder.mkdir(parents=True)
        shutil.copy(binfile, folder / f"{name}.bin")
        make_disk(binfile, name, folder / "run.dsk")
    prune_runs()
    return {"ok": True, "log": log, "disk": f"/runs/{run_id}/run.dsk", "macbinary": f"/runs/{run_id}/{name}.bin",
            "program": name, "cpu": cpu, "code_bytes": code_bytes(folder / f"{name}.bin"),
            "seconds": round(time.monotonic() - started, 2)}


def prune_runs():
    if not RUNS.is_dir():
        return
    runs = sorted(RUNS.iterdir(), key=lambda p: p.stat().st_mtime, reverse=True)
    for old in runs[KEEP_RUNS:]:
        shutil.rmtree(old, ignore_errors=True)


class Handler(BaseHTTPRequestHandler):
    server_version = "mac-toolbox-playground/0.1"

    def cors(self):
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, HEAD, POST, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type, Range")
        self.send_header("Access-Control-Expose-Headers", "Content-Length, Content-Range, Accept-Ranges")
        # Chrome asks before a public page reaches a server on this computer.
        self.send_header("Access-Control-Allow-Private-Network", "true")
        # Lets a cross-origin-isolated page (the emulators need SharedArrayBuffer) load it.
        self.send_header("Cross-Origin-Resource-Policy", "cross-origin")

    def send_json(self, status, body):
        data = json.dumps(body).encode()
        self.send_response(status)
        self.cors()
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_OPTIONS(self):
        self.send_response(204)
        self.cors()
        self.end_headers()

    def do_POST(self):
        if self.path != "/api/compile":
            return self.send_json(404, {"error": "not found"})
        length = int(self.headers.get("Content-Length") or 0)
        if length > MAX_SOURCE:
            return self.send_json(413, {"error": "source too large"})
        try:
            req = json.loads(self.rfile.read(length))
            source, cpu = req["source"], req.get("cpu", "m68k")
        except (ValueError, KeyError, TypeError):
            return self.send_json(400, {"error": "expected JSON {source, cpu, name}"})
        if cpu not in TARGETS or not isinstance(source, str):
            return self.send_json(400, {"error": "cpu is m68k or ppc"})
        try:
            self.send_json(200, compile_program(source, cpu, req.get("name")))
        except Exception as error:          # a broken toolchain, hfsutils missing: say so
            self.send_json(500, {"ok": False, "log": f"compile server: {error}"})

    def do_HEAD(self):
        self.do_GET(head=True)

    def do_GET(self, head=False):
        path = self.path.split("?")[0]
        if path == "/api/health":
            return self.send_json(200, {"ok": True, "targets": sorted(TARGETS)})
        m = re.fullmatch(r"/runs/([0-9a-f]{12})/([^/]+)", path)
        if m:
            from urllib.parse import unquote
            file = RUNS / m.group(1) / unquote(m.group(2))
            if file.is_file() and file.parent.parent == RUNS:
                return self.send_file_bytes(file.read_bytes(), "application/octet-stream", head)
        self.send_json(404, {"error": "not found"})

    def send_file_bytes(self, data, kind, head):
        size = len(data)
        rng = re.fullmatch(r"bytes=(\d*)-(\d*)", self.headers.get("Range") or "")
        if rng and size:
            first = int(rng.group(1)) if rng.group(1) else max(0, size - int(rng.group(2)))
            last = int(rng.group(2)) if rng.group(1) and rng.group(2) else size - 1
            last = min(last, size - 1)
            if first > last:
                self.send_response(416)
                self.cors()
                self.send_header("Content-Range", f"bytes */{size}")
                self.end_headers()
                return
            self.send_response(206)
            self.send_header("Content-Range", f"bytes {first}-{last}/{size}")
            data = data[first:last + 1]
        else:
            self.send_response(200)
        self.cors()
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        if not head:
            self.wfile.write(data)

    def log_message(self, fmt, *args):
        print(f"{self.address_string()} {fmt % args}", flush=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--port", type=int, default=8740)
    a = ap.parse_args()
    for tool in ("cargo", "hformat", "hcopy"):
        if not shutil.which(tool):
            raise SystemExit(f"server.py: {tool} is not on PATH (hfsutils: brew install hfsutils)")
    RUNS.mkdir(exist_ok=True)
    print(f"compile server on http://127.0.0.1:{a.port}/ (template {TEMPLATE})", flush=True)
    ThreadingHTTPServer(("127.0.0.1", a.port), Handler).serve_forever()


if __name__ == "__main__":
    main()
