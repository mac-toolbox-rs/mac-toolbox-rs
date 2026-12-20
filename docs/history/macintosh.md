# The Macintosh: what was left out

The Macintosh, introduced in January 1984 at $2,495, kept the Lisa's interface and threw away nearly everything underneath it that cost money. The team's target was a computer for "the rest of us", and that meant a price a quarter of the Lisa's. Each cut below became a rule that Mac programs lived by for the next seventeen years.

## No memory management unit

The Lisa's MMU was a board full of chips. The Mac has none: the 68000 addresses physical memory directly, and the system, the running application and every desk accessory share **one address space** with no protection between them.

- A bad pointer in an application can overwrite the system's globals, another program's data or the screen. The result was the *bomb* — the System Error alert with its ID number, and a restart.
- Nothing can move memory behind a program's back, because there are no page tables to update. If the system wants to move a block of memory to make room, the program must be written so that it can cope. That is the origin of the **handle** ([Memory](memory.md)).
- There is no virtual memory. A program gets a fixed amount of RAM and must fit into it, code included.

## 128 KB of RAM, most of it spoken for

The original Mac has 128 KB of RAM. The screen is a 512 × 342 bitmap read directly from main memory: 21,888 bytes, one sixth of it. Sound has a buffer of its own. What remains is shared by the system's globals, the system heap, the application's heap and the stack.

```text
high memory  ┌──────────────────────────────┐
             │ sound buffer                 │
             │ screen buffer (21,888 bytes) │
             ├──────────────────────────────┤
             │ jump table          ↑ A5     │  the application's "A5 world":
             │ application globals          │  its globals and QuickDraw's,
             │ QuickDraw globals            │  found through register A5
             ├──────────────────────────────┤
             │ stack           (grows down) │
             │              ↓               │
             │              ↑               │
             │ application heap  (grows up) │  code segments, windows, handles
             ├──────────────────────────────┤
             │ system heap                  │  the system's own blocks
             ├──────────────────────────────┤
             │ low-memory globals           │  Ticks, MemErr, the trap tables…
low memory   └──────────────────────────────┘
```

On a 128K Mac with System 1.1 the application heap is about 80 KB — and a program's own code is loaded into that heap. mac-toolbox-rs measured it at 80,084 bytes in Snow; after the Toolbox is started and one window is open, the program's code plus free memory is about 75 KB. Every byte of code is a byte of data that cannot be allocated.

The stack and the heap grow toward each other. Nothing stops them meeting except a check the system makes 60 times a second (the "stack sniffer"), which ends in system error 28.

## The Toolbox in ROM

The Lisa loaded its operating system from disk. With 128 KB of RAM the Mac could not afford to, so the **User Interface Toolbox** and the **Operating System** — QuickDraw, the Window, Menu, Dialog, Control and Event Managers, the Memory Manager, the File Manager, the Resource Manager — are in a 64 KB ROM. Programs reach them through the 68000's line-A trap, described in [The ROM, A-traps and the Toolbox](toolbox-rom.md). The System file on disk adds resources and patches for the ROM's bugs.

## One program at a time

There is no scheduler and no process table. The Finder is an application like any other: launching a program replaces the Finder, and quitting the program (`ExitToShell`) launches the Finder again.

The one exception is the **desk accessory**: a small program — the Calculator, the Alarm Clock, the Note Pad, the Control Panel, the Scrapbook — stored as a driver (`DRVR`) resource in the System file and opened from the Apple menu *into the running application*. It has no event loop of its own. The application has to share with it:

- `SystemTask()` in the event loop gives each open desk accessory time to run.
- `SystemClick()` passes a click in a desk accessory's window to it.
- `SystemEdit()` passes Cut, Copy and Paste to it.
- The Apple menu's items are opened with `OpenDeskAcc()`.

That is cooperative multitasking in its smallest form: the application calls the system often, and the system uses those calls to run someone else's code. An application that stops calling it stops the desk accessories too. [Multitasking](multitasking.md) follows how that grew into MultiFinder and System 7.

## In C

A Macintosh program of 1984 started every manager itself, in a fixed order, and then sat in its event loop forever:

```c
#include <Quickdraw.h>
#include <Fonts.h>
#include <Windows.h>
#include <Menus.h>
#include <TextEdit.h>
#include <Dialogs.h>
#include <Events.h>
#include <Desk.h>

QDGlobals qd;                       /* QuickDraw's globals, found through A5 */

void main(void)
{
    EventRecord event;

    InitGraf(&qd.thePort);          /* the order matters */
    InitFonts();
    InitWindows();
    InitMenus();
    TEInit();
    InitDialogs(nil);
    InitCursor();
    FlushEvents(everyEvent, 0);

    for (;;) {
        SystemTask();               /* give the desk accessories their turn */
        if (GetNextEvent(everyEvent, &event)) {
            switch (event.what) {
            case mouseDown:  DoMouseDown(&event); break;
            case keyDown:    DoKey(&event);       break;
            case updateEvt:  DoUpdate(&event);    break;
            /* ... */
            }
        }
    }
}
```

Nothing in the language stops this program from calling `NewWindow` before `InitWindows`, forgetting `SystemTask`, or writing `qd` before `InitGraf`. Each is a crash or a hang on some machine, not a compile error.

mac-toolbox-rs does this start-up once, in the framework, in the right order and only the first time (`init::init_all`, the app framework's `AppBuilder`, the GUI library's `run_app!`), and it picks `WaitNextEvent` or `GetNextEvent` plus `SystemTask` at run time from what the System has. See [The event loop](../safety/event-loop.md).
