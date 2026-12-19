#!/usr/bin/env python3
"""check-irq.py OBJECT: checks the 68k code that the async layer runs at interrupt level.

    check-irq.py target/m68k-unknown-macosclassic/release/examples/aio_net-HASH.o

OBJECT is a fat-LTO object of a program that uses files, timers and the network (`just check-irq`
builds aio_net's). The routines checked, and what they call in the same object:

  mtb_aio_iodone_68k   the File Manager's and Device Manager's ioCompletion entry (A0 = the
                       parameter block): exactly `move.l a0,-(sp); jsr mtb_aio_complete;
                       addq.l #4,sp; rts`
  mtb_aio_complete     the completion routine (C convention, also MacTCP's)
  mtb_aio_timer_fired  the Time Manager task
  mtb_aio_ot_notifier  the Open Transport notifier (pascal: pops its 16 bytes of arguments)

For each, and for every function they call through a relocation in this object:
  1. no A5: the routines run with whatever A5 the interrupted code had;
  2. registers D2-D7, A2-A4 and A6 are saved (movem to the stack) before they are written;
  3. order: the completion routine stores its `done` byte before it calls `irq::signal`, and
     `signal` stores PENDING before it calls WakeUpProcess (_OSDispatch, an A-line trap the
     disassembler shows as <unknown>).
Exit status 0 when every check holds; 1 otherwise. Uses llvm-objdump from LLVM_BIN, else
../clang-retro-llvm/build/bin.
"""
import os, re, subprocess, sys
from pathlib import Path

ROOTS = ["mtb_aio_iodone_68k", "mtb_aio_complete", "mtb_aio_timer_fired", "mtb_aio_ot_notifier"]
SAVED = {f"%d{i}" for i in range(2, 8)} | {"%a2", "%a3", "%a4", "%a6"}


def objdump(obj):
    llvm = os.environ.get("LLVM_BIN") or str(Path(__file__).resolve().parents[2] / "clang-retro-llvm/build/bin")
    out = subprocess.run([f"{llvm}/llvm-objdump", "-dr", "--no-show-raw-insn", obj], capture_output=True, text=True, check=True).stdout
    funcs, sections, cur, sec = {}, {}, None, None
    for line in out.splitlines():
        m = re.match(r"Disassembly of section (\S+):", line)
        if m:
            sec = m.group(1)
            continue
        m = re.match(r"[0-9a-f]+ <(.+)>:", line)
        if m:
            cur = m.group(1)
            funcs[cur] = []
            sections[sec] = cur
            continue
        if cur and line.strip():
            funcs[cur].append(line.strip())
    return funcs, sections


def instructions(lines):
    """(text, relocation target or None) per instruction."""
    out = []
    for line in lines:
        m = re.match(r"[0-9a-f]+:\s+R_68K_\w+\s+(\S+)", line)
        if m and out:
            out[-1] = (out[-1][0], m.group(1))
            continue
        m = re.match(r"[0-9a-f]+:\s+(.*)", line)
        if m:
            out.append((m.group(1), None))
    return out


def main():
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    funcs, sections = objdump(sys.argv[1])
    fails, seen, todo = [], set(), [r for r in ROOTS if r in funcs]
    for r in ROOTS:
        if r not in funcs:
            fails.append(f"{r}: not in the object")
    callees = {}
    while todo:
        f = todo.pop()
        if f in seen:
            continue
        seen.add(f)
        ins = instructions(funcs[f])
        callees[f] = []
        for text, rel in ins:
            if text.startswith("jsr") and rel:
                target = sections.get(rel, rel)
                if target in funcs:
                    callees[f].append(target)
                    todo.append(target)
    for f in sorted(seen):
        ins = instructions(funcs[f])
        saved = set()
        for i, (text, rel) in enumerate(ins):
            if "%a5" in text:
                fails.append(f"{f}: uses A5: {text}")
            ops = text.split(None, 1)
            src = ops[1].split(",")[0].strip() if len(ops) == 2 else ""
            if text.startswith("movem") and src.startswith("%") and "%sp)" in text or re.match(r"move\.l\s+%[ad]\d,\s*-\(%sp\)", text):
                saved |= set(re.findall(r"%[ad]\d", src))
                continue
            if text.startswith("movem") and src.startswith("("):
                continue  # the epilogue's restore
            ops = text.split(None, 1)
            if len(ops) == 2:
                dest = ops[1].split(",")[-1].strip()
                if dest in SAVED and dest not in saved:
                    fails.append(f"{f}: writes {dest} without saving it: {text}")
        print(f"{f}: {len(ins)} instructions, saves {sorted(saved) or 'nothing'}, calls {[c[:60] for c in callees[f]] or 'nothing'}")
    # The thunk.
    if "mtb_aio_iodone_68k" in funcs:
        ins = instructions(funcs["mtb_aio_iodone_68k"])
        shape = [t.split()[0] for t, _ in ins]
        if shape[:2] != ["move.l", "jsr"] or re.sub(r"\s", "", ins[0][0]) != "move.l%a0,-(%sp)" or ins[1][1] != "mtb_aio_complete" or shape[-1] != "rts" or len(ins) != 4:
            fails.append(f"mtb_aio_iodone_68k: not the 4-instruction thunk: {ins}")
    # Order in the completion routine and in signal.
    def first(f, pred):
        for i, (t, r) in enumerate(instructions(funcs.get(f, []))):
            if pred(t, r):
                return i
        return None
    signal = next((f for f in seen if "irq6signal" in f), None)
    if "mtb_aio_complete" in funcs:
        done = first("mtb_aio_complete", lambda t, r: t.startswith("move.b\t#1") or t.startswith("move.b #1"))
        call = first("mtb_aio_complete", lambda t, r: t.startswith("jsr"))
        if done is None or call is None or done > call:
            fails.append(f"mtb_aio_complete: the done store ({done}) is not before the call to signal ({call})")
        else:
            print(f"mtb_aio_complete: done stored at instruction {done}, signal called at {call}")
    if signal:
        pend = first(signal, lambda t, r: r is not None and "PENDING" in r and t.startswith("move.b"))
        trap = first(signal, lambda t, r: t.startswith("<unknown>"))
        if pend is None or (trap is not None and pend > trap):
            fails.append(f"signal: PENDING ({pend}) not stored before the trap ({trap})")
        else:
            print(f"signal: PENDING stored at instruction {pend}, WakeUpProcess trap at {trap}")
    else:
        fails.append("irq::signal: not found among the routines' callees")
    if "mtb_aio_ot_notifier" in funcs:
        if not any("adda.l\t#16, %sp" in t or "adda.l #16, %sp" in t for t, _ in instructions(funcs["mtb_aio_ot_notifier"])):
            fails.append("mtb_aio_ot_notifier: does not pop its 16 bytes of pascal arguments")
    for f in fails:
        print("FAIL", f)
    print("check-irq:", "PASS" if not fails else f"FAIL ({len(fails)})")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
