# The ROM, A-traps and the Toolbox

The Mac's system software is mostly in ROM: 64 KB in the first Macs, 128 KB in the Macintosh Plus, 256 KB in the Macintosh II, and several megabytes in the later machines. A program does not link against it. It calls it through a feature of the 68000 that Motorola reserved for future instructions.

## The line-A trap

Any 68000 instruction word whose top four bits are `1010` (hex `A`) is unimplemented. Executing one raises the **line 1010 emulator** exception: the processor saves its state and jumps through the exception vector at address `$28`. Apple pointed that vector at the **Trap Dispatcher**, which reads the instruction word, looks up a routine in a table in low memory, and calls it.

So a call to the Toolbox is one 16-bit instruction:

```text
A9C8        _SysBeep
A029        _HLock
A9A0        _GetResource
A860        _WaitNextEvent
```

Two bytes per call instead of a six-byte `JSR` to an absolute address mattered when the whole program had to fit in a few dozen kilobytes. And because the table is in RAM, it can be changed: the System file and **INIT** extensions replaced ROM routines with fixed or extended versions at start-up (`SetTrapAddress`, "patching a trap"), and new ROMs added traps that old ones lack.

### Two kinds of trap

Bit 11 of the trap word says what kind of routine it is:

| | Operating System traps (`$A0xx`–`$A7xx`) | Toolbox traps (`$A8xx`–`$AFxx`) |
|---|---|---|
| Managers | Memory, File, Device, Time, Vertical Retrace… | QuickDraw, Window, Menu, Dialog, Control, Resource… |
| Arguments | In registers: A0 points to a parameter block, D0 holds the result | On the stack, in Pascal's convention |
| Modifier bits | Bits 9 and 10 change the call: `_NewHandle` with bit 9 clears the block (`NewHandleClear`), with bit 10 it allocates in the system heap; File Manager calls with bit 10 are asynchronous | Bit 10 means "auto-pop": return to the caller's caller |

The 64K ROM has one table of 512 entries for both kinds. From the 128K ROM on there are two tables, a small one for OS traps and a larger one for Toolbox traps. On the 64K ROM a trap number the ROM does not have runs whatever routine sits in its slot — a later system error, not a clean "unimplemented trap" error. That is why a program that wants to run on every Mac must ask, trap by trap, whether a call is there ([The smallest Macs](../building/early-macs.md)).

### Glue

Some calls in *Inside Macintosh* have no trap of their own. `FSOpen`, `FSRead` and `GetVInfo` are small routines in the development system's libraries — "glue" — that fill in a parameter block and execute an OS trap such as `_Open` or `_Read`. A C compiler links them into the program. mac-toolbox-rs generates its own glue from the SDK's C sources (about 400 calls; see [Bindings](../safety/bindings.md)).

## Pascal's calling convention

Apple wrote the Lisa's and the Mac's system software mostly in Pascal and 68000 assembly, so the Toolbox traps use Pascal's conventions:

1. The caller reserves room on the stack for the result, if there is one.
2. It pushes the arguments **left to right**.
3. The routine **pops its own arguments** before it returns.
4. Strings are **Pascal strings**: a length byte followed by up to 255 characters, with no terminating zero.
5. `VAR` parameters and structures larger than four bytes are passed by address.

C compilers for the Mac grew a `pascal` keyword to declare such functions, and `"\pHello"` string literals that put the length byte in front:

```c
pascal void SetWTitle(WindowPtr theWindow, ConstStr255Param title);

SetWTitle(window, "\pUntitled");    /* \p: the compiler writes the length byte */
```

The same convention applies the other way, to **callbacks**: a function the Toolbox calls — a control's action procedure, a dialog's filter, a completion routine — must be declared `pascal` too, or it pops the wrong number of bytes and the stack is corrupted when it returns:

```c
pascal void ScrollAction(ControlHandle control, short part)   /* must be pascal */
{
    /* called again and again while the mouse is held in the scroll bar */
}

TrackControl(control, where, (ControlActionUPP) ScrollAction);
```

Some OS-level callbacks are worse: a completion routine is called with the parameter block in register **A0**, which C cannot express, so it needs a few instructions of assembly to fetch it.

## The A5 world

The 68000 has eight address registers. The Mac reserves **A5** for the application's globals: the application's global variables lie below the address in A5, and its **jump table** — the table through which calls between code segments go — lies above it. QuickDraw's globals (`thePort`, the screen's bounds, the patterns) are at the very top of the globals, which is why `InitGraf` is passed `&qd.thePort`.

Code that runs at interrupt time — a VBL task, a Time Manager task, a completion routine — cannot assume A5 is the application's, because the interrupt may come while some other code has changed it. Such code saves A5, loads the application's from where it stashed it, and restores the old one before returning (`SetCurrentA5`, `SetA5`). Forgetting is a crash some of the time.

## In C, and what went wrong

```c
/* 1. A callback without `pascal`: compiles, then corrupts the stack. */
void MyFilter(DialogPtr d, EventRecord *e, short *item);    /* oops */
ModalDialog((ModalFilterUPP) MyFilter, &item);

/* 2. A trap the machine does not have: on a 64K ROM this runs
      whatever routine is in that slot of the table. */
HGetState(h);

/* 3. A C string where a Pascal string is wanted: the first character
      is taken as the length. */
SetWTitle(window, (ConstStr255Param) "Untitled");
```

Each of these is a type-correct C program, thanks to the casts every Mac programmer wrote. In mac-toolbox-rs:

- A callback is an ordinary Rust closure; the framework owns the one `extern "pascal"` function behind it ([Bindings](../safety/bindings.md)).
- Calls that not every ROM has go through `compat`, which asks `TrapAvailable` first and falls back ([The smallest Macs](../building/early-macs.md)).
- A Toolbox string is a `&pstr`, and a `&str` is not one: the conversion is explicit, and `p!("Untitled")` makes it at compile time ([Pascal strings](../safety/strings.md)).
