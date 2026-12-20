# Memory: zones, handles and the stack

Without an MMU, a block of memory is at one physical address for as long as it exists, and a pointer to it is that address. Without virtual memory, an application's memory is a fixed range of RAM that has to hold its code, its data and its stack. Free space that is cut into small pieces is useless: a 4 KB request fails when there are ten free gaps of 1 KB. The Mac's **Memory Manager** was designed around that problem.

## Heaps and partitions

Memory is divided into **heap zones**. There is a system heap for the system's own blocks and one **application heap** for the running program. Under MultiFinder and System 7, each application gets a **partition**: one contiguous range of RAM, sized when it is launched from its `SIZE` resource, holding its heap, its stack and its A5 world. The partition never grows. When it is full, it is full — the user has to quit and set a larger size in the Finder's Get Info window.

```text
partition    ┌──────────────────────────────┐
             │ A5 world: globals, jump table│
             ├──────────────────────────────┤ CurStackBase
             │ stack            (grows down)│
             │              ↓               │
             ├ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─┤ ApplLimit: the heap may not pass it
             │              ↑               │
             │ application heap  (grows up) │
             └──────────────────────────────┘
```

`SetApplLimit` moves the line between them (a program that wants a bigger stack calls it first thing), `MaxApplZone` grows the heap to that line at once, and `MoreMasters` allocates master pointers early (below). The system's 60 Hz stack check ends in system error 28 when the stack crosses into the heap.

## Two kinds of block

**Nonrelocatable blocks** (`NewPtr`) stay where they are allocated. A `Ptr` is an ordinary address.

**Relocatable blocks** (`NewHandle`) may be moved by the Memory Manager whenever it needs room. To let the program find a block that moves, the Memory Manager gives out a **handle**: the address of a **master pointer**, which is a nonrelocatable four-byte slot that holds the block's current address. When the block moves, the Memory Manager updates the master pointer; the handle stays valid.

```text
  Handle h ──► master pointer ──► relocatable block
  (in your     (fixed, in a       (moves when the heap
   variable)    master pointer     is compacted)
                block)
```

To use the data you dereference twice: `**h`. When there is not enough contiguous free space for a request, the Memory Manager **compacts** the heap, sliding relocatable blocks together to merge the gaps, and may **purge** blocks marked purgeable (their master pointer becomes `nil`; the data is gone until it is loaded again — typically a resource read back from disk).

That is how a heap without virtual memory avoids fragmentation: almost everything big is relocatable, so the free space can always be pushed into one piece.

## What breaks compaction

- **Nonrelocatable blocks** in the middle of the heap are islands that compaction cannot move past. Allocate them early, so they sit at the bottom.
- **Locked handles** are islands too, for as long as they are locked (`HLock`). `MoveHHi` moves a block to the top of the heap before it is locked, out of the way (`HLockHi` does both).
- **Master pointer blocks** are nonrelocatable. The Memory Manager allocates them, 64 master pointers at a time, as handles are made — wherever there is room. `MoreMasters` at start-up puts them at the bottom. They are never freed.

## Calls that move memory

A handle is safe to hold. A pointer *into* a relocatable block — `*h`, or the address of a field inside it — is valid only until the next call that can move memory. *Inside Macintosh* listed those calls: every allocation, of course, but also many that do not look like it — drawing text (it may load a font), opening a resource, showing a window, even `GetNewDialog`. An appendix of routines that "may move or purge memory" was the Mac programmer's constant reference.

## Flags in the master pointer

The 68000 used 24 address bits, so the Memory Manager kept a handle's flags — **locked**, **purgeable**, **resource** — in the unused top byte of its master pointer. Programs that read or set those bits directly, or used the top byte of any address for their own purposes, broke when the Macintosh II and System 7 turned on 32-bit addressing. "32-bit clean" became a compatibility label. `HGetState` and `HSetState` (128K ROM and later) are the clean way to save and restore the flags; on the 64K ROM they do not exist.

## Virtual memory, later

System 7 (1991) brought paged virtual memory to Macs with an MMU — a 68030, or a 68020 with the 68851 PMMU, and later every PowerPC. It made RAM look larger by paging to disk. It did **not** give each application its own address space or protect one from another: everything still shared one address space, and the handle rules still applied. Code that runs at interrupt time had to make sure its memory was held in RAM (`HoldMemory`), because a page fault there was fatal. Protected memory on the Mac waited for Mac OS X.

## In C, and what went wrong

```c
typedef struct {
    short    count;
    Handle   text;
    Str255   name;
} Doc, *DocPtr, **DocHandle;

DocHandle doc = (DocHandle) NewHandle(sizeof(Doc));
```

**1. The pointer kept across a call that moves memory.**

```c
DocPtr d = *doc;                    /* the block's address now */
d->count = 0;
d->text = NewHandle(1024);          /* may compact the heap and move *doc */
d->count++;                         /* writes where the block used to be */
```

**2. The famous one: the compiler computes the address first.**

```c
(**doc).text = NewHandle(1024);
```

A C compiler is free to work out the address of `(**doc).text` *before* calling `NewHandle`. `NewHandle` moves the block, and the result is stored at the old address — into whatever block now occupies it. The code looks correct and usually works, until the heap is full enough to compact.

**3. Passing a field of an unlocked block by address.**

```c
SetWTitle(window, (**doc).name);    /* a pointer into a block; SetWTitle may move memory */
```

**4. Unlocking what someone else locked.**

```c
HLock((Handle) doc);
DrawDocument(*doc);                 /* safe while locked */
HUnlock((Handle) doc);              /* but what if the caller had locked it? */
```

The careful version saves and restores the state, and still trusts every path through the function to reach the restore:

```c
SInt8 state = HGetState((Handle) doc);
MoveHHi((Handle) doc);              /* out of the way first */
HLock((Handle) doc);
DrawDocument(*doc);
HSetState((Handle) doc, state);     /* forgotten on an early return? */
```

**5. Using a purged block.** A purgeable resource's master pointer may be `nil` the next time you look; `**h` then reads address 0 and below, the low-memory globals.

**6. Freeing twice, or using after `DisposeHandle`.** The master pointer is reused by the next `NewHandle`.

None of these is a compile error in C. In Rust, the first four are borrow-checker errors and the last two are impossible in safe code: see [Handles and the borrow checker](../safety/handles.md).
