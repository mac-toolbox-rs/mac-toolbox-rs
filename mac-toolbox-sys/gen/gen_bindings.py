#!/usr/bin/env python3
"""Generate the Toolbox bindings of mac-toolbox-sys from the clang-retro Mac SDK.

    python3 gen/gen_bindings.py --sdk ../../clang-retro-mac-sdk --out src/generated.rs

The SDK's defs/*.yaml describe the Toolbox: types, constants, structures,
low-memory globals and calls, with the trap word (and registers or selector)
of every call on 68k. tools/link/imports.json lists what the PowerPC shared
libraries export. From them this writes --out, and the pieces it includes in
the folder of the same name beside it, with:

  - types and structures, laid out as on a Mac (2-byte alignment unless a
    structure is marked `align: power`), with a compile-time size check for
    every structure whose size the SDK gives;
  - constants, for every enumerator whose value can be worked out here;
  - on PowerPC, an import for each call the shared libraries export
    (symbol __imp_<name>, which the SDK's peflink resolves);
  - on 68k, an inline function for each call that has a trap: it pushes the
    arguments as a Pascal caller does, or loads the registers, and emits the
    trap words;
  - accessors for the low-memory globals.

Calls it cannot make on a CPU are left out for that CPU; --report lists them.
With --outline every 68k function is compiled even when nothing calls it,
which checks the assembly of all of them (a check build, not for use).
"""
import argparse
import collections
import glob
import json
import os
import re
import sys

import yaml

FILTER = "cincludes"

KEYWORDS = {
    "as", "async", "await", "box", "break", "const", "continue", "crate", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override",
    "priv", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
    "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield", "abstract", "become", "do",
}

# C type words -> (Rust type, size, kind). Kinds: i (signed), u (unsigned),
# f (float), b (bool), v (void); elsewhere also p (pointer), q (pointer to
# code), s (structure or union), a (array).
BUILTIN = {
    "void": ("c_void", 0, "v"),
    "char": ("c_char", 1, "i"),
    "signed char": ("i8", 1, "i"),
    "unsigned char": ("u8", 1, "u"),
    "short": ("i16", 2, "i"),
    "short int": ("i16", 2, "i"),
    "signed short": ("i16", 2, "i"),
    "unsigned short": ("u16", 2, "u"),
    "int": ("i32", 4, "i"),
    "signed": ("i32", 4, "i"),
    "signed int": ("i32", 4, "i"),
    "unsigned": ("u32", 4, "u"),
    "unsigned int": ("u32", 4, "u"),
    "long": ("i32", 4, "i"),
    "long int": ("i32", 4, "i"),
    "signed long": ("i32", 4, "i"),
    "unsigned long": ("u32", 4, "u"),
    "long long": ("i64", 8, "i"),
    "unsigned long long": ("u64", 8, "u"),
    "float": ("f32", 4, "f"),
    "double": ("f64", 8, "f"),
    "bool": ("bool", 1, "b"),
    "_Bool": ("bool", 1, "b"),
    "int8_t": ("i8", 1, "i"), "uint8_t": ("u8", 1, "u"),
    "int16_t": ("i16", 2, "i"), "uint16_t": ("u16", 2, "u"),
    "int32_t": ("i32", 4, "i"), "uint32_t": ("u32", 4, "u"),
    "int64_t": ("i64", 8, "i"), "uint64_t": ("u64", 8, "u"),
    "size_t": ("u32", 4, "u"),
}

# Types this crate fixes itself, in place of the SDK's definition.
#   Boolean, Style, OSType, ResType: unsigned, as in Apple's headers.
#   Point: the four bytes as one integer (v in the high half), which is how a
#     Point travels as a parameter on both CPUs (for a result, see `ppc`).
#   ProcPtr: a pointer to code.
TYPE_OVERRIDES = {
    "Boolean": ("u8", 1, "u"),
    "Style": ("u8", 1, "u"),
    "OSType": ("u32", 4, "u"),
    "ResType": ("u32", 4, "u"),
    "Point": ("u32", 4, "u"),
    "ProcPtr": ("::core::option::Option<unsafe extern \"C\" fn() -> c_long>", 4, "q"),
}

# PowerPC: calls src/ot_glue.rs defines, as Apple's Open Transport client
# library did, around the shared library's ...Priv calls.
PPC_OWN = {"InitOpenTransport", "CloseOpenTransport", "OTOpenEndpoint", "OTCloseProvider",
           "OTOpenInternetServices"}

# 68k: calls the SDK's headers write in C. The same code, in Rust.
M68K_BODIES = {
    "HLockHi": "MoveHHi(h); HLock(h);",
    "GetCaretTime": "*(0x2F4 as *const LONGINT)",
    "GetDblTime": "*(0x2F0 as *const LONGINT)",
    "GetWindowPort": "w as CGrafPtr",
    "MemError": "*(0x220 as *const OSErr)",
    "GetDateTime": "*mactimepointer = *(0x20C as *const ULONGINT);",
    "SetPortWindowPort": "SetPort(win as GrafPtr);",
    "GetIndString": """\
        let s = s as *mut u8;
        *s = 0;
        let h = GetResource(0x5354_5223, sid);     // 'STR#'
        if h.is_null() || (*h).is_null() { return; }
        let mut p = *h as *const u8;
        let count = *(p as *const i16);
        if index < 1 || index > count { return; }
        p = p.add(2);
        let mut i = index;
        while i > 1 { p = p.add(*p as usize + 1); i -= 1; }
        ::core::ptr::copy_nonoverlapping(p, s, *p as usize + 1);""",
}


class Unsupported(Exception):
    pass


def listify(x):
    if x is None:
        return []
    return x if isinstance(x, list) else [x]


def ident(name):
    return name + "_" if name in KEYWORDS else name


class Type:
    """A resolved C type."""
    __slots__ = ("rust", "size", "align", "kind", "elem", "count", "simple")

    def __init__(self, rust, size, align, kind, elem=None, count=None, simple=False):
        self.rust, self.size, self.align, self.kind = rust, size, align, kind
        self.elem, self.count, self.simple = elem, count, simple


class Gen:
    def __init__(self, sdk):
        self.sdk = sdk
        self.types = {}          # name -> (kind, definition, file)
        self.commons = {}
        self.dispatchers = {}
        self.functions = []      # (definition, file)
        self.lowmem = []
        self.enums = []          # (definition, file)
        self.defines = []
        self.memo = {}
        self.busy = set()
        self.consts = {}         # name -> value
        self.const_fourcc = set()
        self.aux = []            # nested member types, as Rust text
        self.tags = set()
        self.opaque_tags = set()   # structure tags with no definition
        self.report = collections.defaultdict(list)
        self.cglue = []          # 68k: C wrappers around the SDK's C glue
        # 68k: the Open Transport calls the SDK's otnative.c makes through
        # Apple's 68k Open Transport libraries. build.rs compiles that file.
        with open(os.path.join(sdk, "runtime/libc/ot68k-names.h")) as f:
            calls = f.read().split("#define OT68K_CALLS(X)")[1].split("#ifdef")[0]
        self.ot_native = set(re.findall(r"X\((\w+)\)", calls))
        self.load()
        self.fn_names = set()
        for fun, _ in self.functions:
            self.fn_names.add(fun["name"])
            self.fn_names.update(v for v in fun.get("variants") or [] if v)
        with open(os.path.join(sdk, "tools/link/imports.json")) as f:
            imports = json.load(f)
        self.imports = set()
        for lib in imports.values():
            self.imports.update(lib.get("func") or [])

    # -- definitions -----------------------------------------------------

    def load(self):
        for path in sorted(glob.glob(os.path.join(self.sdk, "defs", "*.yaml"))):
            name = os.path.splitext(os.path.basename(path))[0]
            with open(path, encoding="utf-8") as f:
                data = yaml.safe_load(f) or []
            for item in data:
                only = [x.lower() for x in listify(item.get("only-for"))]
                not_ = [x.lower() for x in listify(item.get("not-for"))]
                if (only and FILTER not in only) or FILTER in not_:
                    continue
                if str(item.get("api", "")).lower() == "carbon":
                    continue
                for key, v in item.items():
                    if key in ("only-for", "not-for", "api") or not isinstance(v, dict):
                        continue
                    if key in ("typedef", "struct", "union", "funptr"):
                        old = self.types.get(v["name"])
                        # A full definition replaces a forward declaration.
                        if old is None or (old[0] in ("struct", "union") and
                                           old[1].get("members") is None):
                            self.types[v["name"]] = (key, v, name)
                    elif key == "enum":
                        self.enums.append((v, name))
                        if v.get("name") and v["name"] not in self.types:
                            self.types[v["name"]] = ("enum", v, name)
                    elif key == "common":
                        self.commons[v["name"]] = v
                    elif key == "dispatcher":
                        self.dispatchers[v["name"]] = v
                    elif key == "function":
                        self.functions.append((v, name))
                    elif key == "lowmem":
                        self.lowmem.append((v, name))
                    elif key == "define":
                        self.defines.append((v, name))
        # A funptr declares both names, FooProcPtr and FooUPP.
        for name, (kind, v, f) in list(self.types.items()):
            if kind == "funptr":
                base = re.sub(r"(ProcPtr|UPP)$", "", name)
                for n in (base + "ProcPtr", base + "UPP"):
                    self.types.setdefault(n, ("funptr", dict(v, name=n), f))

    # -- constants -------------------------------------------------------

    def ceval(self, text):
        """The value of a C constant expression, or None."""
        if isinstance(text, bool):
            return None
        if isinstance(text, int):
            return text, False
        s = str(text).strip()
        fourcc = bool(re.fullmatch(r"'[^']{4}'", s))

        def char(m):
            v = 0
            for c in m.group(1).encode("mac_roman", "replace"):
                v = (v << 8) | c
            return str(v)
        s = re.sub(r"'((?:[^'\\]|\\.){1,4})'", char, s)
        if '"' in s or "sizeof" in s or "{" in s:
            return None
        s = re.sub(r"\b(0[xX][0-9a-fA-F]+|\d+)[uUlL]+\b", r"\1", s)
        s = re.sub(r"\b0+(\d+)\b", r"\1", s)        # no C octal in the definitions' values

        def cast(m):
            words = m.group(1).split()
            if all(w in ("unsigned", "signed", "long", "short", "int", "char") or
                   (w in self.types and w not in self.consts) or w in BUILTIN
                   for w in words):
                return ""
            return m.group(0)
        s = re.sub(r"\(\s*([A-Za-z_]\w*(?:\s+[A-Za-z_]\w*)*)\s*\)(?=\s*[\w(~'-])", cast, s)
        if not re.fullmatch(r"[\w\s()|&^~<>+\-*/%]+", s):
            return None
        s = s.replace("/", "//")
        try:
            v = eval(s, {"__builtins__": {}}, self.consts)   # noqa: S307 (the SDK's own data)
        except Exception:
            return None
        if isinstance(v, bool) or not isinstance(v, int):
            return None
        return v, fourcc

    def collect_consts(self):
        out = []
        for v, f in self.enums:
            nxt = 0
            for val in v["values"]:
                if "=" in val["name"]:
                    n, _, e = val["name"].partition("=")
                    val = dict(val, name=n.strip(), value=e.strip())
                r = self.ceval(val["value"]) if val.get("value") is not None else (nxt, False)
                if r is None:
                    self.report["constant: value not worked out"].append(val["name"])
                    nxt = None
                    continue
                if r[0] is None:
                    self.report["constant: value not worked out"].append(val["name"])
                    continue
                value, fourcc = r
                nxt = value + 1
                if val["name"] not in self.consts:
                    self.consts[val["name"]] = value
                    out.append((val["name"], value, fourcc, f))
        for v, f in self.defines:
            r = self.ceval(v.get("value"))
            if r is None or v["name"] in self.consts:
                continue
            self.consts[v["name"]] = r[0]
            out.append((v["name"], r[0], r[1], f))
        return out

    # -- types -----------------------------------------------------------

    def named(self, name):
        """The Type of a type name."""
        if name in self.memo:
            return self.memo[name]
        if name in TYPE_OVERRIDES:
            rust, size, kind = TYPE_OVERRIDES[name]
            t = Type(name, size, min(size, 2), kind, simple=kind in "iu")
        elif name in BUILTIN:
            rust, size, kind = BUILTIN[name]
            t = Type(rust, size, min(size, 2) if size else 1, kind, simple=kind in "iub")
        elif name in self.types:
            kind, v, _ = self.types[name]
            if kind == "typedef":
                if name in self.busy:
                    raise Unsupported(f"type {name} refers to itself")
                self.busy.add(name)
                try:
                    b = self.ctype(v["type"])
                finally:
                    self.busy.discard(name)
                if b.kind == "v":
                    t = Type("c_void", 0, 1, "v")
                else:
                    t = Type(name, b.size, b.align, b.kind, b.elem, b.count, b.simple)
            elif kind == "funptr":
                upp = name.endswith("UPP") and not v.get("tvector") and v.get("callconv") != "C"
                t = Type(name, 4, 2, "p" if upp else "q")
            elif kind == "enum":
                t = Type(name, 4, 2, "i", simple=True)
            else:
                size, align, simple = self.layout(name)
                t = Type(name, size, align, "s", simple=simple)
        else:
            raise Unsupported(f"unknown type {name}")
        self.memo[name] = t
        return t

    def ctype(self, text):
        """The Type of a C type as the definitions write it."""
        t = str(text).strip()
        dims = []
        while True:
            m = re.match(r"^(.*)\[([^\[\]]*)\]\s*$", t)
            if not m:
                break
            dims.insert(0, m.group(2).strip())
            t = m.group(1).strip()
        if not re.fullmatch(r"[\w\s*]+", t):
            raise Unsupported(f"type {text!r}")
        toks = re.findall(r"\w+|\*", t)
        base, stars, const, tag = [], [], False, False
        for tok in toks:
            if tok == "*":
                stars.append(const)
                const = False
            elif tok == "const":
                const = True
            elif tok in ("struct", "union"):
                tag = True
            elif tok in ("volatile", "enum", "register"):
                continue
            elif stars:
                raise Unsupported(f"type {text!r}")
            else:
                base.append(tok)
        name = " ".join(base)
        if not name:
            raise Unsupported(f"type {text!r}")
        if tag and (name not in self.types or name in self.busy):
            # A structure tag with no definition (or the tag a typedef of the
            # same name refers to): a structure nobody looks inside.
            self.tags.add(name)
            if not stars:
                raise Unsupported(f"{name} is opaque")
            inner = name + "_tag" if name in self.busy or name in self.types else name
            self.opaque_tags.add(inner)
            for c in stars:
                inner = ("*const " if c else "*mut ") + inner
            return self.arrays(Type(inner, 4, 2, "p"), dims)
        if stars:
            # A pointer needs only a name for what it points at.
            try:
                inner = self.named(name).rust
            except Unsupported:
                if name in self.types and self.types[name][0] in ("struct", "union"):
                    inner = name
                else:
                    raise
            for c in stars:
                inner = ("*const " if c else "*mut ") + inner
            ty = Type(inner, 4, 2, "p")
        else:
            ty = self.named(name)
        return self.arrays(ty, dims)

    def arrays(self, ty, dims):
        for d in reversed(dims):
            n = 0 if d == "" else self.ceval(d)
            if n is None:
                raise Unsupported(f"array size {d!r}")
            n = n if isinstance(n, int) else n[0]
            if ty.kind == "v" or ty.size is None:
                raise Unsupported(f"array of {ty.rust}")
            ty = Type(f"[{ty.rust}; {n}]", ty.size * n, ty.align, "a", ty, n, ty.simple)
        return ty

    def flat_members(self, members):
        out = []
        for m in members or []:
            if m.get("common"):
                out += self.flat_members(self.commons[m["common"]]["members"])
                continue
            name = str(m.get("name") or "").strip()
            mm = re.fullmatch(r"(\w+)\s*((?:\[[^\]]*\])+)", name)
            if mm and m.get("type"):
                m = dict(m, name=mm.group(1), type=str(m["type"]) + mm.group(2))
            elif not name:
                m = dict(m, name=f"anon{len(out)}")
            out.append(m)
        return out

    def layout(self, name):
        """Size and alignment of a structure or union, and whether all its
        fields are plain integers. Raises Unsupported if a field has no type
        here; the structure is then opaque."""
        kind, v, _ = self.types[name]
        if v.get("members") is None:
            raise Unsupported(f"{name} is opaque")
        if name in self.busy:
            raise Unsupported(f"{name} contains itself")
        self.busy.add(name)
        try:
            return self.layout_members(kind, v, name)
        finally:
            self.busy.discard(name)

    def layout_members(self, kind, v, name):
        power = v.get("align") == "power"
        size, align, simple, natural = 0, 1, kind == "struct", 1
        for m in self.flat_members(v["members"]):
            if "bits" in m or ":" in str(m.get("name", "")):
                raise Unsupported(f"{name} has bit fields")
            sub = m.get("struct") or m.get("union")
            if sub:
                s, a, sm = self.layout_members(
                    "struct" if m.get("struct") else "union",
                    {"members": sub, "align": v.get("align")}, f"{name}.{m['name']}")
            else:
                t = self.ctype(m["type"])
                if t.kind == "v":
                    raise Unsupported(f"{name}.{m['name']} is void")
                s, a, sm = t.size, t.align, t.simple
                if power:
                    a = self.power_align(t)
            if not power:
                a = min(a, 2)
            align = max(align, a)
            natural = max(natural, a)
            if kind == "union":
                size = max(size, s)
            else:
                size = (size + a - 1) // a * a + s
            simple = simple and sm
        if not power:
            align = 2
        size = (size + align - 1) // align * align
        self.byte_only = natural == 1 and not power
        return size, align, simple

    def power_align(self, t):
        while t.kind == "a":
            t = t.elem
        if t.kind == "s":
            return t.align
        return min(t.size, 4) or 1

    def emit_members(self, kind, v, name, out, opaque_ok=True):
        """Write a structure or union. Gives False when it has to be opaque."""
        try:
            fields = []
            for m in self.flat_members(v["members"]):
                sub = m.get("struct") or m.get("union")
                if sub:
                    sk = "struct" if m.get("struct") else "union"
                    sname = f"{name}_{m['name']}"
                    self.emit_members(sk, {"members": sub, "align": v.get("align")},
                                      sname, self.aux, opaque_ok=False)
                    fields.append((m["name"], sname, None))
                else:
                    fields.append((m["name"], self.ctype(m["type"]).rust, m.get("comment")))
            size, align, simple = self.layout_members(kind, v, name)
            byte_only = self.byte_only
            if not fields:
                raise Unsupported("no fields")
        except Unsupported as e:
            if not opaque_ok:
                raise
            self.report[f"structure left opaque: {e}"].append(name)
            return False
        power = v.get("align") == "power"
        out.append("#[repr(C)]" if power else "#[repr(C, packed(2))]")
        derive = "Clone, Copy"
        if simple and kind == "struct":
            derive = "Debug, Clone, Copy, PartialEq, Eq"
        out.append(f"#[derive({derive})]")
        out.append(f"pub {kind} {name} {{")
        seen = set()
        for fname, ftype, comment in fields:
            fname = ident(fname)
            while fname in seen:
                fname += "_"
            seen.add(fname)
            if comment:
                out.append("    /// " + " ".join(str(comment).split()))
            out.append(f"    pub {fname}: {ftype},")
        if byte_only:
            # A structure of bytes is still aligned to 2, and so even in size.
            out.append("    pub _align: [u16; 0],")
        out.append("}")
        out.append(f"impl Default for {name} {{")
        out.append("    #[inline]")
        out.append("    fn default() -> Self { unsafe { ::core::mem::zeroed() } }")
        out.append("}")
        want = v.get("size")
        if isinstance(want, int):
            if want != size:
                self.report["structure size differs from the SDK's"].append(
                    f"{name} ({size}, SDK {want})")
            else:
                out.append(f"#[cfg(target_pointer_width = \"32\")]")
                out.append(f"const _: () = assert!(::core::mem::size_of::<{name}>() == {want});")
        return True

    def emit_types(self, out):
        for name, (rust, _, _) in TYPE_OVERRIDES.items():
            out.append(f"pub type {name} = {rust};")
        out.append("")
        for name, (kind, v, f) in list(self.types.items()):
            if name in TYPE_OVERRIDES:
                continue
            if kind == "typedef":
                try:
                    t = self.ctype(v["type"])
                except Unsupported as e:
                    self.report[f"type left out: {e}"].append(name)
                    continue
                if t.rust == name:
                    continue
                out.append(f"pub type {name} = {t.rust};")
            elif kind == "enum":
                out.append(f"pub type {name} = i32;")
            elif kind == "funptr":
                self.emit_funptr(name, v, out)
            else:
                if v.get("comment"):
                    for line in str(v["comment"]).strip().splitlines():
                        out.append("/// " + line.strip())
                ok = v.get("members") is not None and self.emit_members(kind, v, name, out)
                if not ok:
                    if v.get("members") is None:
                        self.report["structure with no fields in the SDK (opaque)"].append(name)
                    size = v.get("size") if isinstance(v.get("size"), int) else 0
                    out.append("#[repr(C)]")
                    out.append("#[derive(Clone, Copy)]")
                    out.append(f"pub struct {name} {{ _opaque: [u8; {size}] }}")
            out.append("")
        out += self.aux

    def emit_funptr(self, name, v, out):
        """A callback type. The Toolbox calls a program's function with the
        Pascal convention on 68k and the C one on PowerPC, which is what
        `extern "pascal"` means on each. A ...UPP is what the Toolbox takes:
        on PowerPC a routine descriptor that says how to call the function,
        on 68k the function itself."""
        base = re.sub(r"(ProcPtr|UPP)$", "", name)
        c = v.get("callconv") == "C"
        args = [dict(a, name=a.get("name") or f"arg{i}")
                for i, a in enumerate(v.get("args") or [])]
        why = None
        try:
            _, types, ret = self.signature(v, args)
            if any(a.get("register") for a in args) or v.get("returnreg"):
                why = "arguments in registers"
            elif any(t is None for t in types):
                why = "variable arguments"
            elif not c and (any(t.kind == "f" for t in types) or
                            (ret is not None and (ret.kind == "f" or ret.size > 4))):
                why = "a floating-point value or a result of more than 4 bytes"
        except Unsupported as e:
            why = str(e)
        upp = name.endswith("UPP") and not v.get("tvector") and not c
        if why:
            self.report[f"callback type left untyped: {why}"].append(name)
            out.append(f"pub type {name} = {'UniversalProcPtr' if upp else 'ProcPtr'};")
            return
        if upp:
            out.append(f"pub type {name} = UniversalProcPtr;")
            def enc(t):
                return 0 if t is None or not t.size else (3 if t.size >= 4 else t.size)
            info = enc(ret) << 4
            for i, t in enumerate(types):
                info |= enc(t) << (6 + 2 * i)
            if f"New{base}UPP" in self.fn_names or f"Dispose{base}UPP" in self.fn_names:
                return
            out += [
                f"/// How a `{base}ProcPtr` is called, for `NewRoutineDescriptor`.",
                f"pub const upp{base}ProcInfo: ProcInfoType = 0x{info:08X};",
                f"/// What the Toolbox takes for a `{base}ProcPtr`: a routine descriptor on",
                "/// PowerPC (dispose of it with the function below), the function itself on 68k.",
                "#[inline]",
                f"pub unsafe fn New{base}UPP(userRoutine: {base}ProcPtr) -> {name} {{",
                "    #[cfg(target_arch = \"m68k\")]",
                f"    {{ ::core::mem::transmute::<{base}ProcPtr, {name}>(userRoutine) }}",
                "    #[cfg(not(target_arch = \"m68k\"))]",
                f"    {{ NewRoutineDescriptor(::core::mem::transmute::<{base}ProcPtr, ProcPtr>(userRoutine), upp{base}ProcInfo, 1) }}",
                "}",
                "#[inline]",
                f"pub unsafe fn Dispose{base}UPP(userUPP: {name}) {{",
                "    #[cfg(not(target_arch = \"m68k\"))]",
                "    DisposeRoutineDescriptor(userUPP);",
                "    #[cfg(target_arch = \"m68k\")]",
                "    let _ = userUPP;",
                "}",
            ]
            return
        r = f" -> {ret.rust}" if ret is not None else ""
        abi = "C" if c else "pascal"
        sig = ", ".join(t.rust for t in types)
        out.append(f"pub type {name} = ::core::option::Option<unsafe extern \"{abi}\" fn({sig}){r}>;")
        if v.get("tvector") and name.endswith("UPP") and f"New{base}UPP" not in self.fn_names:
            out += [
                "/// Called directly on both CPUs: the function itself.",
                "#[inline]",
                f"pub unsafe fn New{base}UPP(userRoutine: {base}ProcPtr) -> {name} {{ userRoutine }}",
                "#[inline]",
                f"pub unsafe fn Dispose{base}UPP(userUPP: {name}) {{ let _ = userUPP; }}",
            ]

    # -- calls -----------------------------------------------------------

    def trap_words(self, fun, trapbits):
        if fun.get("m68k-inline"):
            return list(fun["m68k-inline"])
        words = []
        if fun.get("dispatcher"):
            d = self.dispatchers[fun["dispatcher"]]
            sel = int(fun["selector"])
            loc = d.get("selector-location", "")
            small = -128 <= sel <= 127
            if loc in ("D0W", "D0<0xFF>", "D0<0xF>"):
                words += [0x7000 | (sel & 0xFF)] if small else [0x303C, sel & 0xFFFF]
            elif loc in ("D0L", "D0<0xFFFFFF>"):
                words += [0x7000 | (sel & 0xFF)] if small else \
                    [0x203C, (sel >> 16) & 0xFFFF, sel & 0xFFFF]
            elif loc.startswith("StackW"):
                words += [0x3F3C, sel & 0xFFFF]
            elif loc == "StackL":
                words += [0x2F3C, (sel >> 16) & 0xFFFF, sel & 0xFFFF]
            elif loc == "TrapBits":
                trapbits |= sel
            words.append((fun.get("trap") or d["trap"]) | trapbits)
        elif fun.get("trap"):
            words.append(fun["trap"] | trapbits)
        return words

    def signature(self, fun, args):
        """Rust parameters and return type; arrays decay to pointers."""
        params, types = [], []
        for a in args:
            if a["type"] == "...":
                params.append("...")
                types.append(None)
                continue
            t = self.ctype(a["type"])
            if t.kind == "a":
                const = str(a["type"]).strip().startswith("const")
                t = Type(("*const " if const else "*mut ") + t.elem.rust, 4, 2, "p")
            if t.kind == "v":
                raise Unsupported("void argument")
            params.append(f"{ident(a['name'])}: {t.rust}")
            types.append(t)
        ret = None
        if fun.get("return") and str(fun["return"]).strip() != "void":
            ret = self.ctype(fun["return"])
            if ret.kind == "v":
                ret = None
            elif ret.kind == "a":
                raise Unsupported("array result")
        return params, types, ret

    def ppc(self, fun, name, args, out):
        if name in PPC_OWN:
            raise Unsupported("the crate has its own (src/ot_glue.rs)")
        if name not in self.imports:
            raise Unsupported("no shared library exports it")
        params, types, ret = self.signature(fun, args)
        variadic = "..." in params
        link = f'#[cfg_attr(target_arch = "powerpc", link_name = "__imp_{name}")]'
        if ret is not None and not variadic and self.is_point(fun["return"]):
            # By value a Point is one integer, but it is a structure in C, and
            # PowerPC gives a structure back through a hidden first parameter.
            names = ", ".join(["__r.as_mut_ptr()"] + [ident(a["name"]) for a in args])
            out += [
                self.doc,
                "#[cfg(not(target_arch = \"m68k\"))]",
                "#[inline(always)]",
                f"pub unsafe fn {name}({', '.join(params)}) -> {ret.rust} {{",
                f"    extern \"C\" {{ {link} fn {name}({', '.join(['__r: *mut ' + ret.rust] + params)}); }}",
                f"    let mut __r = ::core::mem::MaybeUninit::<{ret.rust}>::uninit();",
                f"    {name}({names});",
                "    __r.assume_init()",
                "}",
            ]
        elif ret is not None and ret.kind in "iub" and ret.size < 4 and not variadic:
            # The caller sees only the low bits of a short result: the
            # Toolbox does not promise the rest of the register.
            conv = "__r as u8 != 0" if ret.kind == "b" else f"__r as {ret.rust}"
            names = ", ".join(ident(a["name"]) for a in args)
            out += [
                self.doc,
                "#[cfg(not(target_arch = \"m68k\"))]",
                "#[inline(always)]",
                f"pub unsafe fn {name}({', '.join(params)}) -> {ret.rust} {{",
                f"    extern \"C\" {{ {link} fn {name}({', '.join(params)}) -> u32; }}",
                f"    let __r = {name}({names});",
                f"    {conv}",
                "}",
            ]
        else:
            r = f" -> {ret.rust}" if ret is not None else ""
            out += [
                "#[cfg(not(target_arch = \"m68k\"))]",
                "extern \"C\" {",
                "    " + self.doc,
                f"    {link} pub fn {name}({', '.join(params)}){r};",
                "}",
            ]

    @staticmethod
    def to_bits(expr, t, wide=False):
        """An expression for the bits of a value, as an unsigned integer."""
        if t.kind == "p":
            return f"{expr} as usize as u32"
        if t.size == 4 and t.kind not in "iu":
            return f"::core::mem::transmute::<{t.rust}, u32>({expr})"
        if t.kind not in "iub":
            raise Unsupported(f"argument of {t.size} bytes ({t.rust})")
        if t.size == 4:
            return f"{expr} as u32"
        if wide:
            return f"{expr} as i32 as u32" if t.kind == "i" else f"{expr} as u32"
        return f"{expr} as u{t.size * 8}"

    @staticmethod
    def from_bits(expr, t):
        if t.kind == "p":
            return f"{expr} as usize as {t.rust}"
        if t.size == 4 and t.kind not in "iu":
            return f"::core::mem::transmute::<u32, {t.rust}>({expr})"
        if t.kind == "b":
            return f"{expr} != 0"
        if t.kind not in "iu":
            raise Unsupported(f"result of {t.size} bytes ({t.rust})")
        return f"{expr} as {t.rust}"

    def m68k(self, fun, name, args, trapbits, out, outline):
        if fun.get("m68k") == "none":
            raise Unsupported("the SDK marks it as not for 68k")
        params, types, ret = self.signature(fun, args)
        if "..." in params:
            raise Unsupported("variable arguments")
        self.cur_return = fun.get("return")
        r = f" -> {ret.rust}" if ret is not None else ""
        attr = "#[inline(never)]" if outline else "#[inline(always)]"
        head = [self.doc, "#[cfg(target_arch = \"m68k\")]", attr,
                f"pub unsafe fn {name}({', '.join(params)}){r} {{"]
        if name in M68K_BODIES:
            body = M68K_BODIES[name].strip("\n")
            out += head + ["    " + l.strip() for l in body.splitlines()] + ["}"]
            return
        macro = fun.get("inline") and str(fun.get("noinline", "")).lower() != "m68k"
        if macro or fun.get("m68k-body"):
            body = self.m68k_c(name, args, types, ret)
            out += [self.doc, "///", "/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).",
                    "#[cfg(target_arch = \"m68k\")]", "#[inline(never)]" if outline else "#[inline]",
                    f"pub unsafe fn {name}({', '.join(params)}){r} {{"]
            out += ["    " + l for l in body] + ["}"]
            return
        if fun.get("m68k-pbtrap"):
            out += head + ["    " + l for l in self.m68k_block(fun, args, types, ret)] + ["}"]
            return
        words = self.trap_words(fun, trapbits)
        if not words and name in self.ot_native:
            body = self.m68k_c(name, args, types, ret)
            out += [self.doc, "///",
                    "/// On 68k this is the SDK's code for the call (`otnative.c`, through",
                    "/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and",
                    "/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.",
                    "#[cfg(target_arch = \"m68k\")]", "#[inline(never)]" if outline else "#[inline]",
                    f"pub unsafe fn {name}({', '.join(params)}){r} {{"]
            out += ["    " + l for l in body] + ["}"]
            return
        if not words and self.file.startswith("OpenTransport"):
            # The rest of Open Transport on 68k is glue in Apple's static
            # libraries, which neither this crate nor the SDK's native form
            # has. The calls are here so that one program compiles for both
            # CPUs; they fail with kOTNotFoundErr.
            if ret is None:
                value = ""
            elif ret.kind == "p":
                value = f"0usize as {ret.rust}"
            elif ret.kind in "iu":
                value = f"-3201i32 as {ret.rust}" if ret.size == 4 else f"0 as {ret.rust}"
            elif ret.kind == "b":
                value = "false"
            else:
                value = "::core::mem::zeroed()"
            names = "".join(ident(a["name"]) + ", " for a in args)
            out += [self.doc, "///", "/// Not available on 68k: this stub fails with `kOTNotFoundErr`.",
                    "#[cfg(target_arch = \"m68k\")]", "#[inline]",
                    f"pub unsafe fn {name}({', '.join(params)}){r} {{",
                    f"    let _ = ({names});" if names else "", f"    {value}", "}"]
            self.report["68k: Open Transport call, a stub that fails"].append(name)
            return
        if not words:
            raise Unsupported("no trap (library glue on 68k)")
        regs = any(a.get("register") for a in args) or fun.get("returnreg")
        if regs:
            body = self.m68k_registers(fun, args, types, ret, words)
        else:
            body = self.m68k_stack(args, types, ret, words)
        out += head + ["    " + l for l in body] + ["}"]

    def c_type(self, text):
        """A type as the SDK's C headers spell it, an array as a pointer."""
        t = re.sub(r"\buint32_t\b", "unsigned long", str(text).strip())
        t = re.sub(r"\bint32_t\b", "long", t)
        m = re.match(r"^(.*?)((?:\[[^\]]*\])+)\s*$", t)
        if m:
            if m.group(2).count("[") > 1:
                raise Unsupported(f"type {text!r}")
            t = m.group(1).strip() + " *"
        return t

    def is_point(self, text):
        """Point (a structure in C, an integer here) under any typedef."""
        t = re.sub(r"^const\s+", "", str(text).strip())
        for _ in range(8):
            if t == "Point":
                return True
            kind, v, _f = self.types.get(t, (None, None, None))
            if kind != "typedef":
                return False
            t = str(v["type"]).strip()
        return False

    def m68k_c(self, name, args, types, ret):
        """A call the SDK implements in C for 68k (in its headers, as an
        inline function or a macro). src/glue68k.c wraps each in a function
        that both compilers call the same way: every argument and the result
        is a 32-bit integer, and a structure travels by address."""
        def scalar(text, t):
            return t.kind in "pq" or (t.kind in "iub" and t.size <= 4
                                      and not self.is_point(text))
        cargs, rargs = [], []
        for i, (a, t) in enumerate(zip(args, types)):
            ct, n = self.c_type(a["type"]), ident(a["name"])
            if self.ctype(a["type"]).kind == "a":      # an array type by name
                cargs.append(f"(void *)_a{i}")
                rargs.append(self.to_bits(n, t))
            elif scalar(a["type"], t):
                cargs.append(f"({ct})_a{i}")
                rargs.append(self.to_bits(n, t, wide=True))
            else:
                cargs.append(f"*({ct} *)_a{i}")
                rargs.append(f"&{n} as *const {t.rust} as usize as u32")
        call = f"{name}({', '.join(cargs)})"
        cparams = [f"long _a{i}" for i in range(len(args))]
        rparams = [f"_a{i}: u32" for i in range(len(args))]
        sym = f"__mtb_{name}"
        if ret is None:
            chead, cbody = "void", f"{call};"
            body = [f"extern \"C\" {{ fn {sym}({', '.join(rparams)}); }}",
                    f"{sym}({', '.join(rargs)});"]
        elif scalar(self.cur_return, ret):
            chead, cbody = "long", f"return (long)({call});"
            body = [f"extern \"C\" {{ fn {sym}({', '.join(rparams)}) -> u32; }}",
                    f"let __r = {sym}({', '.join(rargs)});",
                    self.from_bits("__r" if ret.size == 4 else f"(__r as u{ret.size * 8})", ret)]
        else:
            ct = self.c_type(self.cur_return)
            cparams.insert(0, "long _r")
            rparams.insert(0, "_r: u32")
            chead, cbody = "void", f"*({ct} *)_r = {call};"
            body = [f"extern \"C\" {{ fn {sym}({', '.join(rparams)}); }}",
                    f"let mut __r = ::core::mem::MaybeUninit::<{ret.rust}>::uninit();",
                    f"{sym}({', '.join(['__r.as_mut_ptr() as usize as u32'] + rargs)});",
                    "__r.assume_init()"]
        self.cglue.append((name, f"{chead} {sym}({', '.join(cparams) or 'void'}) {{ {cbody} }}"))
        return body

    def m68k_block(self, fun, args, types, ret):
        """A call that takes its arguments as a block in memory, laid out
        like Pascal arguments on the stack under a selector word, with A0
        pointing at the block (the Communications Toolbox dispatcher)."""
        trap, sel = fun["m68k-pbtrap"]
        fields, inits = ["sel: u16"], [f"sel: 0x{sel & 0xFFFF:04X}"]
        for i, (a, t) in reversed(list(enumerate(zip(args, types)))):
            if t.size not in (1, 2, 4):
                raise Unsupported(f"argument of {t.size} bytes ({t.rust})")
            fields.append(f"a{i}: u{t.size * 8}")
            inits.append(f"a{i}: {self.to_bits(ident(a['name']), t)}")
            if t.size == 1:         # a byte is the high byte of a word
                fields.append(f"p{i}: u8")
                inits.append(f"p{i}: 0")
        if ret is not None and ret.size not in (1, 2, 4):
            raise Unsupported(f"result of {ret.size} bytes")
        body = [
            "#[repr(C, packed)]",
            f"struct __Pb {{ {', '.join(fields)} }}",
            f"let mut __pb = __Pb {{ {', '.join(inits)} }};",
            "let __r: u32;",
            "::core::arch::asm!(",
            f"    \".short 0x{trap & 0xFFFF:04X}\",",
            "    inout(\"a0\") &mut __pb as *mut __Pb => _,",
            "    lateout(\"d0\") __r,",
            "    lateout(\"d1\") _, lateout(\"d2\") _, lateout(\"a1\") _,",
            ");",
        ]
        if ret is None:
            body.append("let _ = __r;")
        else:
            body.append(self.from_bits("__r" if ret.size == 4 else f"(__r as u{ret.size * 8})", ret))
        return body

    def m68k_stack(self, args, types, ret, words):
        """A Pascal call: room for the result, the arguments left to right,
        the trap, which removes the arguments, then the result."""
        lines, operands, body = [], [], []
        if ret is not None:
            if ret.size not in (1, 2, 4):
                raise Unsupported(f"result of {ret.size} bytes")
            lines.append("clr.l -(%sp)" if ret.size == 4 else "clr.w -(%sp)")
        block = len(args) > 6
        for i, (a, t) in enumerate(zip(args, types)):
            if t.size not in (1, 2, 4):
                raise Unsupported(f"argument of {t.size} bytes ({t.rust})")
            sfx = {1: "b", 2: "w", 4: "l"}[t.size]
            if block:
                # With many arguments the registers run out: push them from a
                # block of long words, each value at the end of its long word.
                lines.append(f"move.{sfx} ({i * 4 + 4 - t.size},%a0), -(%sp)")
            else:
                lines.append(f"move.{sfx} {{a{i}}}, -(%sp)")
                cls = "reg_data" if t.size == 1 else "reg"
                operands.append(f"a{i} = in({cls}) {self.to_bits(ident(a['name']), t)},")
        if block:
            vals = ", ".join(self.to_bits(ident(a["name"]), t, wide=True)
                             for a, t in zip(args, types))
            body.append(f"let __a: [u32; {len(args)}] = [{vals}];")
        lines.append(".short " + ", ".join("0x%04X" % (w & 0xFFFF) for w in words))
        if ret is not None:
            # A byte result is the high byte of its word on the stack.
            lines.append("move.l (%sp)+, %d0" if ret.size == 4 else "move.w (%sp)+, %d0")
            body.append("let __r: u32;" if ret.size == 4 else "let __r: u16;")
            operands.append("lateout(\"d0\") __r,")
        else:
            operands.append("lateout(\"d0\") _,")
        operands.append("inout(\"a0\") __a.as_ptr() => _," if block else "lateout(\"a0\") _,")
        operands.append("lateout(\"d1\") _, lateout(\"d2\") _, lateout(\"a1\") _,")
        body.append("::core::arch::asm!(")
        body += [f"    \"{l}\"," for l in lines]
        body += ["    " + o for o in operands]
        body.append(");")
        if ret is not None:
            body.append(self.from_bits("((__r >> 8) as u8)" if ret.size == 1 else "__r", ret))
        return body

    def m68k_registers(self, fun, args, types, ret, words):
        """A register-based trap (most Operating System traps)."""
        ins, outs, pre, post = {}, {}, [], []
        rr = fun.get("returnreg")
        boolean_d0 = rr == "D0Minus1Boolean"
        if rr:
            if ret is None:
                raise Unsupported("result register but no result")
            reg = "d0" if boolean_d0 else rr.lower()
            if not re.fullmatch(r"[ad][0-7]", reg):
                raise Unsupported(f"result in {rr}")
            if boolean_d0:
                outs[reg] = ("__r", "u32")
            else:
                if ret.size not in (1, 2, 4):
                    raise Unsupported(f"result of {ret.size} bytes")
                # A short result in an address register is read whole.
                outs[reg] = ("__r", "u32")
        elif ret is not None:
            raise Unsupported("result without a result register")
        for a, t in zip(args, types):
            r = a.get("register")
            n = ident(a["name"])
            if not r:
                raise Unsupported("some arguments in registers, some not")
            m = re.fullmatch(r"(Out|InOut)<([AD][0-7])>", r)
            if m:
                io, reg = m.group(1), m.group(2).lower()
                if t.kind != "p" or not t.rust.startswith("*mut "):
                    raise Unsupported(f"{r} argument that is not a pointer")
                pointee = self.pointee_size(a["type"])
                if pointee not in (1, 2, 4):
                    raise Unsupported(f"{r} argument of {pointee} bytes")
                bits = "u32"
                if reg in outs:
                    raise Unsupported(f"two results in {reg}")
                outs[reg] = (f"__o_{n}", bits)
                if io == "InOut":
                    pre.append(f"let __i_{n}: u32 = *({n} as *const u{pointee * 8}) as u32;")
                    ins[reg] = f"__i_{n}"
                post.append(f"if !{n}.is_null() {{ *({n} as *mut u{pointee * 8}) = "
                            f"__o_{n} as u{pointee * 8}; }}")
            elif re.fullmatch(r"[AD][0-7]", r):
                reg = r.lower()
                if t.size not in (1, 2, 4):
                    raise Unsupported(f"argument of {t.size} bytes ({t.rust})")
                if reg in ins:
                    raise Unsupported(f"two arguments in {reg}")
                ins[reg] = self.to_bits(n, t, wide=True)
            else:
                raise Unsupported(f"argument in {r}")
        for reg in list(ins) + list(outs):
            if reg not in ("d0", "d1", "d2", "d3", "d4", "d5", "d6", "d7", "a0", "a1", "a2", "a3"):
                raise Unsupported(f"register {reg}")
        if fun.get("m68k-memerr"):
            words = list(words) + [0x31C0, 0x0220]          # move.w d0,MemErr
        operands = []
        for reg in sorted(set(ins) | set(outs) | {"d0", "d1", "d2", "a0", "a1"}):
            i, o = ins.get(reg), outs.get(reg)
            if i and o:
                operands.append(f"inout(\"{reg}\") {i} => {o[0]},")
            elif i:
                operands.append(f"inout(\"{reg}\") {i} => _,")
            elif o:
                operands.append(f"lateout(\"{reg}\") {o[0]},")
            else:
                operands.append(f"lateout(\"{reg}\") _,")
        body = list(pre)
        for var, bits in outs.values():
            body.append(f"let {var}: {bits};")
        body.append("::core::arch::asm!(")
        body.append("    \".short " + ", ".join("0x%04X" % (w & 0xFFFF) for w in words) + "\",")
        body += ["    " + o for o in operands]
        body.append(");")
        body += post
        if boolean_d0:
            body.append("(__r as i32) == 0" if ret.kind == "b" else
                        f"((__r as i32) == 0) as {ret.rust}")
        elif rr:
            bits = outs["d0" if boolean_d0 else rr.lower()][1]
            if bits == "u32" and ret.size != 4:
                body.append(self.from_bits(f"(__r as u{ret.size * 8})", ret))
            else:
                body.append(self.from_bits("__r", ret))
        return body

    def pointee_size(self, text):
        t = str(text).strip()
        if not t.endswith("*"):
            # A pointer type by name: look through the typedef.
            kind, v, _ = self.types.get(t, (None, None, None))
            if kind == "typedef":
                return self.pointee_size(v["type"])
            raise Unsupported(f"cannot tell what {t} points at")
        return self.ctype(re.sub(r"^const\s+", "", t[:-1])).size

    def emit_functions(self, out, outline, only):
        done = set()
        n_ppc = n_68k = 0
        for fun, f in self.functions:
            if "ROMlib" in fun["name"]:
                continue
            variants = fun.get("variants") or [None]
            for vi, vname in enumerate(variants):
                name = vname or fun["name"]
                if name in done or (only and name not in only):
                    continue
                done.add(name)
                args = [dict(a, name=a.get("name") or f"arg{i}")
                        for i, a in enumerate(fun.get("args") or [])]
                trapbits = 0
                if vname is not None:
                    nbits = max(1, (len(variants) - 1).bit_length())
                    for b in range(nbits):
                        if vi & (1 << b):
                            m = re.match(r"TrapBit<(.*)>", args[-b - 1]["register"])
                            trapbits |= {"SYSBIT": 0x400, "CLRBIT": 0x200}.get(
                                m.group(1)) or int(m.group(1), 0)
                    args = args[:-nbits]
                seen = set()
                for a in args:
                    while a["name"] in seen:
                        a["name"] += "_"
                    seen.add(a["name"])
                text = []
                self.file = f
                words = self.trap_words(fun, trapbits) if not fun.get("m68k-inline") else []
                if len(words) == 1:
                    self.doc = f"/// `{name}` (trap `0x{words[0] & 0xFFFF:04X}`), from the SDK's `{f}`."
                else:
                    self.doc = f"/// `{name}`, from the SDK's `{f}`."
                try:
                    self.ppc(fun, name, args, text)
                    n_ppc += 1
                except Unsupported as e:
                    self.report[f"PowerPC: {e}"].append(name)
                try:
                    self.m68k(fun, name, args, trapbits, text, outline)
                    n_68k += 1
                except Unsupported as e:
                    self.report[f"68k: {e}"].append(name)
                if text:
                    out += text
                    out.append("")
        return done, n_ppc, n_68k

    def emit_lowmem(self, out, taken):
        for v, f in self.lowmem:
            name = v["name"]
            get, set_ = f"LMGet{name}", f"LMSet{name}"
            if get in taken or set_ in taken:
                continue
            try:
                t = self.ctype(v["type"])
            except Unsupported as e:
                self.report[f"low-memory global left out: {e}"].append(name)
                continue
            if not v["address"]:
                continue
            addr = "0x%04X" % v["address"]
            out.append(f"/// Low-memory global `{name}` at `{addr}`.")
            if t.kind == "a":
                out += ["#[inline(always)]",
                        f"pub unsafe fn {get}() -> *mut {t.elem.rust} {{ {addr} as *mut {t.elem.rust} }}"]
            else:
                out += ["#[inline(always)]",
                        f"pub unsafe fn {get}() -> {t.rust} {{ __lm_get({addr}) }}",
                        "#[inline(always)]",
                        f"pub unsafe fn {set_}(value: {t.rust}) {{ __lm_set({addr}, value) }}"]
            out.append("")

    def generate(self, outline=False, only=None):
        consts = self.collect_consts()
        out = [
            "// Generated by gen/gen_bindings.py from the clang-retro Mac SDK's API definitions",
            "// (defs/*.yaml, from Multiversal Interfaces) and its import table. Do not edit.",
            "",
            "pub type c_void = ::core::ffi::c_void;",
            "pub type c_char = i8;",
            "pub type c_long = i32;",
            "",
            "// ---- types ----",
            "",
        ]
        self.emit_types(out)
        out += ["", "// ---- calls ----", ""]
        funcs = []
        done, n_ppc, n_68k = self.emit_functions(funcs, outline, only)
        out += funcs
        out += [
            "// ---- low-memory globals ----",
            "",
            "// On 68k every global of two bytes or more is at an even address, which is",
            "// all the alignment the CPU and the types need. PowerPC types want more.",
            "#[inline(always)]",
            "unsafe fn __lm_get<T: Copy>(addr: usize) -> T {",
            "    #[cfg(target_arch = \"m68k\")]",
            "    { *(addr as *const T) }",
            "    #[cfg(not(target_arch = \"m68k\"))]",
            "    { ::core::ptr::read_unaligned(addr as *const T) }",
            "}",
            "#[inline(always)]",
            "unsafe fn __lm_set<T: Copy>(addr: usize, value: T) {",
            "    #[cfg(target_arch = \"m68k\")]",
            "    { *(addr as *mut T) = value }",
            "    #[cfg(not(target_arch = \"m68k\"))]",
            "    { ::core::ptr::write_unaligned(addr as *mut T, value) }",
            "}",
            "",
        ]
        self.emit_lowmem(out, done)
        # In a module of their own: at the top level a constant called `mask`
        # or `count` would capture every parameter and `let` of that name.
        out += ["// ---- constants ----", "", "pub mod consts {"]
        n_const = 0
        for name, value, fourcc, f in consts:
            if name in KEYWORDS:
                continue
            if fourcc or value > 0x7FFFFFFF:
                if not 0 <= value <= 0xFFFFFFFF:
                    self.report["constant left out: does not fit 32 bits"].append(name)
                    continue
                out.append(f"    pub const {name}: u32 = 0x{value:08X};")
            elif value < -0x80000000:
                self.report["constant left out: does not fit 32 bits"].append(name)
                continue
            else:
                out.append(f"    pub const {name}: i32 = {value};")
            n_const += 1
        out += ["}", ""]
        out += ["// ---- structures the SDK names but does not define ----", ""]
        for name in sorted(self.opaque_tags):
            out += ["#[repr(C)]", f"pub struct {name} {{ _opaque: [u8; 0] }}"]
        out.append("")
        self.counts = dict(types=len(self.types), ppc=n_ppc, m68k=n_68k, constants=n_const)
        return "\n".join(out)


# A piece ends after the item that takes it past this many bytes.
PIECE = 128 * 1024


def write_pieces(text, path):
    """Write the bindings as `path` and, in the folder of the same name beside it,
    pieces that `path` includes. rust-analyzer keeps the syntax tree of a whole
    file in memory, which for all the bindings in one file is over 100 MB.
    The pieces are not modules: each module would import the names of all others.
    """
    folder = os.path.splitext(path)[0]
    name = os.path.basename(folder)
    os.makedirs(folder, exist_ok=True)
    for old in os.listdir(folder):
        if re.fullmatch(r"part\d+\.rs", old):
            os.remove(os.path.join(folder, old))
    head, pieces, piece, size = [], 0, [], 0

    def close(indent):
        nonlocal pieces, piece, size
        if any(l.strip() for l in piece):
            with open(os.path.join(folder, f"part{pieces:02}.rs"), "w") as f:
                f.write("\n".join(piece).strip("\n") + "\n")
            head.append(f'{indent}include!("{name}/part{pieces:02}.rs");')
            pieces += 1
        piece, size = [], 0

    indent, depth = "", 0
    for line in text.split("\n"):
        if not pieces and not piece and (line.startswith("//") or not line):
            head.append(line)  # the comment at the top
            continue
        if line == "pub mod consts {":
            close("")
            head.append(line)
            indent = "    "
            continue
        if line == "}" and indent and not depth:
            close(indent)
            head.append(line)
            indent = ""
            continue
        piece.append(line[len(indent):] if line.startswith(indent) else line)
        size += len(line) + 1
        code = line.split("//")[0]
        depth += code.count("{") - code.count("}")
        # Not between an item and its attributes or its documentation.
        if size > PIECE and not depth and code.rstrip().endswith((";", "}")):
            close(indent)
    close(indent)
    with open(path, "w") as f:
        f.write("\n".join(head).rstrip("\n") + "\n")
    return pieces


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--sdk", default=os.path.join(here, "../../../clang-retro-mac-sdk"))
    ap.add_argument("--out", default=os.path.join(here, "../src/generated.rs"))
    ap.add_argument("--glue", default=os.path.join(here, "../src/glue68k.c"),
                    help="where to write the C wrappers for the SDK's 68k C glue")
    ap.add_argument("--report", help="write what was left out, and why, to this file")
    ap.add_argument("--outline", action="store_true",
                    help="68k functions are never inlined (to check their assembly)")
    ap.add_argument("--only", help="file with the names of the calls to write, one per line")
    a = ap.parse_args()
    only = None
    if a.only:
        with open(a.only) as f:
            only = {l.strip() for l in f if l.strip() and not l.startswith("#")}
    g = Gen(os.path.abspath(a.sdk))
    text = g.generate(a.outline, only)
    pieces = write_pieces(text, a.out)
    if not a.outline and not only:
        with open(a.glue, "w") as f:
            f.write("/* Generated by gen/gen_bindings.py. Do not edit.\n"
                    " *\n"
                    " * 68k only. Calls that have no trap of their own: the clang-retro Mac SDK's\n"
                    " * headers implement them in C (inline functions and macros). Each wrapper\n"
                    " * here takes its arguments and returns its result as 32-bit integers, a\n"
                    " * structure by address, so that Rust and C agree on the call. build.rs\n"
                    " * compiles this file with clang-retro's clang; the linker keeps only the\n"
                    " * wrappers a program calls.\n"
                    " */\n"
                    "#include <Multiverse.h>\n"
                    "#include <OpenTransport.h>\n"
                    "#include <OpenTransportProviders.h>\n\n")
            for name, line in g.cglue:
                f.write(line + "\n")
    c = g.counts
    print(f"{a.out} and {pieces} pieces: {c['types']} types, {c['constants']} constants, "
          f"{c['ppc']} PowerPC calls, {c['m68k']} 68k calls")
    if a.report:
        with open(a.report, "w") as f:
            for reason, names in sorted(g.report.items(), key=lambda x: -len(x[1])):
                f.write(f"{reason}: {len(names)}\n")
                f.write("    " + " ".join(sorted(names)) + "\n")
    for reason, names in sorted(g.report.items(), key=lambda x: -len(x[1])):
        print(f"  {len(names):5}  {reason}", file=sys.stderr)


if __name__ == "__main__":
    main()
