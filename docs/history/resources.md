# Resources: applications made of data

A Macintosh application is mostly not code. Its menus, windows, dialogs, alerts, icons, strings, cursors, sounds — and its code itself — are **resources** in its resource fork, each identified by a four-character **type** and a 16-bit **ID**, and optionally a name.

## Why resources

- **Memory.** The Resource Manager loads a resource into a handle when it is asked for, and can mark it purgeable so that the Memory Manager can throw it away and the Resource Manager read it back later. A program keeps in RAM only the parts it is using.
- **Localization.** Every piece of text the user sees is in a resource. Translating an application meant editing its resources with ResEdit, not recompiling it.
- **Sharing.** The Resource Manager searches a chain of open resource files: the current document, then the application, then the System file. An application can rely on the System's fonts, sounds and standard definitions, and override any of them by having a resource of the same type and ID.
- **Code segments.** On the 68k, code is in `CODE` resources. `CODE 0` describes the jump table; `CODE 1`, `CODE 2`, … are segments the **Segment Loader** loads when a routine in them is first called, and unloads with `UnloadSeg` to make room — the Lisa's segment swapping, done by software.

## The resource types an application uses

| Type | What it is | Used by |
|---|---|---|
| `CODE` | 68k code segments | The Segment Loader |
| `cfrg` | Where the PowerPC code fragment is (in the data fork) | The Code Fragment Manager |
| `SIZE` | The partition size and the flags the Process Manager reads (background-capable, 32-bit clean…) | MultiFinder, the Process Manager |
| `MENU`, `MBAR` | A menu and its items; the list of menus in the menu bar | `GetMenu`, `GetNewMBar` |
| `WIND` | A window's bounds, kind and title | `GetNewWindow` |
| `DLOG`, `DITL` | A dialog's window, and its item list: buttons, check boxes, text, icons | `GetNewDialog`, `ModalDialog` |
| `ALRT` | An alert: a `DITL`, a sound for each stage, a position | `Alert`, `StopAlert`, `CautionAlert` |
| `CNTL` | A control: a button, a scroll bar, a pop-up menu | `GetNewControl` |
| `STR `, `STR#` | A string; a list of strings | `GetString`, `GetIndString` |
| `ICON`, `ICN#`, `cicn`, `PICT` | Icons and pictures | QuickDraw, the Finder |
| `vers`, `BNDL`, `FREF` | Version; the icons and document types the Finder shows | The Finder |
| `WDEF`, `CDEF`, `MDEF`, `LDEF` | Code that draws windows, controls, menus, lists | The Toolbox managers |

A dialog is the clearest case. Its `DLOG` gives its rectangle, window kind and the ID of its `DITL`; the `DITL` lists each item's rectangle, kind and text. The program never builds the dialog in code. It calls `GetNewDialog(128, …)`, then loops in `ModalDialog`, which runs the dialog's own little event loop and returns the number of the item the user hit.

## Writing resources

Programmers built resources with **ResEdit**, a graphical editor, or wrote them as text in **Rez**, Apple's resource description language, compiled by MPW's `Rez` tool (its reverse is `DeRez`):

```c
resource 'DLOG' (128, "About") {
    {80, 100, 200, 400},        /* top, left, bottom, right */
    movableDBoxProc, visible, noGoAway, 0x0,
    128,                        /* the DITL's ID */
    "About Toolbox Demo",
    alertPositionMainScreen
};

resource 'DITL' (128) {
    {
        {84, 120, 104, 180}, Button     { enabled, "OK" },
        {12, 16, 28, 284},   StaticText { disabled, "Toolbox Demo" }
    }
};

resource 'MENU' (129, "File") {
    129, textMenuProc, allEnabled, enabled, "File",
    {
        "Open…", noIcon, "O", noMark, plain,
        "-",     noIcon, noKey, noMark, plain,
        "Quit",  noIcon, "Q", noMark, plain
    }
};
```

## In C, and what went wrong

The resource file and the program agree only by convention:

```c
#define kAboutDialog    128
#define kFileMenu       129
enum { iOpen = 1, iQuit = 3 };      /* item 2 is the separator */

DialogPtr d = GetNewDialog(kAboutDialog, nil, (WindowPtr) -1);
short item;
do {
    ModalDialog(nil, &item);
} while (item != 1);                /* "1" because OK is first in the DITL */
DisposeDialog(d);

void DoFileMenu(short item)
{
    switch (item) {
    case iOpen: DoOpen();   break;
    case iQuit: gQuit = true; break;
    }                               /* a new item added in ResEdit is silently ignored */
}
```

- The IDs in the `.r` file and the `#define`s in the `.c` file are two copies of one fact. Renumber one and the program loads the wrong dialog, or `nil` — and `GetNewDialog` with a missing resource returns `nil` that the next call dereferences.
- Item numbers are positions in a list. Add a separator to a menu, or a button to a `DITL`, and every number after it is off by one — still compiling, now doing the wrong thing.
- A resource's bytes are only checked when the Toolbox reads them. A `DITL` with a wrong length byte crashes `GetNewDialog`.
- A string in a resource is MacRoman. A character typed in another encoding shows as the wrong glyph.

In mac-toolbox-rs a menu is a Rust `enum` whose variants are its items, a dialog's buttons are variants of another, and the IDs are constants the compiler checks. The macros encode the bytes at compile time with one encoder tested against Apple's `Rez`, and the linker writes them into the resource fork: see [Resources at compile time](../building/resources.md).
