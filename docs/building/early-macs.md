# The smallest Macs

One 68k binary without std runs from the Macintosh 128K to Mac OS 9. The framework asks at run time what the ROM and the System have, and falls back where something is missing. No `#[cfg]` in the program, no second build.

!!! note "On a branch"
    The run-time checks, the fallbacks, the `files`, `ResFile` and `serial` APIs and the memory checks on this page are on the branch `mac-toolbox-async`, not yet merged. They were tested in the Snow emulator, not on real machines.

| Machine | ROM | RAM, application heap | Systems | Rust |
|---|---|---|---|---|
| Macintosh 128K | 64K | 128 KB; 80,084 bytes of heap | 1.1, 2.0 (MFS, 400K floppies) | Without std |
| Macintosh 512K | 64K | 512 KB; 441,300 bytes | 1.1, 2.0 | Without std |
| Macintosh 512Ke | 128K | 512 KB; 441,300 bytes | 1.1 to 3.2 (HFS from 3.0) | Without std |
| Macintosh Plus and later | 128K and up | 1 MB and up | 3.0 and up | Also with std |

The six `early_*` example programs of `mac-toolbox-core` (hello, memory, files, resources, toolbox, serial) passed 144 of 144 runs: three each on eight machine and System pairs.

## What a 64K ROM lacks

The Macintosh 128K's ROM has no `HGetState`, no `MoveHHi`, no `WaitNextEvent`, no Color QuickDraw, no HFS and no `SysEnvirons`. Calling a trap the ROM does not have is not a clean failure: on the 64K ROM, OS and Toolbox traps share one 512-entry table, so a missing trap number runs some other routine, and the Mac stops with system error 02 rather than 12 (unimplemented trap). A C program for every Mac had to check before each such call; most did not, and said "requires a Macintosh Plus".

`mac_toolbox_core::compat` has the checks, each safe on the 64K ROM:

| Check | How |
|---|---|
| `is_64k_rom()` | ROM85 (`$28E`) bit 15 |
| `trap_available(trap)` | The SDK's `TrapAvailable`, which knows the shared table |
| `has_hfs()` | `FSFCBLen` (`$3F6`) above zero |
| `has_styled_text()`, Color QuickDraw, `WaitNextEvent` | Trap and Gestalt checks |

The framework calls them itself, so a program does not:

- **Handles.** `HGetState` and `HSetState` read and write the master pointer's flags byte where the traps are missing; `MoveHHi` does nothing on the 64K ROM. That is how `lend()` works on a 128K. The test is `trap_available(0xA069)`, asked once per run, because a 128K ROM started from System 1.1 or 2.0 also lacks the traps (system error 12 at `HGetState` on the 512Ke), while `MoveHHi` and the `Get1` resource calls are there.
- **Windows and events.** `NewWindow` where there is no `NewCWindow`; `GetNextEvent` and `SystemTask` where there is no `WaitNextEvent`.
- **The machine.** `os::sys_environs` builds the record itself before System 4.1 (machine type -1 on the 64K ROM).
- **Drawing.** RGB colors map to QuickDraw's eight classic colors; `ZoomWindow` and `TrackBox` are skipped; styled TextEdit is plain.
- **Resources.** The `Get1…` and `Count1…` calls search the chain where the one-file calls are missing.

## Files on MFS

The 128K and 512K have the flat Macintosh File System: no folders, and the File Manager's newer `PBH…` calls are missing. The `files` module uses only the flat calls (a name and a volume), so the same code works on MFS and HFS:

```rust
use mac_toolbox_core::files::{self, File, SeekFrom};

const NAME: &pstr = p!("Notes");

files::create(NAME, 0, *b"ttxt", *b"TEXT")?;            // 0: the default volume

let mut f = File::open(NAME, 0)?;
f.write(b"First line\r")?;                              // CR line ends, as TeachText expects
f.seek(SeekFrom::Start(0))?;
let mut buf = [0u8; 64];
let n = f.read(&mut buf)?;                              // a short count at the end of the file
f.close()?;

for entry in files::entries(0) {                        // an MFS volume's files, or HFS's default folder
    // entry.name, entry.info (type, creator), entry.data_len, entry.rsrc_len
}

if let Some(chosen) = files::ask_open(&[*b"TEXT"]) {    // Standard File
    let f = File::open(&chosen.name, chosen.vol)?;
}
```

`File` has `read`, `write`, `seek`, `len` and `set_len`; the module has `create`, `delete`, `rename`, `file_info` and `set_file_info` (type, creator, Finder flags), `flush_volume` and `volume_stats`. With std, `std::fs` replaces it.

A resource fork opened as plain bytes (`File::open_resource_fork`) has a trap: on HFS the File Manager writes bytes 16 to 127 of a resource fork when it closes it. Keep plain data out of the first 128 bytes.

### Resource files

`resources::ResFile` opens or creates a resource file — a preferences file, or the program's own:

```rust
use mac_toolbox_core::resources::{ResFile, ResType};

const PREFS: &pstr = p!("Early Prefs");
let kind = ResType::new(b"PREF");

let _ = ResFile::create(PREFS);                     // an error if it exists: fine
let file = ResFile::open(PREFS)?;
file.add(kind, 128, p!("settings"), b"volume=7")?;  // replaces one already there
let ok = file.with_resource(kind, 128, |bytes| bytes == b"volume=7");
file.close()?;                                       // UpdateResFile, CloseResFile
```

It is careful where the Resource Manager is not. A file is closed only when the last `ResFile` that opened it goes; a file that was already open — the application's own, the System — is only updated, never closed, so the program's code stays loaded. When a `ResFile` closes while it is the current file, the file that was current before becomes current again, so the program finds its own resources afterwards. `add` and `with_resource` check that the file really became current: `UseResFile` fails without a word.

## When memory runs out

On a 128K, running out of memory is the ordinary failure, and the Toolbox does not handle it. Its constructors do not check their own allocations: on the 64K ROM a full heap during `NewWindow` is system error 02 or 25, not a nil result, and on the 128K ROM sometimes a hang.

So the framework asks first. Before it makes a window, a control, a TextEdit record, a dialog or an alert, it checks there is room for what the Toolbox will allocate:

```rust
// What mac-toolbox does inside create(), and a program may ask itself:
if mem::has_room_for_window(proc_id, title.len()) {
    // master pointers for the handles NewWindow makes, then one trial block of
    // 1 KB (2 KB for a round window) plus the title, plus the WDEF if it is not
    // already in memory for good
}
```

`mem::resource_room` looks a definition procedure up without loading it (`SetResLoad(false)`; on the 128K ROM the ROM's resource map first) and counts its size if it would have to be read from disk. A dialog's item list is read for its controls' `CDEF`s. The sizes were measured, for each standard window and control kind, on both ROMs; the old fixed figure for a control (512 bytes) hung a push button made after a purge, because its `CDEF` (666 bytes on the 64K ROM) had to be loaded again.

When the check says no, the constructor gives `None` (windows, controls, TextEdit, dialogs) and the program decides:

```rust
let Some(window) = OwnedBWWindow::try_new(&bounds, p!("Notes"), true, 0, true) else {
    sys_beep(1);                                      // not enough memory: say so, carry on
    return;
};
```

Other parts behave the same way:

- **A panic with the heap full still shows its alert.** With `panic_alert`, `#[mac_main]` sets aside 3 KB at start-up, which the alert frees (and purges and compacts) before it starts the managers again.
- **`HHashMap`** grows into a second handle; `try_insert` gives an `Err` and leaves the map as it was when there is no room.
- **TextEdit** keeps a record within 32,767 bytes, the limit of its 16-bit length.
- **Master pointers** are never given back: the Memory Manager makes them in blocks of 64, 264 bytes each, as handles need them. A program that makes and frees 100 handles ends with a block or three less free memory. That is not a leak.

## Size on a 128K

The program's `CODE 1` — code, data, bss and relocations — is loaded into the 80 KB application heap, and the rest is heap. After `init_all` and one window, `CODE` plus free memory is about 75 KB. The test programs are 21 to 28 KB of `CODE` and leave 43 to 54 KB free. A practical ceiling is about 40 KB of `CODE`, which leaves about 35 KB of heap.

What things cost, measured over a 1.4 KB program with a window (68k, fat LTO, `opt-level = "z"`):

| Feature | `CODE` |
|---|---|
| `write!` of an integer | 4.3 KB |
| `{:?}` of a framework value | 11 KB |
| The `files` API | 2.9 KB |
| `serial` | 2.4 KB |
| `ResFile` | 1.7 KB |
| `HVec` | 1.2 KB |
| A `Vec` with `MacAllocator` | 1.2 KB |

Most of a small program is `core::fmt`. To save room: no `{:?}`, few `format_args!`. `opt-level = "s"` is within 0.4% of `"z"`; leaving out LTO adds 30%, so keep fat LTO on 68k.

The stack is the System's 8 KB plus what `#[mac_main]` adds: 12 KB in all on the 128K (`#[mac_main(stack = BYTES)]` for another size), taken from the heap.

An async program fits too. `async_plus` — a window with a countdown, file saves and loads with `aio::fs`, and a serial echo, without its self-test — is 46 KB of `CODE` and runs on the 128K: Save, Load, Serial and Command-Q back to the MiniFinder. With its self-test it runs the heap out. See [Async and await](async.md).

## The serial ports

The 128K and 512K have no network but AppleTalk and the serial ports. `serial` drives the ROM's serial drivers, with and without std:

```rust
use mac_toolbox_core::serial::{Config, Port, SerialPort};

let mut port = SerialPort::open(Port::Modem)?;
port.configure(Config::new(9600))?;                 // SerReset
port.write(b"ATZ\r")?;
let mut reply = [0u8; 64];
let n = port.read_timeout(&mut reply, 120)?;         // ticks
```

`set_local_loopback` turns on the serial chip's internal loop-back, for a test with nothing plugged in. TCP/IP needs MacTCP or Open Transport, which want a 128K ROM, more memory and a later System: in practice a Plus with 1 MB and System 6 or 7. `net` fails with an error where the driver is missing.

## Running them

`tools/run-early.py` boots a copy of a system disk from the library in Snow, makes the program the disk's startup application, runs it with optional clicks and keys, stops when it returns or shows a system error, and copies result files back out of the disk:

```bash
CARGO_PROFILE_RELEASE_LTO=fat cargo build --release --target m68k-apple-macos \
    -p mac-toolbox-core --example early_files

python3 tools/run-early.py --machine 128k --system 1.1 \
    --app target/m68k-apple-macos/release/examples/early_files.bin \
    --name "Early Files" --result "Files Result" \
    --do click,100,100 --do wait,10 --do click,273,148 --do wait,5 --do click,231,132 \
    --out runs/files-128k

python3 tools/early-matrix.py --runs 3 --out runs/matrix    # all six programs, every machine
```

`tools/mfs.py` lists, adds, extracts and removes files on a 400K MFS disk image and sets its startup program.
