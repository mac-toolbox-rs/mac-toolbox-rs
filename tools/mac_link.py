#!/usr/bin/env python3
"""rustc's linker for the classic Mac OS targets.

rustc calls this as it would call `ld` (see `.cargo/config.toml`). It links
with the clang-retro Mac SDK's linkers:

    powerpc-apple-macos9      peflink.py   XCOFF objects to a PEF application
    m68k-apple-macos   codelink.py  ELF objects to a CODE resource
    m68k-apple-aux            aux-link.py  ELF objects to an A/UX program that
                                             uses the Toolbox (see "A/UX" below)

and adds the resources that the `mac-toolbox-rsrc` macros defined. Each one
is a record in the section `.mac_rsrc` of the object file of the crate that
defines it (`mac-toolbox-rsrc-macros/src/registry.rs` has the layout). The
SDK's linkers leave that section out of the program, since nothing refers to
it; this script reads it from every object file rustc gives it, which are the
program and the crates it depends on, so an application gets the resources of
exactly the code it is made of. When two crates define the same type and ID
the one earlier on the link line wins (the program's own come first), with a
warning if the data differs.

It writes two files:

    <output>        a Mac file with a data fork and a resource fork, as macOS
                    keeps them (copy it with `ditto` or `cp`, not through git)
    <output>.bin    the same file as MacBinary, for `hcopy -m` and emulators

cargo's hash at the end of <output> (`name-0123456789abcdef`) is left out of
the .bin file's name and of the application's name.

Options, each given to rustc as `-C link-arg=...`:

    --mac-name=NAME      the application's name (default: the output's name)
    --mac-creator=CCCC   its creator code (default ????)
    --mac-type=TTTT      its file type (default APPL)
    --mac-size=KB        its memory partition in KiB, the SIZE resource's
                         preferred size (default: the SDK linker's, 1024 on
                         68k and 2048 on PowerPC)
    --mac-min-size=KB    the SIZE resource's minimum size (default: --mac-size)
    --mac-high-level-events=0   the program takes no Apple events: the Finder
                         sends it no "open documents" and "quit". The SDK
                         linkers' SIZE resource says that it does; 1 says so
                         in a SIZE resource of the program's own, and on A/UX
    --mac-stack=BYTES    the main thread's stack (programs that use std, or
                         another program linked with the C library; on
                         PowerPC also any program, through the cfrg). The C
                         library's start-up makes it; default 64 KiB
                         (the C library's MAC_STACK_DEFAULT), less when the
                         partition is small. At least 16384. A K or M
                         suffix counts KiB or MiB (--mac-stack=256K).
    --mac-stack-paint    fill the stacks with a pattern at their start, so
                         that the C library's __mac_stack_peak measures them

The C library's memory plan (its macmem.h; programs that use std only):

    --mac-pool=KB          the pool that malloc (Rust's allocator) serves
                           every thread from
    --mac-pool-min=KB      the least pool the program runs with
    --mac-toolbox=KB       the application heap kept for the Toolbox
    --mac-threads=N        threads made at start-up
    --mac-thread-stack=KB  their stacks
    --mac-proxies=N        Thread Manager proxies made at start-up (PowerPC
                           MP only)
    --mac-overflow-max=KB  the most temporary memory taken past the pool
    --mac-mem-flags=LIST   comma-separated: pool-fixed, no-overflow,
                           strict-threads, no-alert, report

Sizes are KiB, or MiB with an M suffix (--mac-pool=2M). Any of them, or a
declaration in the program (mac_memory! of mac-toolbox-base), declares the
program's memory: the linker resolves the plan, writes it into the program's
__mac_memory_config and computes the SIZE resource from it (unless --mac-size
is given), and the program shows an alert and quits when its partition is
too small. They go to the linker as --pool, --pool-min, --toolbox,
--threads, --thread-stack, --proxies, --overflow-max and --mem-flags (KiB and
counts), the options of the SDK's peflink.py and codelink.py (macres.py
resolves the plan) and of lld's pef and maccode flavours. A SIZE resource
that the program defines itself replaces the linker's; for a program that
uses std its sizes go to the linker too (--program-size PREF,MIN in KiB), so
that the plan records them.

Each of these can also come from the environment, for every program cargo
links: MAC_SIZE, MAC_MIN_SIZE, MAC_STACK and MAC_STACK_PAINT=1, and MAC_POOL,
MAC_POOL_MIN, MAC_TOOLBOX, MAC_THREADS, MAC_THREAD_STACK, MAC_PROXIES,
MAC_OVERFLOW_MAX and MAC_MEM_FLAGS. They apply to one build (every program it
links); an option on the link line wins over the environment. MAC_STACK,
MAC_STACK_PAINT and the memory plan's variables are left out, with a
warning, for programs they cannot apply to (A/UX programs; programs without
std, except MAC_STACK for PowerPC, whose cfrg makes the stack); the link-arg
forms stop the link there instead. The SDK linker stops with a message when the values
cannot work: a stack under 16 KiB, a minimum above the preferred size, or a
minimum partition that cannot hold the program, the stack and 32 KiB of
heap (on PowerPC only the data section counts as the program: the Process
Manager loads the code outside the partition).

std. On classic Mac OS std is built over the clang-retro Mac SDK's C library
(picolibc and the SDK's Mac layer), as on a UNIX. When the standard library is
among the inputs (an rlib named libstd-*, or, in a fat LTO build where std
is inside the program's one object, std's start function in an object), the
program is linked as the SDK
links a C program: the C library's start-up (start.S assembled with
-DMAC_LIBC on 68k, the entry point __crt_main on PowerPC), which calls main,
and after everything rustc gives, libmacconsole.a, libmacos.a, libc.a and
libmacrt.a from MAC_CLIB/m68k or MAC_CLIB/ppc. A program without std links as
before, with none of them.

A/UX. A Toolbox program for A/UX is a UNIX executable (COFF) that A/UX runs in
its Macintosh environment. `aux-link.py --mac`, from the project
toolchain-classic-mac-aux, links it with A/UX's own start-up code and Toolbox library.
Its resources are in a second file, `%<name>` beside the program (AppleDouble,
which is how A/UX keeps a resource fork on a UNIX file system). Copy both to
A/UX. The --mac-name option does not apply; --mac-size sets the 'SIZE' resource
that this script adds when the program defines none.

Bundled in a Rust toolchain. rustc finds a linker named in the target
spec (peflink, codelink) in <sysroot>/lib/rustlib/<host>/bin, so a
toolchain ships this script as <that bin>/mac-link/mac_link.py, the SDK's
linkers in <that bin>/mac-link/sdk (peflink.py, codelink.py, archive.py,
macres.py, imports.json) and two small wrappers named peflink and codelink.
Each target's support files go in <sysroot>/lib/rustlib/<target>/lib/
self-contained: the C library's archives (and libunwind.a), its headers in
include/, and on 68k the start code assembled in advance (start.o: calls
main; start-libc.o: assembled with -DMAC_LIBC). rustc passes -L <sysroot>/
lib/rustlib/<target>/lib on PowerPC, and this script looks for
self-contained/ under each -L folder, beside the sysroot's rlibs and beside
its own folder, so it needs neither the SDK, nor clang, nor any path set.
The variables below still win over what it finds.

Where the tools are (environment variables, with these defaults):

    MAC_SDK     ../clang-retro-mac-sdk             (beside this repository)
    MAC_CLANG   ../clang-retro-llvm/build/bin/clang   (68k only: assembles the
                                                    SDK's start code)
    AUX_TOOLS   ../toolchain-classic-mac-aux   (A/UX only:
                aux-link.py, appledouble.py and the A/UX sysroot)
    MAC_CLIB    ../toolchain-macos9/test-programs/rust-std/clib/gc   (programs
                that use std only: the SDK's C library, built by build.sh
                there; gc is the variant whose unused functions the linker
                drops, .../clib the plain one). It must be built from a
                clang-retro-mac-sdk that has the std-macosclassic branch's
                changes (no Gestalt before System 6.0.4; threads: 1024
                pthread keys, one per thread_local!, and a heap threads can
                grow); the link stops when it has not. MAC_CLIB_ANY=1 links
                with it anyway.
    MAC_UNWIND  where libunwind.a is (MAC_UNWIND/m68k/libunwind.a and
                MAC_UNWIND/ppc/libunwind.a; default MAC_CLIB, where
                rust-std/clib/build.sh puts it). Only for a program built with
                panic=unwind: rustc then asks for it (`-lunwind`, from std's
                `unwind` crate), and it goes after the program, before the C
                library. A panic=abort program links exactly as before.
    MAC_LIBC_CONSOLE=file   leave the console window (libmacconsole.a) out
                of a std program: its output goes to a file instead
    MAC_PEF_LD=PATH   link PowerPC programs with lld's PEF linker (pef-ld of
                clang-retro-llvm) in place of peflink.py
    MAC_CODE_LD=PATH  link 68k programs with lld's CODE linker (code-ld of
                clang-retro-llvm) in place of codelink.py
    MAC_DEBUG_FILE=0  with either of those linkers: do not write the debug
                file. It is written beside the .bin file, NAME.xcoff for
                PowerPC and NAME.elf for 68k: the program's sections, its
                symbols and the objects' debug information (DWARF), in the
                format of the objects, for a debugger on this computer (gdb).
                The program itself holds none of that and is the same with
                and without the file.
    MAC_LINK_VERBOSE=1   print rustc's arguments and the linker's command line
"""
import os
import re
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
PROJECTS = os.path.dirname(os.path.dirname(HERE))
# In a toolchain the SDK's linkers are in sdk/ beside this script.
BUNDLED_LINK = os.path.join(HERE, "sdk")
if "MAC_SDK" not in os.environ and \
        os.path.isfile(os.path.join(BUNDLED_LINK, "peflink.py")):
    SDK = None
    LINK = BUNDLED_LINK
else:
    SDK = os.environ.get("MAC_SDK", os.path.join(PROJECTS, "clang-retro-mac-sdk"))
    LINK = os.path.join(SDK, "tools", "link")
CLANG = os.environ.get("MAC_CLANG", os.path.join(
    PROJECTS, "clang-retro-llvm", "build", "bin", "clang"))
CLIB = os.environ.get("MAC_CLIB", os.path.join(
    PROJECTS, "toolchain-macos9", "test-programs", "rust-std", "clib", "gc"))
AUX_TOOLS = os.environ.get("AUX_TOOLS", os.path.join(
    PROJECTS, "toolchain-classic-mac-aux"))
VERBOSE = bool(os.environ.get("MAC_LINK_VERBOSE"))
UNWIND = os.environ.get("MAC_UNWIND")

DEBUG_FILE = os.environ.get("MAC_DEBUG_FILE", "1") != "0"
DEBUG_SUFFIX = {"ppc": ".xcoff", "68k": ".elf"}
CPUS = {
    "ppc": {"linker": "peflink.py", "triple": "powerpc-apple-macos9"},
    "68k": {"linker": "codelink.py", "triple": "m68k-apple-macos"},
    "aux": {"linker": "aux-link.py", "triple": "m68k-apple-macos"},
}


def fail(text):
    sys.exit(f"mac-link: error: {text}")


def check_clib(libdir):
    """Stops when the C library lacks a change std needs: the Gestalt guards
    (without them a program that sleeps, yields or waits on a lock stops with
    system error 12 on a System before 6.0.4) or the 1024 pthread keys
    (without them a program aborts after about 56 thread_local! statics)."""
    with open(os.path.join(libdir, "libmacos.a"), "rb") as f:
        guards = b"__mac_fcb_info" in f.read()
    header = os.path.join(libdir, "include", "pthread.h")
    if not os.path.exists(header):
        header = os.path.join(libdir, "..", "include", "pthread.h")
    if not os.path.exists(header):
        header = os.path.join(libdir, "..", "..", "include", "pthread.h")
    try:
        with open(header) as f:
            keys = re.search(r"#define PTHREAD_KEYS_MAX (\d+)", f.read())
    except OSError:
        keys = None
    lacking = []
    if not guards:
        lacking.append("the old-systems guards")
    if not keys or int(keys.group(1)) < 1024:
        lacking.append("the thread changes (1024 pthread keys)")
    if lacking:
        fail(f"the C library in {libdir} lacks " + " and ".join(lacking) +
             ": rebuild it with build.sh from a clang-retro-mac-sdk with the "
             "std-macosclassic branch's changes, set MAC_CLIB to one that "
             "has them, or set MAC_CLIB_ANY=1")


def memory_options(opts, cpu):
    """The SDK linker's options for the partition and the stack, from the
    --mac-size, --mac-min-size, --mac-stack and --mac-stack-paint options
    (or their environment variables), checked for form; the linker checks
    that they fit together."""
    out = []
    for key in ("size", "min-size"):
        if key in opts:
            v = opts[key].strip()
            if not v.isdigit() or int(v) <= 0:
                fail(f"--mac-{key}={opts[key]}: give a whole number of KiB")
            out += [f"--{key}", str(int(v))]
    if "stack" in opts:
        v = opts["stack"].strip().upper()
        scale = {"K": 1024, "M": 1024 * 1024}.get(v[-1:], 1)
        digits = v[:-1] if scale > 1 else v
        if not digits.isdigit():
            fail(f"--mac-stack={opts['stack']}: give bytes, or KiB with K, "
                 "or MiB with M")
        out += ["--stack", str(int(digits) * scale)]
    if opts.get("stack-paint", "0") not in ("0", ""):
        out.append("--stack-paint")
    if cpu == "aux" and (opts.get("stack") or opts.get("stack-paint")):
        fail("--mac-stack and --mac-stack-paint are not for A/UX, whose "
             "stack is UNIX's")
    return out + memory_plan_options(opts)


# The C library's memory plan: --mac-KEY (and the variable) for the linker's
# --KEY. The unit of the value: KiB, a count, or the list of flags.
MEM_PLAN = [("pool", "MAC_POOL", "kib"), ("pool-min", "MAC_POOL_MIN", "kib"),
            ("toolbox", "MAC_TOOLBOX", "kib"), ("threads", "MAC_THREADS", "count"),
            ("thread-stack", "MAC_THREAD_STACK", "kib"),
            ("proxies", "MAC_PROXIES", "count"),
            ("overflow-max", "MAC_OVERFLOW_MAX", "kib"),
            ("mem-flags", "MAC_MEM_FLAGS", "list")]
MEM_KEYS = [k for k, _, _ in MEM_PLAN]


def memory_plan_options(opts):
    """The linker's memory-plan options (--pool 768, ...), from the
    --mac-pool and other options, checked for form: sizes in KiB (an M
    suffix counts MiB), counts, and the flags as a list without spaces. The
    linker checks the values and the flags' names."""
    out = []
    for key, _var, unit in MEM_PLAN:
        if key not in opts:
            continue
        given = opts[key]
        if unit == "list":
            names = [n.strip() for n in given.split(",") if n.strip()]
            if names:
                out += ["--" + key, ",".join(names)]
            continue
        v = given.strip().upper()
        scale = 1
        if unit == "kib" and v[-1:] in ("K", "M"):
            scale = 1024 if v[-1] == "M" else 1
            v = v[:-1]
        if not v.isdigit():
            fail(f"--mac-{key}={given}: give a whole number" +
                 (" of KiB (or MiB with M)" if unit == "kib" else ""))
        out += ["--" + key, str(int(v) * scale)]
    return out


def program_size(found):
    """The sizes of the SIZE resource that the program defines itself (ID -1,
    else 0; the first on the link line), as the linker's --program-size
    takes them: "PREFERRED,MINIMUM" in KiB. None when it defines none."""
    for want in (-1, 0):
        for rtype, rid, _attrs, _name, body in found:
            if rtype == b"SIZE" and rid == want and len(body) >= 10:
                _flags, pref, least = struct.unpack(">HII", body[:10])
                return f"{pref // 1024},{least // 1024}"
    return None


def is_object(blob, cpu):
    """True when blob is an object file of this CPU's format."""
    if cpu == "ppc":
        return blob[:2] == b"\x01\xdf"            # 32-bit XCOFF
    return blob[:4] == b"\x7fELF"


def write_archive(path, members):
    """Write an ar archive of [(name, bytes)] (names of up to 15 bytes)."""
    with open(path, "wb") as f:
        f.write(b"!<arch>\n")
        for name, body in members:
            f.write(b"%-16s%-12d%-6d%-6d%-8s%-10d`\n" % (
                name.encode() + b"/", 0, 0, 0, b"644", len(body)))
            f.write(body)
            if len(body) & 1:
                f.write(b"\n")


STD_IN_OBJECT = re.compile(rb"_3std2rt|ZN3std2rt")
RSRC_SECTION = ".mac_rsrc"
RSRC_MAGIC = b"MacRsrc\x02"


def elf_sections(blob, wanted):
    """The contents of the sections called wanted in a 32-bit big-endian ELF
    object (there is one for each static that is placed in the section)."""
    shoff, = struct.unpack_from(">I", blob, 0x20)
    shentsize, shnum, shstrndx = struct.unpack_from(">HHH", blob, 0x2E)
    heads = [struct.unpack_from(">IIIIII", blob, shoff + i * shentsize)
             for i in range(shnum)]
    if not heads or shstrndx >= shnum:
        return
    stroff = heads[shstrndx][4]
    for name, stype, _flags, _addr, offset, size in heads:
        end = blob.index(b"\0", stroff + name)
        if blob[stroff + name:end].decode("latin-1") == wanted and stype != 8:
            yield blob[offset:offset + size]


def xcoff_csects(blob, wanted):
    """The contents of the csects called wanted in a 32-bit XCOFF object:
    where LLVM puts a static with a section name."""
    nscns, _time, symptr, nsyms, opthdr = struct.unpack_from(">HIIIH", blob, 2)
    sections = [struct.unpack_from(">8sIIII", blob, 20 + opthdr + i * 40)
                for i in range(nscns)]
    strtab = symptr + nsyms * 18
    i = 0
    while i < nsyms:
        at = symptr + i * 18
        raw, value, scnum, _type, sclass, numaux = struct.unpack_from(
            ">8sIhHBB", blob, at)
        if raw[:4] == bytes(4):
            off = strtab + struct.unpack_from(">I", raw, 4)[0]
            name = blob[off:blob.index(b"\0", off)]
        else:
            name = raw.rstrip(b"\0")
        # C_EXT, C_HIDEXT or C_WEAKEXT with a csect entry that defines it
        if sclass in (2, 107, 111) and numaux and 0 < scnum <= nscns and \
                name.decode("latin-1") == wanted:
            aux = at + numaux * 18
            length, = struct.unpack_from(">I", blob, aux)
            if blob[aux + 10] & 7 == 1:                     # XTY_SD
                _n, _paddr, vaddr, _size, scnptr = sections[scnum - 1]
                start = scnptr + value - vaddr
                yield blob[start:start + length]
        i += 1 + numaux


def embedded_resources(blob, cpu, where):
    """Give [(type, id, attributes, name, data)]: the resource records in one
    object file."""
    try:
        chunks = list((xcoff_csects if cpu == "ppc" else elf_sections)(
            blob, RSRC_SECTION))
    except (struct.error, ValueError, IndexError) as e:
        print(f"mac-link: warning: cannot read {where} for resources ({e})",
              file=sys.stderr)
        return []
    out = []
    for chunk in chunks:
        pos = 0
        while pos < len(chunk):
            if chunk[pos] == 0:                 # padding between records
                pos += 1
                continue
            if chunk[pos:pos + 8] != RSRC_MAGIC or pos + 20 > len(chunk):
                print(f"mac-link: warning: {where}: {RSRC_SECTION} holds "
                      "something that is not a resource record",
                      file=sys.stderr)
                break
            rtype, rid, attrs, namelen, length = struct.unpack_from(
                ">4shBBI", chunk, pos + 8)
            body = pos + 20 + namelen
            if body + length > len(chunk):
                print(f"mac-link: warning: {where}: a resource record is cut "
                      "short", file=sys.stderr)
                break
            out.append((rtype, rid, attrs, bytes(chunk[pos + 20:body]),
                        bytes(chunk[body:body + length])))
            pos = body + length
    return out


def read_fork(rsrc):
    """Give [(type, id, attributes, name, data)] for every resource in a
    resource fork."""
    if len(rsrc) < 16:
        return []
    data_off, map_off = struct.unpack_from(">II", rsrc, 0)
    types_off, names_off = struct.unpack_from(">HH", rsrc, map_off + 24)
    tlist = map_off + types_off
    out = []
    for i in range((struct.unpack_from(">H", rsrc, tlist)[0] + 1) & 0xFFFF):
        rtype, count, refs = struct.unpack_from(">4sHH", rsrc, tlist + 2 + 8 * i)
        for j in range(count + 1):
            rid, name_off, where = struct.unpack_from(
                ">hhI", rsrc, tlist + refs + 12 * j)
            name = b""
            if name_off != -1:
                at = map_off + names_off + name_off
                name = bytes(rsrc[at + 1:at + 1 + rsrc[at]])
            off = data_off + (where & 0xFFFFFF)
            size, = struct.unpack_from(">I", rsrc, off)
            out.append((rtype, rid, where >> 24, name,
                        bytes(rsrc[off + 4:off + 4 + size])))
    return out


def set_finder_info(path, info):
    """Set a file's Finder info (type, creator, flags: 32 bytes) by calling
    setxattr(2) directly, so that no xattr command is needed."""
    if hasattr(os, "setxattr"):          # Linux and other systems Python wraps
        os.setxattr(path, "com.apple.FinderInfo", info)
        return
    import ctypes
    libc = ctypes.CDLL(None, use_errno=True)
    libc.setxattr.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p,
                              ctypes.c_size_t, ctypes.c_uint32, ctypes.c_int]
    if libc.setxattr(os.fsencode(path), b"com.apple.FinderInfo", info,
                     len(info), 0, 0) != 0:
        err = ctypes.get_errno()
        raise OSError(err, os.strerror(err), path)


def write_fork(resources):
    """A resource fork that holds resources, a list of (type, id, attributes,
    name, data). The layout is Inside Macintosh's (More Macintosh Toolbox,
    1-121): a 256-byte header, the data of each resource after its length,
    then the map, which is a copy of the header, the list of types, a
    reference list for each type, and the names."""
    data = bytearray()
    names = bytearray()
    by_type = {}
    for rtype, rid, attrs, name, body in resources:
        name_off = -1
        if name:
            name_off = len(names)
            names += bytes([len(name)]) + name
        by_type.setdefault(rtype, []).append((rid, name_off, attrs, len(data)))
        data += struct.pack(">I", len(body)) + body
    if len(data) >= 1 << 24 or len(names) >= 1 << 15:
        fail("the resources do not fit in a resource fork")
    tlist = bytearray(struct.pack(">H", (len(by_type) - 1) & 0xFFFF))
    refs = bytearray()
    first_ref = 2 + 8 * len(by_type)        # from the start of the type list
    for rtype, entries in by_type.items():
        tlist += struct.pack(">4sHH", rtype, len(entries) - 1,
                             first_ref + len(refs))
        for rid, name_off, attrs, off in entries:
            refs += struct.pack(">hhII", rid, name_off, attrs << 24 | off, 0)
    map_len = 28 + len(tlist) + len(refs) + len(names)
    header = struct.pack(">IIII", 256, 256 + len(data), len(data), map_len)
    rmap = (header + bytes(6) +             # next map (4), file reference (2)
            struct.pack(">HHH", 0, 28, 28 + len(tlist) + len(refs)) +
            tlist + refs + names)
    assert len(rmap) == map_len
    return header + bytes(240) + bytes(data) + bytes(rmap)


def objects_only(path, cpu, tmp, n, found):
    """Copy the archive at path without the members that are not objects: an
    rlib also holds the crate's metadata, which the SDK's linkers cannot read.
    Give the copy's path, or None when no object is left. The resources in
    its objects are added to found."""
    blob = open(path, "rb").read()
    members = [(f"m{i}.o", body)
               for i, (_, body) in enumerate(archive.members(path, blob))
               if is_object(body, cpu)]
    if not members:
        return None
    for _, body in members:
        found += embedded_resources(body, cpu, os.path.basename(path))
    base = os.path.splitext(os.path.basename(path))[0]
    out = os.path.join(tmp, f"{n}-{base}.a")
    write_archive(out, members)
    return out


def link_for_aux(output, plain, files, found, opts):
    """Link a Toolbox program for A/UX and write its resources to `%name`."""
    linker = os.path.join(AUX_TOOLS, "aux-link.py")
    if not os.path.exists(linker):
        fail(f"no aux-link.py in {AUX_TOOLS} (set AUX_TOOLS)")
    cmd = [sys.executable, linker, "--mac", "-o", output] + files
    if os.environ.get("MAC_LINK_MAP"):          # where everything went, to this file
        cmd.insert(3, "--map")
    if VERBOSE:
        print("mac-link:", " ".join(cmd), file=sys.stderr)
    r = subprocess.run(cmd, capture_output=True, text=True)
    sys.stderr.write(r.stderr)
    if r.returncode:
        sys.stderr.write(r.stdout)
        sys.exit(r.returncode or 1)
    if os.environ.get("MAC_LINK_MAP"):
        with open(os.environ["MAC_LINK_MAP"], "w") as f:
            f.write(r.stdout)

    own = {}
    for rtype, rid, attrs, res_name, body in found:
        key = (rtype, rid)
        if key not in own:
            own[key] = (attrs, res_name, body)
        elif own[key] != (attrs, res_name, body):
            print(f"mac-link: warning: two definitions of "
                  f"{rtype.decode('mac_roman')} {rid}; the first on the link "
                  "line is used", file=sys.stderr)
    added = len(own)
    if not any(t == b"SIZE" for t, _ in own):
        # What A/UX's own Toolbox programs have: 32-bit clean, MultiFinder
        # aware, takes suspend and resume events.
        size = int(opts.get("size", 512)) * 1024
        least = int(opts.get("min-size", size // 1024)) * 1024
        own[(b"SIZE", -1)] = (0, b"", struct.pack(">HII", 0x5880, size, least))
    set_high_level_events(own, opts)
    fork = write_fork([(t, i, a, n, b) for (t, i), (a, n, b) in own.items()])

    sys.path.insert(0, AUX_TOOLS)
    import appledouble
    kind = opts.get("type", "APPL").encode("mac_roman")
    creator = opts.get("creator", "????").encode("mac_roman")
    # Beside the program under the name cargo gives it in the end, and beside
    # the hashed name too when cargo keeps the program there (deps/).
    folder, base = os.path.split(plain)
    final = os.path.dirname(folder) if os.path.basename(folder) == "deps" else folder
    for where in {os.path.join(final, base), output}:
        appledouble.write(where, fork, kind, creator)
    os.chmod(output, 0o755)
    if VERBOSE or os.environ.get("MAC_LINK_SUMMARY"):
        print(f"mac-link: {os.path.basename(plain)}: {os.path.getsize(output)} "
              f"bytes, and %{base} with {added} resources from the program",
              file=sys.stderr)


def beside_program(plain, suffix):
    """Gives the path of a file that goes with the program: its name with
    `suffix`, in the folder where cargo leaves the program.

    cargo copies a program out of deps/ to the folder above; an example is
    linked where it stays."""
    folder, base = os.path.split(plain)
    if os.path.basename(folder) == "deps":
        folder = os.path.dirname(folder)
    else:
        # cargo's newer layout links in <profile>/build/<package>/<hash>/out
        # and copies the program to <profile> (an example's files go there
        # too: nothing here tells an example from a program).
        m = re.match(r"(.*)[/\\]build[/\\][^/\\]+[/\\][0-9a-f]{16}[/\\]out$",
                     folder)
        if m:
            folder = m.group(1)
    return os.path.join(folder, base + suffix)


def set_high_level_events(resources, opts):
    """Set or clear isHighLevelEventAware in the program's SIZE resource, as
    --mac-high-level-events says."""
    key = (b"SIZE", -1)
    if "high-level-events" in opts and key in resources:
        attrs, res_name, size = resources[key]
        flags = struct.unpack_from(">H", size)[0] & ~0x0040
        if opts["high-level-events"] == "1":
            flags |= 0x0040
        resources[key] = attrs, res_name, struct.pack(">H", flags) + size[2:]


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in CPUS:
        fail("usage: mac_link.py ppc|68k|aux <ld arguments>")
    cpu = sys.argv[1]
    args = sys.argv[2:]
    if VERBOSE:
        print("mac-link: rustc gave:", " ".join(args), file=sys.stderr)
    if not os.path.isdir(LINK):
        fail(f"no clang-retro Mac SDK at {SDK} (set MAC_SDK)")
    search = []                     # the -L folders rustc gives
    sys.path.insert(0, LINK)
    global archive
    import archive
    import macres

    output, inputs, opts = None, [], {}
    wants_unwind = False                # rustc asked for -lunwind (panic=unwind)
    i = 0
    while i < len(args):
        a = args[i]
        if a == "-lunwind" or (a == "-l" and args[i + 1:i + 2] == ["unwind"]):
            wants_unwind = True
            i += 2 if a == "-l" else 1
            continue
        if a == "-o":
            output = args[i + 1]
            i += 1
        elif a.startswith("--mac-") and "=" in a:
            k, _, v = a[6:].partition("=")
            opts[k] = v
        elif a == "--mac-stack-paint":
            opts["stack-paint"] = "1"
        elif a.startswith("--mac-"):
            # -C link-arg=--mac-pool -C link-arg=300 would otherwise leave
            # the program without its option, silently.
            fail(f"{a}: give the value after '=' ({a}=VALUE)")
        elif a == "-L" and i + 1 < len(args):
            search.append(args[i + 1])
            i += 1
        elif a.startswith("-L"):
            search.append(a[2:])
        elif a in ("-l", "-e", "-m", "-z", "--entry"):
            i += 1                               # an option and its value
        elif cpu == "ppc" and re.search(
                r"\.rustc_link_symbols\.(?:[^./]+\.)?rcgu\.o$", a):
            # rustc's list of symbols to keep, as undefined symbols. In XCOFF
            # they come out as definitions, which collide with the real ones;
            # peflink keeps what the entry point reaches and needs no list.
            # (Incremental builds, the dev profile, add a session part:
            # name.rustc_link_symbols.<session>.rcgu.o.)
            pass
        elif not a.startswith("-") and a.endswith((".o", ".a", ".rlib")):
            inputs.append(a)
        # Everything else is for a Unix ld (-Bstatic, --gc-sections, ...): the
        # SDK's linkers always link statically and always drop unused sections.
        i += 1
    if output is None:
        fail("no -o")
    if not inputs:
        fail("no input files")
    unknown = set(opts) - {"name", "creator", "type", "size", "min-size", "high-level-events",
                           "stack", "stack-paint"} - set(MEM_KEYS)
    if unknown:
        fail("unknown option --mac-" + sorted(unknown)[0])
    if opts.get("high-level-events", "0") not in ("0", "1"):
        fail(f"--mac-high-level-events={opts['high-level-events']}: 0 or 1")
    # The target's support files in a toolchain: <the target's library
    # folder of the sysroot>/self-contained. rustc names that folder with -L
    # when the target links self-contained (and on PowerPC, as for AIX), and
    # it is where the sysroot's rlibs (libcore-*.rlib, always linked) are;
    # last, the folder beside the one this script is bundled in.
    support = None
    rustlib = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
    triple = {"ppc": "powerpc-apple-macos9",
              "68k": "m68k-apple-macos"}.get(cpu)
    candidates = [os.path.basename(d) == "self-contained" and d or
                  os.path.join(d, "self-contained") for d in search]
    candidates += [os.path.join(os.path.dirname(p), "self-contained")
                   for p in inputs if p.endswith(".rlib")]
    if triple:
        candidates.append(os.path.join(rustlib, triple, "lib", "self-contained"))
    for cand in candidates:
        if os.path.isfile(os.path.join(cand, "libmacos.a")):
            support = cand
            break
    bundled_clib = support is not None and "MAC_CLIB" not in os.environ

    # A program that uses std runs over the C library, which owns start-up.
    # With fat LTO (the 68k default) std is inside the program's one object
    # and no libstd rlib is passed: the names of std's run-time module
    # (std::rt, in either mangling) show it there. Its start function alone
    # does not: it can be inlined away.
    # This decides the stack options below too.
    uses_libc = cpu != "aux" and any(
        re.match(r"libstd-[0-9a-f]+\.rlib$", os.path.basename(p)) or
        (p.endswith(".o") and STD_IN_OBJECT.search(open(p, "rb").read()))
        for p in inputs)
    # The memory plan is the C library's: a program without it has none.
    given = [k for k in MEM_KEYS if k in opts]
    if given and cpu == "aux":
        fail(f"--mac-{given[0]} and the other memory-plan options are not "
             "for A/UX, whose C library is UNIX's")
    if given and not uses_libc:
        fail(f"--mac-{given[0]} and the other memory-plan options are for "
             "programs that use std (over the C library), and "
             f"{os.path.basename(output)} does not")
    for key, env in (("size", "MAC_SIZE"), ("min-size", "MAC_MIN_SIZE"),
                     ("stack", "MAC_STACK"), ("stack-paint", "MAC_STACK_PAINT")) + \
            tuple((k, v) for k, v, _ in MEM_PLAN):
        if key not in opts and os.environ.get(env):
            # From the environment, a stack or memory-plan option that cannot
            # apply to this program is left out with a warning, so that the
            # variables can be set for a build of mixed programs: A/UX has
            # UNIX's stack and C library, and a 68k program without the C
            # library has no start-up to make the stack (on PowerPC the cfrg
            # makes it, but the paint and the plan are the C library's).
            skip = (key in ("stack", "stack-paint") or key in MEM_KEYS) and (
                cpu == "aux" or (not uses_libc and (cpu == "68k" or key != "stack")))
            if skip:
                print(f"mac-link: warning: {env} left out for "
                      f"{os.path.basename(output or '?')}: "
                      + ("A/UX programs have UNIX's C library"
                         if cpu == "aux" and key in MEM_KEYS else
                         "A/UX programs have UNIX's stack" if cpu == "aux"
                         else "the program does not use the C library"),
                      file=sys.stderr)
                continue
            opts[key] = os.environ[env]
    memory = memory_options(opts, cpu)
    libs = []
    if uses_libc:
        if bundled_clib:
            libdir = support
        else:
            libdir = os.path.join(CLIB, "m68k" if cpu == "68k" else "ppc")
        names = ["libmacos.a", "libc.a", "libmacrt.a"]
        if os.environ.get("MAC_LIBC_CONSOLE", "window") != "file":
            names.insert(0, "libmacconsole.a")
        libs = [os.path.join(libdir, n) for n in names]
        missing = [p for p in libs if not os.path.exists(p)]
        if missing:
            fail(f"no {missing[0]}: build the C library with build.sh in "
                 f"{os.path.dirname(libdir)}, or set MAC_CLIB")
        if not os.environ.get("MAC_CLIB_ANY"):
            check_clib(libdir)
    if wants_unwind and cpu != "aux":
        # LLVM's libunwind, before the C library it calls.
        if UNWIND:
            unwind = os.path.join(UNWIND, "m68k" if cpu == "68k" else "ppc",
                                  "libunwind.a")
        elif bundled_clib:
            unwind = os.path.join(support, "libunwind.a")
        else:
            unwind = os.path.join(CLIB, "m68k" if cpu == "68k" else "ppc",
                                  "libunwind.a")
        if not os.path.exists(unwind):
            fail(f"no {unwind}: the program unwinds on panic; build "
                 "libunwind.a with rust-std/clib/build.sh, or set MAC_UNWIND")
        libs.insert(0, unwind)

    with tempfile.TemporaryDirectory(prefix="mac-link-") as tmp:
        files = []
        if cpu == "68k":
            # The start code has to be the first bytes of the program.
            start = os.path.join(tmp, "start.o")
            # A toolchain has it assembled in advance; else clang assembles
            # the SDK's start.S. With -DMAC_LIBC it calls the C library's
            # __crt_main, not main.
            prebuilt = support and os.path.join(
                support, "start-libc.o" if uses_libc else "start.o")
            if prebuilt and os.path.isfile(prebuilt) and \
                    "MAC_CLANG" not in os.environ:
                start = prebuilt
            else:
                if not os.path.exists(CLANG):
                    fail(f"no clang at {CLANG} (set MAC_CLANG)")
                r = subprocess.run(
                    [CLANG, f"--target={CPUS[cpu]['triple']}", "-c"] +
                    (["-DMAC_LIBC"] if uses_libc else []) +
                    [os.path.join(LINK, "start.S"), "-o", start],
                    capture_output=True, text=True)
                if r.returncode:
                    fail("assembling the SDK's start.S:\n" + r.stderr)
            files.append(start)
        found = []                  # resources, in the link line's order
        for n, p in enumerate(inputs):
            if p.endswith(".o"):
                files.append(p)
                blob = open(p, "rb").read()
                if is_object(blob, cpu):
                    found += embedded_resources(blob, cpu, os.path.basename(p))
            else:
                copy = objects_only(p, cpu, tmp, n, found)
                if copy:
                    files.append(copy)
        # The C library after everything rustc gives, in the SDK's order.
        files += libs

        # cargo links to name-<hash> and then links that to name.
        plain = re.sub(r"-[0-9a-f]{16}$", "", output)
        if cpu == "aux":
            link_for_aux(output, plain, files, found, opts)
            return
        name = opts.get("name") or os.path.basename(plain)
        linked = os.path.join(tmp, "linked.bin")
        cmd = [sys.executable, "-I", os.path.join(LINK, CPUS[cpu]["linker"])]
        if cpu == "ppc" and os.environ.get("MAC_PEF_LD"):
            # lld's PEF linker, which takes peflink.py's command line.
            cmd = [os.environ["MAC_PEF_LD"], "--verbose",
                   "--imports", os.path.join(LINK, "imports.json")]
        elif cpu == "68k" and os.environ.get("MAC_CODE_LD"):
            # lld's 68k linker, which takes codelink.py's command line.
            cmd = [os.environ["MAC_CODE_LD"], "--verbose"]
        if cmd[0] != sys.executable and DEBUG_FILE:
            # The symbols and the debug information, for a debugger on this
            # computer: nothing of them goes into the program.
            cmd += ["--debug-file",
                    beside_program(plain, DEBUG_SUFFIX[cpu])]
        cmd += ["-o", linked, "--name", name,
               "--creator", opts.get("creator", "????"),
               "--type", opts.get("type", "APPL")]
        cmd += memory
        # A SIZE resource that the program defines itself replaces the
        # linker's (below); the memory plan records its sizes.
        own_size = program_size(found) if uses_libc else None
        if own_size:
            cmd += ["--program-size", own_size]
        if uses_libc and cpu == "ppc":
            cmd += ["--entry", "__crt_main"]
        cmd += files
        if VERBOSE:
            print("mac-link:", " ".join(cmd), file=sys.stderr)
        r = subprocess.run(cmd, capture_output=True, text=True)
        if r.returncode:
            sys.stderr.write(r.stdout + r.stderr)
            sys.exit(r.returncode or 1)
        summary = r.stdout.strip().replace(linked, os.path.basename(plain))
        sys.stderr.write(r.stderr)
        name, ftype, creator, data, rsrc = macres.read_macbinary(
            open(linked, "rb").read())

    # Add the program's resources. The linker's own (cfrg, CODE, SIZE) stay,
    # except for a SIZE resource that the program defines itself.
    resources = {(t, i): (a, n, b) for t, i, a, n, b in read_fork(rsrc)}
    own = {}
    for rtype, rid, attrs, res_name, body in found:
        key = (rtype, rid)
        if rtype in (b"cfrg", b"CODE"):
            print(f"mac-link: warning: the program defines a "
                  f"{rtype.decode('mac_roman')} resource, which the linker "
                  "makes; left out", file=sys.stderr)
        elif key not in own:
            own[key] = (attrs, res_name, body)
        elif own[key] != (attrs, res_name, body):
            print(f"mac-link: warning: two definitions of "
                  f"{rtype.decode('mac_roman')} {rid}; the first on the link "
                  "line is used", file=sys.stderr)
    if any(t == b"SIZE" for t, _ in own):
        resources.pop((b"SIZE", -1), None)
    resources.update(own)
    set_high_level_events(resources, opts)
    added = len(own)
    rsrc = write_fork([(t, i, a, n, b)
                       for (t, i), (a, n, b) in resources.items()])

    # The .bin file goes where the program ends up.
    with open(beside_program(plain, ".bin"), "wb") as f:
        f.write(macres.macbinary(name, ftype, creator, data, rsrc))
    # The same as a Mac file: both forks, and the type and creator.
    if os.path.exists(output):
        os.remove(output)
    with open(output, "wb") as f:
        f.write(data)
    try:
        with open(output + "/..namedfork/rsrc", "wb") as f:
            f.write(rsrc)
        set_finder_info(output, ftype + creator + bytes(24))
    except OSError as e:
        print(f"mac-link: warning: {output} has no resource fork ({e}); "
              f"use the .bin file", file=sys.stderr)
    os.chmod(output, 0o755)
    if VERBOSE or os.environ.get("MAC_LINK_SUMMARY"):
        print(f"mac-link: {summary}; {added} resources from the program",
              file=sys.stderr)


if __name__ == "__main__":
    main()
