#!/usr/bin/env python3
"""check-resources.py APP.bin [APP.bin ...]

Check the resource fork of a built application (the MacBinary file the build
writes) with Apple's own tools, on the host:

1. The fork's structure, read by this script and not by the code that wrote
   it: the header and the map agree, every resource and name lies inside the
   file, nothing overlaps, no type and ID is there twice.
2. DeRez with Apple's templates must be able to decode every resource of a
   type the mac-toolbox-rsrc macros make. When the bytes do not fit the
   template, DeRez falls back to a hex dump (`data 'WIND' ...`), and that is
   a failure here.
3. Rez compiles DeRez's text back, and every resource must come back the
   same: type, ID, attributes, name and bytes.

It prints one line for each resource and ends with status 1 if anything
failed.

Needs /usr/bin/Rez and /usr/bin/DeRez (Xcode's command line tools) and
Apple's Rez templates. Those are looked for in the Retro68 folder beside this
project; MAC_RINCLUDES names another folder.
"""

import os
import re
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
RINCLUDES = os.environ.get("MAC_RINCLUDES") or os.path.normpath(os.path.join(
    HERE, "..", "..", "Retro68", "InterfacesAndLibraries", "Interfaces",
    "RIncludes"))

# The template files, and the types that must decode with them: what the
# macros make, and what the link step adds (SIZE, cfrg).
TEMPLATES = ["Types.r", "SysTypes.r", "Icons.r", "Processes.r",
             "CodeFragments.r"]
TEMPLATED = {b"MENU", b"MBAR", b"WIND", b"DLOG", b"ALRT", b"DITL", b"STR#",
             b"STR ", b"vers", b"CNTL", b"ICON", b"ICN#", b"icl8", b"ics#",
             b"icl4", b"ics4", b"ics8", b"BNDL", b"FREF", b"SIZE", b"cfrg"}

ATTRS = [(0x40, "sysheap"), (0x20, "purgeable"), (0x10, "locked"),
         (0x08, "protected"), (0x04, "preload")]


class Bad(Exception):
    pass


def fork_of(path):
    """The resource fork in a MacBinary file."""
    blob = open(path, "rb").read()
    if len(blob) < 128 or blob[0] != 0 or blob[74] != 0 or not 1 <= blob[1] <= 63:
        raise Bad("not a MacBinary file")
    dlen, rlen = struct.unpack_from(">II", blob, 83)
    start = 128 + (dlen + 127) // 128 * 128
    if start + rlen > len(blob):
        raise Bad("the MacBinary file is cut short")
    return blob[start:start + rlen]


def read_fork(rsrc):
    """Give {(type, id): (attributes, name, data)}, checking the structure
    (Inside Macintosh: More Macintosh Toolbox, 1-121)."""
    if len(rsrc) < 256 + 30:
        raise Bad("too short for a resource fork")
    data_off, map_off, data_len, map_len = struct.unpack_from(">IIII", rsrc, 0)
    if data_off < 16 or data_off + data_len > map_off:
        raise Bad("the header's data area runs into the map")
    if map_off + map_len > len(rsrc):
        raise Bad("the map runs past the end of the fork")
    if map_off + map_len != len(rsrc):
        raise Bad("bytes after the map")
    if rsrc[map_off:map_off + 16] != rsrc[:16]:
        raise Bad("the map's copy of the header differs from the header")
    types_off, names_off = struct.unpack_from(">HH", rsrc, map_off + 24)
    if not 28 <= types_off <= names_off <= map_len:
        raise Bad("the map's type list and name list offsets are out of order")
    tlist = map_off + types_off
    count = (struct.unpack_from(">H", rsrc, tlist)[0] + 1) & 0xFFFF
    if tlist + 2 + 8 * count > map_off + names_off:
        raise Bad("the type list runs into the names")
    out = {}
    spans = []
    types = set()
    for i in range(count):
        rtype, n, refs = struct.unpack_from(">4sHH", rsrc, tlist + 2 + 8 * i)
        if rtype in types:
            raise Bad(f"type {rtype!r} is listed twice")
        types.add(rtype)
        if tlist + refs + 12 * (n + 1) > map_off + names_off:
            raise Bad(f"the reference list of {rtype!r} runs into the names")
        for j in range(n + 1):
            rid, name_off, where = struct.unpack_from(
                ">hhI", rsrc, tlist + refs + 12 * j)
            name = b""
            if name_off != -1:
                at = map_off + names_off + name_off
                if name_off < 0 or at + 1 + rsrc[at] > map_off + map_len:
                    raise Bad(f"the name of {rtype!r} {rid} is outside the map")
                name = rsrc[at + 1:at + 1 + rsrc[at]]
            off = where & 0xFFFFFF
            if off + 4 > data_len:
                raise Bad(f"{rtype!r} {rid} starts outside the data area")
            size, = struct.unpack_from(">I", rsrc, data_off + off)
            if off + 4 + size > data_len:
                raise Bad(f"{rtype!r} {rid} runs past the data area")
            if (rtype, rid) in out:
                raise Bad(f"{rtype!r} {rid} is there twice")
            spans.append((off, off + 4 + size, rtype, rid))
            out[(rtype, rid)] = (where >> 24, bytes(name), bytes(
                rsrc[data_off + off + 4:data_off + off + 4 + size]))
    spans.sort()
    for a, b in zip(spans, spans[1:]):
        if a[1] > b[0]:
            raise Bad(f"{a[2]!r} {a[3]} and {b[2]!r} {b[3]} overlap")
    return out


def run(tool, args):
    result = subprocess.run([tool, "-i", RINCLUDES] + args,
                            capture_output=True)
    return result.returncode, result.stdout, result.stderr.decode(
        "mac_roman").strip()


def check(path):
    """Print a line for each resource of the application; give the number of
    failures."""
    print(f"{path}")
    try:
        fork = fork_of(path)
        resources = read_fork(fork)
    except Bad as e:
        print(f"  FAILED: {e}")
        return 1

    failures = {}
    with tempfile.TemporaryDirectory() as tmp:
        src, text, back = (os.path.join(tmp, n) for n in ("in", "out.r", "back"))
        open(src, "wb").write(fork)
        # The Rez tools take the fork as the data fork of a file (-useDF).
        code, out, err = run("/usr/bin/DeRez", [src, "-useDF"] + TEMPLATES)
        if code != 0:
            print(f"  FAILED: DeRez: {err}")
            return 1
        includes = "".join(f'#include "{t}"\n' for t in TEMPLATES)
        open(text, "wb").write(includes.encode() + out)
        # A resource that did not fit its template: data 'WIND' (128, ...
        for m in re.finditer(rb"^data '(....)' \((-?\d+)", out, re.M):
            key = (m.group(1), int(m.group(2)))
            if key[0] in TEMPLATED:
                failures[key] = "does not fit Apple's template"
        code, _, err = run("/usr/bin/Rez", [text, "-o", back, "-useDF"])
        if code != 0:
            first = "\n    ".join(err.splitlines()[:5])
            print(f"  FAILED: Rez could not compile DeRez's text:\n    {first}")
            return 1
        try:
            again = read_fork(open(back, "rb").read())
        except Bad as e:
            print(f"  FAILED: reading Rez's output: {e}")
            return 1

    for key in sorted(set(resources) | set(again)):
        if key not in again:
            failures.setdefault(key, "lost in DeRez and Rez")
        elif key not in resources:
            failures.setdefault(key, "made up by DeRez and Rez")
        elif again[key] != resources[key]:
            a, b = resources[key], again[key]
            what = ("attributes" if a[0] != b[0] else "name" if a[1] != b[1]
                    else f"bytes ({len(a[2])} here, {len(b[2])} from Rez)")
            failures.setdefault(key, f"Rez gives different {what}")

    for key in sorted(resources):
        attrs, name, data = resources[key]
        flags = ",".join(n for bit, n in ATTRS if attrs & bit)
        how = ("FAILED: " + failures[key] if key in failures else
               "ok" if key[0] in TEMPLATED else "ok (no template: bytes only)")
        label = f'"{name.decode("mac_roman")}"' if name else ""
        print(f"  {key[0].decode('mac_roman')} {key[1]:6} {len(data):6}  "
              f"{flags:20} {label:20} {how}")
    extra = [k for k in failures if k not in resources]
    for key in extra:
        print(f"  {key[0].decode('mac_roman')} {key[1]:6}  FAILED: {failures[key]}")
    return len(failures)


def main():
    if len(sys.argv) < 2 or sys.argv[1] in ("-h", "--help"):
        print(__doc__)
        sys.exit(2)
    for tool in ("/usr/bin/Rez", "/usr/bin/DeRez"):
        if not os.path.exists(tool):
            sys.exit(f"check-resources: {tool} not found (xcode-select --install)")
    if not os.path.exists(os.path.join(RINCLUDES, "Types.r")):
        sys.exit(f"check-resources: no Rez templates in {RINCLUDES} "
                 "(set MAC_RINCLUDES)")
    failed = sum(check(path) for path in sys.argv[1:])
    if failed:
        print(f"{failed} resource(s) FAILED")
        sys.exit(1)
    print("All resources decode with Apple's templates and come back the same.")


if __name__ == "__main__":
    main()
