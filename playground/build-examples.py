#!/usr/bin/env python3
"""Builds the disks the docs' Run buttons use when the examples are not being edited:
one per example and processor, docs/run/<example>-<cpu>.dsk, published with the site.

    python3 playground/build-examples.py [NAME ...]

Each is built exactly as the compile server builds an edited program (the same template
crate), from the example's file in this repository, the one the docs page shows. Run it
again after changing an example or the framework.
"""
import importlib.util
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
OUT = ROOT / "docs" / "run"

# name: (the application's name on the Mac, its source in this repository)
EXAMPLES = {
    "counter": ("Counter", "mac-toolbox-gui/examples/counter.rs"),
    "silly_balls": ("Silly Balls", "mac-toolbox-core/examples/silly_balls.rs"),
}


def main():
    spec = importlib.util.spec_from_file_location("playground_server", HERE / "server.py")
    server = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(server)
    names = sys.argv[1:] or list(EXAMPLES)
    OUT.mkdir(exist_ok=True)
    for name in names:
        title, path = EXAMPLES[name]
        source = (ROOT / path).read_text()
        for cpu in server.TARGETS:
            result = server.compile_program(source, cpu, title)
            if not result["ok"]:
                sys.exit(f"{name} ({cpu}):\n{result['log']}")
            disk = server.RUNS / result["disk"].split("/")[2] / "run.dsk"
            shutil.copyfile(disk, OUT / f"{name}-{cpu}.dsk")
            print(f"docs/run/{name}-{cpu}.dsk: {title}, {result['code_bytes']:,} bytes")


if __name__ == "__main__":
    main()
