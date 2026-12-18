#!/usr/bin/env python3
"""mfs.py: read and write Macintosh File System (MFS) disk images on the host.

MFS is the flat file system of the Macintosh 128K and 512K (64K ROM); a 400 KiB
single-sided disk is the only kind those machines mount. This tool works on raw
images (409600 bytes for a 400K disk), and reads Disk Copy 4.2 and MOOF images
(MOOF is what Snow exports, with the guest's writes).

    mfs.py ls IMAGE                      list the volume, its free space and boot-block names
    mfs.py add IMAGE --macbinary FILE [--name NAME]
    mfs.py add IMAGE --name NAME [--data FILE] [--rsrc FILE] [--type TYPE] [--creator CREA] [--flags 0xNNNN]
    mfs.py rm IMAGE NAME...
    mfs.py get IMAGE NAME [--data OUT] [--rsrc OUT] [--macbinary OUT]
    mfs.py boot IMAGE [--startup NAME] [--shell NAME] [--system NAME]
    mfs.py new IMAGE --volume NAME [--boot-from IMAGE2]
    mfs.py convert IN OUT                any readable image (MOOF, Disk Copy) to a raw image
    mfs.py selftest                      round-trip test on a new volume

As a module: Volume.load(path), .files(), .read(name), .add(...), .remove(name),
.boot_names(), .set_boot_names(...), .save(path).

The on-disk layout is the one of Inside Macintosh volume II ("File Manager",
"Data Organization on Volumes") and volume IV for the boot blocks.
"""
import argparse
import os
import struct
import sys
import time
from pathlib import Path

MAC_EPOCH = 2082844800          # seconds from 1904-01-01 to 1970-01-01
SIGNATURE = 0xD2D7
ENTRY_FIXED = 51                # bytes of a directory entry before the name's characters

# Boot block header (blocks 0 and 1): offset of each 16-byte Pascal string.
BOOT_NAMES = {"system": 10, "shell": 26, "debugger1": 42, "debugger2": 58,
              "screen": 74, "startup": 90, "scrap": 106}


class MfsError(Exception):
    pass


def mac_now():
    return int(time.time()) + MAC_EPOCH


def crc16(data):
    crc = 0
    for byte in data:
        crc ^= byte << 8
        for _ in range(8):
            crc = ((crc << 1) ^ 0x1021) & 0xFFFF if crc & 0x8000 else (crc << 1) & 0xFFFF
    return crc


class File:
    """One file: name, both forks and the 16 bytes of Finder information."""

    def __init__(self, name, data=b"", rsrc=b"", finder=None, created=None, modified=None,
                 flags=0, number=0, version=0):
        self.name, self.data, self.rsrc = name, bytes(data), bytes(rsrc)
        self.finder = bytes(finder) if finder is not None else bytes(16)
        self.created = mac_now() if created is None else created
        self.modified = mac_now() if modified is None else modified
        self.flags, self.number, self.version = flags, number, version

    @property
    def type(self):
        return self.finder[0:4]

    @property
    def creator(self):
        return self.finder[4:8]

    @property
    def finder_flags(self):
        return struct.unpack(">H", self.finder[8:10])[0]

    @classmethod
    def from_macbinary(cls, blob, name=None):
        if len(blob) < 128 or blob[0] != 0 or blob[74] != 0 or not 1 <= blob[1] <= 63:
            raise MfsError("not a MacBinary file")
        length = blob[1]
        data_len, rsrc_len, created, modified = struct.unpack(">IIII", blob[83:99])
        # Finder info: type, creator, flags (high byte at 73, low byte at 101), location, folder.
        # The location and the "inited" flag are dropped so that the Finder places the icon itself.
        flags = ((blob[73] << 8) | blob[101]) & ~0x0100
        finder = blob[65:73] + struct.pack(">H", flags) + bytes(6)
        data_at = 128
        rsrc_at = data_at + ((data_len + 127) & ~127)
        if rsrc_at + rsrc_len > len(blob):
            raise MfsError("the MacBinary file is shorter than its header says")
        return cls(name or blob[2:2 + length].decode("mac_roman"), blob[data_at:data_at + data_len],
                   blob[rsrc_at:rsrc_at + rsrc_len], finder, created or None, modified or None)

    def to_macbinary(self):
        name = self.name.encode("mac_roman")
        head = bytearray(128)
        head[1] = len(name)
        head[2:2 + len(name)] = name
        head[65:73] = self.finder[0:8]
        head[73] = self.finder[8]
        head[75:81] = self.finder[10:16]
        head[83:99] = struct.pack(">IIII", len(self.data), len(self.rsrc), self.created, self.modified)
        head[101] = self.finder[9]
        head[122], head[123] = 129, 129
        head[124:126] = struct.pack(">H", crc16(head[:124]))
        pad = lambda fork: fork + bytes(-len(fork) % 128)
        return bytes(head) + pad(self.data) + pad(self.rsrc)


def _macdisk():
    """The MOOF floppy reader: `macdisk.py` of toolchain-macos9's std tests (only read),
    found as tools/lib/macdisk_ref.py (a copy), MACDISK_PY, or in the sibling project
    (CLASSIC_MAC_PROJECTS, else this repository's parent folder)."""
    import importlib.util
    here = Path(__file__).resolve().parent
    projects = Path(os.environ.get("CLASSIC_MAC_PROJECTS", here.parent.parent))
    for candidate in (here / "lib" / "macdisk_ref.py", os.environ.get("MACDISK_PY"),
                      projects / "toolchain-macos9/test-programs/rust-std/macdisk.py"):
        if candidate and Path(candidate).is_file():
            sys.dont_write_bytecode = True      # never write a cache next to the source
            spec = importlib.util.spec_from_file_location("macdisk_ref", candidate)
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            return module
    raise SystemExit("mfs.py: reading a MOOF image needs macdisk.py (set MACDISK_PY)")


def load_image(path):
    """The logical sectors of an image file as one bytes object, and the format it was in."""
    blob = Path(path).read_bytes()
    if blob[:4] == b"MOOF":
        sectors = _macdisk().floppy_sectors(blob)
        bad = [i for i, s in enumerate(sectors) if s is None]
        if bad:
            print(f"mfs.py: warning: {len(bad)} unreadable sectors in {path} (first {bad[0]}), read as zeros",
                  file=sys.stderr)
        return b"".join(s if s is not None else bytes(512) for s in sectors), "moof"
    if len(blob) > 84 and blob[82:84] == b"\x01\x00" and blob[0] < 64:
        size = struct.unpack(">I", blob[64:68])[0]
        if 84 + size <= len(blob):
            return blob[84:84 + size], "diskcopy"
    if len(blob) % 512:
        raise MfsError(f"{path}: not a raw disk image (its size is not a multiple of 512)")
    return blob, "raw"


class Volume:
    def __init__(self, image, source="raw"):
        self.image = bytearray(image)
        self.source = source
        mdb = self.image[1024:1088]
        if struct.unpack(">H", mdb[0:2])[0] != SIGNATURE:
            raise MfsError("not an MFS volume (no $D2D7 signature in block 2; an HFS volume has $4244)")
        (self.created, self.backup, self.attributes, self.file_count, self.dir_start, self.dir_blocks,
         self.alloc_count, self.alloc_size, self.clump, self.alloc_start, self.next_number,
         self.free_blocks) = struct.unpack(">IIHHHHHIIHIH", mdb[2:36])
        self.name = bytes(mdb[37:37 + mdb[36]]).decode("mac_roman")
        map_bytes = self.image[1024 + 64:self.dir_start * 512]
        self.map = [self._map_get(map_bytes, i) for i in range(self.alloc_count)]   # entry i is block i + 2
        self._files = self._read_directory()

    @classmethod
    def load(cls, path):
        return cls(*load_image(path))

    @staticmethod
    def _map_get(map_bytes, i):
        pair = int.from_bytes(map_bytes[i * 3 // 2:i * 3 // 2 + 2], "big")
        return pair >> 4 if i % 2 == 0 else pair & 0xFFF

    def _chain(self, start):
        chain, n = [], start
        while n >= 2:
            if n - 2 >= self.alloc_count or len(chain) > self.alloc_count:
                raise MfsError(f"bad allocation chain at block {n}")
            chain.append(n)
            nxt = self.map[n - 2]
            n = 0 if nxt == 1 else nxt
        return chain

    def _block_at(self, n):
        return self.alloc_start * 512 + (n - 2) * self.alloc_size

    def _read_fork(self, start, length):
        if not start or not length:
            return b""
        out = b"".join(bytes(self.image[self._block_at(n):self._block_at(n) + self.alloc_size])
                       for n in self._chain(start))
        return out[:length]

    def _read_directory(self):
        files = []
        for index in range(self.dir_blocks):
            base = (self.dir_start + index) * 512
            at = 0
            while at + ENTRY_FIXED <= 512 and self.image[base + at] & 0x80:
                e = self.image[base + at:base + at + ENTRY_FIXED + 255]
                number, dstart, dlen, dphys, rstart, rlen, rphys, created, modified = struct.unpack(
                    ">IHIIHIIII", e[18:50])
                name = bytes(e[51:51 + e[50]]).decode("mac_roman")
                f = File(name, self._read_fork(dstart, dlen), self._read_fork(rstart, rlen), e[2:18],
                         created, modified, e[0], number, e[1])
                f.blocks = self._chain(dstart) + self._chain(rstart)
                files.append(f)
                at += (ENTRY_FIXED + e[50] + 1) & ~1
        return files

    # -- queries ---------------------------------------------------------------------------
    def files(self):
        return list(self._files)

    def find(self, name):
        for f in self._files:
            if f.name.lower() == name.lower():
                return f
        return None

    def read(self, name):
        f = self.find(name)
        if f is None:
            raise MfsError(f"no file {name!r} on {self.name!r}")
        return f

    def free_bytes(self):
        return self.map.count(0) * self.alloc_size

    def boot_names(self):
        boot = self.image[0:1024]
        if boot[0:2] != b"LK":
            return None
        return {key: bytes(boot[at + 1:at + 1 + min(boot[at], 15)]).decode("mac_roman")
                for key, at in BOOT_NAMES.items()}

    # -- changes ---------------------------------------------------------------------------
    def set_boot_names(self, **names):
        if self.image[0:2] != b"LK":
            raise MfsError("the volume has no boot blocks (not a startup disk)")
        for key, value in names.items():
            if value is None:
                continue
            raw = value.encode("mac_roman")
            if len(raw) > 15:
                raise MfsError(f"{value!r} is longer than the 15 characters a boot-block name holds")
            at = BOOT_NAMES[key]
            self.image[at:at + 16] = bytes([len(raw)]) + raw + bytes(15 - len(raw))

    def copy_boot_blocks(self, other):
        self.image[0:1024] = other.image[0:1024]

    def remove(self, name):
        f = self.read(name)
        for n in f.blocks:
            self.map[n - 2] = 0
        self._files.remove(f)
        self._flush()

    def add(self, f, replace=False):
        raw_name = f.name.encode("mac_roman")
        if not 1 <= len(raw_name) <= 255 or b":" in raw_name:
            raise MfsError(f"bad file name {f.name!r}")
        old = self.find(f.name)
        if old is not None:
            if not replace:
                raise MfsError(f"{f.name!r} is already on {self.name!r}")
            self.remove(old.name)
        need = sum(-(-len(fork) // self.alloc_size) for fork in (f.data, f.rsrc))
        free = [i + 2 for i, v in enumerate(self.map) if v == 0]
        if need > len(free):
            raise MfsError(f"{f.name!r} needs {need * self.alloc_size} bytes; {self.name!r} has "
                           f"{len(free) * self.alloc_size} free")
        f.blocks = free[:need]
        f.flags = 0x80
        f.number = self.next_number
        self.next_number += 1
        self._files.append(f)
        try:
            self._flush()
        except MfsError:
            self._files.remove(f)
            self.next_number -= 1
            raise

    def _flush(self):
        """Writes the directory, the block map, the forks of added files and the volume information."""
        # Directory: entries packed in order, none across a block boundary.
        blocks, current = [], bytearray()
        placed = {}
        taken = iter(())
        for f in self._files:
            dcount = -(-len(f.data) // self.alloc_size)
            rcount = -(-len(f.rsrc) // self.alloc_size)
            dblocks, rblocks = f.blocks[:dcount], f.blocks[dcount:dcount + rcount]
            placed[id(f)] = (dblocks, rblocks)
            raw_name = f.name.encode("mac_roman")
            entry = (bytes([f.flags | 0x80, f.version]) + f.finder + struct.pack(
                ">IHIIHIIII", f.number, dblocks[0] if dblocks else 0, len(f.data), dcount * self.alloc_size,
                rblocks[0] if rblocks else 0, len(f.rsrc), rcount * self.alloc_size, f.created, f.modified)
                + bytes([len(raw_name)]) + raw_name)
            entry += bytes(len(entry) % 2)
            if len(current) + len(entry) > 512:
                blocks.append(current)
                current = bytearray()
            current += entry
        blocks.append(current)
        if len(blocks) > self.dir_blocks:
            raise MfsError(f"the directory of {self.name!r} is full")
        for index in range(self.dir_blocks):
            block = blocks[index] if index < len(blocks) else b""
            base = (self.dir_start + index) * 512
            self.image[base:base + 512] = bytes(block) + bytes(512 - len(block))
        # Block map and fork contents.
        self.map = [0] * self.alloc_count
        for f in self._files:
            for fork, chain in zip((f.data, f.rsrc), placed[id(f)]):
                for i, n in enumerate(chain):
                    if self.map[n - 2]:
                        raise MfsError(f"block {n} is used twice")
                    self.map[n - 2] = chain[i + 1] if i + 1 < len(chain) else 1
                    piece = fork[i * self.alloc_size:(i + 1) * self.alloc_size]
                    at = self._block_at(n)
                    self.image[at:at + self.alloc_size] = piece + bytes(self.alloc_size - len(piece))
        packed = bytearray((self.alloc_count * 3 + 1) // 2 + 1)
        for i, value in enumerate(self.map):
            at = i * 3 // 2
            if i % 2 == 0:
                packed[at] = value >> 4
                packed[at + 1] = (packed[at + 1] & 0x0F) | ((value & 0xF) << 4)
            else:
                packed[at] = (packed[at] & 0xF0) | (value >> 8)
                packed[at + 1] = value & 0xFF
        room = self.dir_start * 512 - (1024 + 64)
        packed = packed[:(self.alloc_count * 3 + 1) // 2]
        if len(packed) > room:
            raise MfsError("the block map does not fit before the directory")
        self.image[1088:1088 + len(packed)] = packed
        self.file_count = len(self._files)
        self.free_blocks = self.map.count(0)
        self.image[1024 + 12:1024 + 14] = struct.pack(">H", self.file_count)
        self.image[1024 + 30:1024 + 36] = struct.pack(">IH", self.next_number, self.free_blocks)

    def save(self, path):
        Path(path).write_bytes(self.image)

    # -- creation --------------------------------------------------------------------------
    @classmethod
    def blank(cls, name, size=409600):
        """A new empty volume with the geometry the Finder gives a 400K disk."""
        raw_name = name.encode("mac_roman")
        if not 1 <= len(raw_name) <= 27:
            raise MfsError("a volume name has 1 to 27 characters")
        image = bytearray(size)
        dir_start, dir_blocks, alloc_size, alloc_start = 4, 12, 1024, 16
        alloc_count = (size // 512 - alloc_start - 2) // (alloc_size // 512)   # the last 2 blocks: MDB copy
        now = mac_now()
        mdb = struct.pack(">HIIHHHHHIIHIH", SIGNATURE, now, 0, 0, 0, dir_start, dir_blocks, alloc_count,
                          alloc_size, alloc_size * 8, alloc_start, 1, alloc_count)
        image[1024:1024 + len(mdb)] = mdb
        image[1024 + 36:1024 + 37 + len(raw_name)] = bytes([len(raw_name)]) + raw_name
        return cls(image)


def describe(volume):
    lines = [f"volume {volume.name!r}: {volume.file_count} files, {volume.free_bytes()} bytes free of "
             f"{volume.alloc_count * volume.alloc_size} ({volume.alloc_size}-byte blocks)"]
    names = volume.boot_names()
    if names:
        lines.append("boot blocks: " + ", ".join(f"{k}={v!r}" for k, v in names.items()))
        heap = struct.unpack(">HHIII", volume.image[122:138])
        lines.append(f"boot blocks: version ${volume.image[6]:02x}{volume.image[7]:02x}, FCBs {heap[0]}, "
                     f"events {heap[1]}, system heap 128K ${heap[2]:x}, 256K ${heap[3]:x}, 512K+ ${heap[4]:x}")
    else:
        lines.append("boot blocks: none (not a startup disk)")
    lines.append(f"{'type':4} {'crea':4} {'flags':5} {'data':>7} {'rsrc':>7}  name")
    for f in volume.files():
        lines.append(f"{f.type.decode('mac_roman'):4} {f.creator.decode('mac_roman'):4} "
                     f"${f.finder_flags:04x} {len(f.data):7} {len(f.rsrc):7}  {f.name}"
                     + (" (locked)" if f.flags & 1 else ""))
    return "\n".join(lines)


def selftest():
    import hashlib
    import os
    v = Volume.blank("Test")
    a = File("One", os.urandom(5000), os.urandom(70000), b"APPLTEST" + bytes(8))
    b = File("Two words", b"hello", b"", b"TEXTttxt" + bytes(8))
    c = File("Three", b"", os.urandom(1024), b"ZSYSMACS" + bytes(8))
    for f in (a, b, c):
        v.add(f)
    v2 = Volume(v.image)
    for f in (a, b, c):
        g = v2.read(f.name)
        assert (g.data, g.rsrc, g.finder) == (f.data, f.rsrc, f.finder), f.name
    v2.remove("Two words")
    d = File("Four", os.urandom(300000), b"")
    v2.add(d)
    v3 = Volume(v2.image)
    assert [f.name for f in v3.files()] == ["One", "Three", "Four"]
    assert v3.read("Four").data == d.data and v3.read("One").rsrc == a.rsrc
    assert v3.free_bytes() == (391 - 5 - 69 - 1 - 293) * 1024, v3.free_bytes()
    try:
        v3.add(File("Big", bytes(100000)))
        raise AssertionError("an overfull add was accepted")
    except MfsError:
        pass
    assert Volume(v3.image).read("Four").data == d.data
    m = File.from_macbinary(a.to_macbinary())
    assert (m.name, m.data, m.rsrc, m.finder[:8]) == (a.name, a.data, a.rsrc, a.finder[:8])
    print("selftest passed", hashlib.sha256(bytes(v3.image)).hexdigest()[:12])


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="command", required=True)
    s = sub.add_parser("ls"); s.add_argument("image")
    s = sub.add_parser("add"); s.add_argument("image")
    s.add_argument("--macbinary"); s.add_argument("--name"); s.add_argument("--data"); s.add_argument("--rsrc")
    s.add_argument("--type", default="????"); s.add_argument("--creator", default="????")
    s.add_argument("--flags", default="0"); s.add_argument("--replace", action="store_true")
    s = sub.add_parser("rm"); s.add_argument("image"); s.add_argument("names", nargs="+")
    s = sub.add_parser("get"); s.add_argument("image"); s.add_argument("name")
    s.add_argument("--data"); s.add_argument("--rsrc"); s.add_argument("--macbinary")
    s = sub.add_parser("boot"); s.add_argument("image")
    s.add_argument("--startup"); s.add_argument("--shell"); s.add_argument("--system")
    s = sub.add_parser("new"); s.add_argument("image"); s.add_argument("--volume", required=True)
    s.add_argument("--boot-from")
    s = sub.add_parser("convert"); s.add_argument("input"); s.add_argument("output")
    sub.add_parser("selftest")
    a = p.parse_args()

    def writable(path):
        v = Volume.load(path)
        if v.source != "raw":
            raise MfsError(f"{path} is a {v.source} image: convert it to a raw image first (mfs.py convert)")
        return v

    try:
        if a.command == "selftest":
            selftest()
        elif a.command == "ls":
            print(describe(Volume.load(a.image)))
        elif a.command == "add":
            v = writable(a.image)
            if a.macbinary:
                f = File.from_macbinary(Path(a.macbinary).read_bytes(), a.name)
            else:
                if not a.name:
                    raise MfsError("add needs --name (or --macbinary)")
                kind, creator = a.type.encode("mac_roman"), a.creator.encode("mac_roman")
                if len(kind) != 4 or len(creator) != 4:
                    raise MfsError("a type and a creator have four characters")
                f = File(a.name, Path(a.data).read_bytes() if a.data else b"",
                         Path(a.rsrc).read_bytes() if a.rsrc else b"",
                         kind + creator + struct.pack(">H", int(a.flags, 0)) + bytes(6))
            v.add(f, replace=a.replace)
            v.save(a.image)
            print(f"added {f.name!r} ({len(f.data)} + {len(f.rsrc)} bytes); {v.free_bytes()} bytes free")
        elif a.command == "rm":
            v = writable(a.image)
            for name in a.names:
                v.remove(name)
            v.save(a.image)
            print(f"{v.free_bytes()} bytes free")
        elif a.command == "get":
            f = Volume.load(a.image).read(a.name)
            if a.data:
                Path(a.data).write_bytes(f.data)
            if a.rsrc:
                Path(a.rsrc).write_bytes(f.rsrc)
            if a.macbinary:
                Path(a.macbinary).write_bytes(f.to_macbinary())
            print(f"{f.name!r}: type {f.type!r} creator {f.creator!r} data {len(f.data)} rsrc {len(f.rsrc)}")
        elif a.command == "boot":
            changes = {k: getattr(a, k) for k in ("startup", "shell", "system") if getattr(a, k) is not None}
            if changes:
                blob, kind = load_image(a.image)
                if kind != "raw":
                    raise MfsError("convert the image to a raw image first")
                blob = bytearray(blob)
                if blob[0:2] != b"LK":
                    raise MfsError("the volume has no boot blocks")
                for key, value in changes.items():
                    raw = value.encode("mac_roman")
                    if len(raw) > 15:
                        raise MfsError(f"{value!r} is longer than 15 characters")
                    at = BOOT_NAMES[key]
                    blob[at:at + 16] = bytes([len(raw)]) + raw + bytes(15 - len(raw))
                Path(a.image).write_bytes(blob)
            blob, _ = load_image(a.image)
            if blob[0:2] != b"LK":
                print("no boot blocks")
            else:
                for key, at in BOOT_NAMES.items():
                    print(f"{key:9} {bytes(blob[at + 1:at + 1 + min(blob[at], 15)]).decode('mac_roman')!r}")
        elif a.command == "new":
            v = Volume.blank(a.volume)
            if a.boot_from:
                v.image[0:1024] = load_image(a.boot_from)[0][0:1024]
            v.save(a.image)
            print(describe(v))
        elif a.command == "convert":
            Path(a.output).write_bytes(load_image(a.input)[0])
    except MfsError as error:
        sys.exit(f"mfs.py: {error}")


if __name__ == "__main__":
    main()
