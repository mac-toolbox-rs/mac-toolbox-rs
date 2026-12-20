# From 68k to PowerPC

In March 1994 Apple shipped the first Power Macintosh models, built on the PowerPC 601 instead of a Motorola 68000-family processor. Few CPU changes have been as smooth for users: almost every 68k application kept running, at a speed close to a fast 68040. Underneath, the change reshaped how programs are built and how they call the system.

## An emulator in ROM

The Power Mac's ROM holds a **68LC040 emulator** and a small **nanokernel**. Most of the Toolbox in the first Power Macs was still 68k code — only the performance-critical parts, such as QuickDraw's drawing routines and the Memory Manager, were rewritten for PowerPC at first, and more with each system release. Old applications run entirely in the emulator; new ones run natively and call into a system that is partly emulated. (A faster, dynamically recompiling emulator followed in 1995–96.)

So every call might cross between the two instruction sets. The **Mixed Mode Manager** handles the crossing: it switches the processor's mode, moves the arguments between the 68k's stack and registers and the PowerPC's registers, and back.

## Routine descriptors and UPPs

For the switch to work, the system must know what kind of code a function pointer points to and how its arguments are passed. A **routine descriptor** is a small structure saying exactly that: the instruction set, the calling convention (Pascal, C, register-based), and the size and place of each argument and the result. A **universal procedure pointer** (UPP) points either to 68k code or to a routine descriptor.

Every Toolbox call that takes a callback takes a UPP. Apple's Universal Interfaces gave each callback type a constructor:

```c
/* On 68k this is the function's address; on PowerPC it allocates a
   routine descriptor that says "PowerPC code, these arguments". */
ControlActionUPP gScrollUPP = NewControlActionUPP(ScrollAction);

TrackControl(control, where, gScrollUPP);
```

Old 68k code passed the function pointer directly. Compiled for PowerPC, that hands the 68k emulator the address of PowerPC instructions, which it then tries to execute as 68k instructions.

## Code fragments instead of CODE resources

PowerPC applications do not use the Segment Loader. Their code is a **code fragment** in the **Preferred Executable Format** (PEF), stored in the **data fork**, with a `cfrg` resource that says where it is and what it is. The **Code Fragment Manager** loads it, resolves its imports and calls its entry point.

- **Shared libraries.** The Toolbox is reached by importing functions from shared libraries: `InterfaceLib` for the classic Toolbox, `OpenTransportLib`, `ThreadsLib`, `MPLibrary`, `NavigationLib` and others. An import that a system does not have stops the application from loading, unless it is marked **weak**, in which case its address is `nil` and the program must check.
- **No A5 world.** A fragment's globals are in its own data section, reached through the **table of contents** register (r2). There is no jump table, and code is not loaded in pieces.
- **Fat applications.** One file can hold both: `CODE` resources for 68k Macs and a PEF fragment in the data fork for Power Macs.

## A different calling convention

PowerPC native code passes arguments in registers (r3 to r10, and f1 to f13 for floating point) under one convention for everything; the Pascal convention disappears. Structures, however, kept their 68k layout: the Toolbox's records are aligned to two bytes, as the 68000 needed, while PowerPC compilers align to the natural size. Every Mac header switched alignment around its records (`#pragma options align=mac68k`), and a record declared without it was laid out differently from the system's copy.

## The rest of the transition

| Year | Release | What it brought |
|---|---|---|
| 1994 | System 7.1.2, 7.5 | The first Power Macs; the Thread Manager built in |
| 1995–96 | System 7.5.2, 7.5.3; PCI Power Macs | The dynamic recompiling emulator; more native managers; **Open Transport** networking |
| 1997 | Mac OS 8 | A mostly native Finder; the Appearance Manager |
| 1998 | Mac OS 8.1 | HFS Plus |
| 1999 | Mac OS 8.6, 9 | The new nanokernel and Multiprocessing Services 2.0; **Carbon**, the subset of the Toolbox that would carry on into Mac OS X |

## What it means for mac-toolbox-rs

One Rust source has to build for both worlds, and mac-toolbox-rs makes the differences the library's problem rather than the program's:

| | 68k (`m68k-apple-macos`) | PowerPC (`powerpc-apple-macos9`) |
|---|---|---|
| Toolbox call | Inline A-line trap (`.short 0xA9C8`) or 68k glue | `extern "C"` import from InterfaceLib (`__imp_SysBeep`) |
| Callback | The function itself, `extern "pascal"` | A routine descriptor made once by `New…UPP` |
| Program | One `CODE` resource, relocated by the start code | A PEF fragment in the data fork, plus `cfrg` |
| Records | `#[repr(C, packed(2))]` | The same layout, so both CPUs agree with the system |
| Threads | Thread Manager, cooperative | Multiprocessing Services tasks on Mac OS 8.6 and 9 |

[Bindings: traps, imports and callbacks](../safety/bindings.md) shows how the generated bindings write each call twice, and how a callback becomes an ordinary closure.
