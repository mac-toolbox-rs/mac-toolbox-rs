#!/usr/bin/env python3
"""Refreshes the website's copies of the examples its Run buttons use (the website is
the repository mac-toolbox-rs.github.io, by default the sibling folder of this one):

- examples/<example>.rs, the source the "Try it" page shows, copied from this repository;
- docs/run/<example>-<cpu>.dsk, one disk per example and processor with the program built
  exactly as the compile server builds an edited one (the same template crate).

    python3 playground/build-examples.py [--site ../mac-toolbox-rs.github.io] [NAME ...]

Run it after changing an example or the framework, then commit the website.
"""
import argparse
import importlib.util
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent

# name: (the application's name on the Mac, its source in this repository)
EXAMPLES = {
    "counter": ("Counter", "mac-toolbox-gui/examples/counter.rs"),
    "silly_balls": ("Silly Balls", "mac-toolbox-core/examples/silly_balls.rs"),
}


def main():
    spec = importlib.util.spec_from_file_location("playground_server", HERE / "server.py")
    server = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(server)
    ap = argparse.ArgumentParser()
    ap.add_argument("--site", type=Path, default=ROOT.parent / "mac-toolbox-rs.github.io")
    ap.add_argument("names", nargs="*", metavar="NAME", help=f"one of: {', '.join(EXAMPLES)} (default: all)")
    args = ap.parse_args()
    if unknown := [n for n in args.names if n not in EXAMPLES]:
        ap.error(f"no example {', '.join(unknown)}")
    if not (args.site / "mkdocs.yml").is_file():
        sys.exit(f"{args.site}: not the website's repository (no mkdocs.yml)")
    out = args.site / "docs" / "run"
    out.mkdir(exist_ok=True)
    (args.site / "examples").mkdir(exist_ok=True)
    for name in args.names or list(EXAMPLES):
        title, path = EXAMPLES[name]
        source = (ROOT / path).read_text()
        (args.site / "examples" / f"{name}.rs").write_text(source)
        for cpu in server.TARGETS:
            result = server.compile_program(source, cpu, title)
            if not result["ok"]:
                sys.exit(f"{name} ({cpu}):\n{result['log']}")
            disk = server.RUNS / result["disk"].split("/")[2] / "run.dsk"
            shutil.copyfile(disk, out / f"{name}-{cpu}.dsk")
            print(f"docs/run/{name}-{cpu}.dsk: {title}, {result['code_bytes']:,} bytes")


if __name__ == "__main__":
    main()
