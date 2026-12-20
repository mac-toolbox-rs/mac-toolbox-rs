# Testing in emulators

A classic Mac program cannot run on the machine that builds it, and most of what can go wrong — a trap the ROM lacks, a heap that runs out, a completion routine at the wrong moment — only shows on a Mac. mac-toolbox-rs is tested at four levels, from fastest to most faithful.

## On the host: a pretend Toolbox

Built for anything but a Mac, `mac-toolbox-gui` calls a pretend Toolbox (`toolbox/host.rs`) that keeps what a Mac would show, logs each Toolbox call, and takes the user's actions from a script:

```text
click Loud
on Loud
type Hello
menu File/Quit
calls 1
```

`calls 1` pins how many Toolbox calls the last action took, so a change that makes a click cost a redraw of every item fails a test. `just test-gui` runs the three GUI examples and a test program this way.

The host tests of the other crates run with `cargo test` on the host target: the string conversions and Mac OS Roman tables (`mac-toolbox-base/host-tests`), the resource encoders against bytes Apple's Rez produced (`mac-toolbox-rsrc-macros`), and, on the async branch, the executor and timers against a fake clock and reactor (`just test-async`).

## On the host: the resource fork

`just check-resources [NAME]` reads a built application's resource fork and checks it three ways: its structure; that Apple's `DeRez` decodes every resource with Apple's templates; and that `Rez` compiles the text back to the same bytes, names and attributes. It needs `/usr/bin/Rez` and `/usr/bin/DeRez` (Xcode's command-line tools) and the templates in `Retro68/InterfacesAndLibraries/Interfaces/RIncludes` (`MAC_RINCLUDES` names another folder).

`examples/resource_check.rs` is the same check on the Mac: it defines every resource type and lists what the Resource Manager finds.

## The SDK's simulators

The clang-retro Mac SDK has an instruction-level simulator for each CPU. They fake only some Toolbox calls, but they start in a second and catch a crash at start-up:

```bash
python3 ../clang-retro-mac-sdk/tools/simppc.py target/powerpc-apple-macos9/release/examples/hello.bin
python3 ../clang-retro-mac-sdk/tools/sim68k.py target/m68k-apple-macos/release/examples/hello.bin
```

## Real systems in emulators

| Machine | Emulator | Systems | Used for |
|---|---|---|---|
| Macintosh 128K, 512K, 512Ke | Snow | 1.1, 2.0, 3.2 | The 64K ROM, MFS, 80 KB of heap |
| Macintosh Plus | Snow | 3.0, 6.0.8 | No Color QuickDraw, no `WaitNextEvent` (3.0), no threads |
| Quadra 800 | QEMU | 7.6.1 | 68k with System 7, cooperative threads |
| PowerPC Mac | QEMU | Mac OS 9.2.1 | PowerPC, and 68k code in the system's emulator; Open Transport |

Snow emulates the early Macs cycle by cycle, floppy drive included, so timings on it (a 32 KB floppy write: 67 to 88 ticks) are those of the real machine. QEMU is fast but completes every File Manager call inside its trap, so asynchronous I/O there never has anything in flight.

### A Macintosh Plus

```bash
python3 tools/run-on-plus.py ../snow-harness/fixtures/private/mac-plus-system3.json \
    /Users/kirk/repos/classic-mac target/m68k-apple-macos/release/examples/toolbox_demo.bin out/
```

`run-on-plus.py` boots System 3.0 in Snow through the `snow_harness` Python module, runs the program, and saves screenshots to `out/`. The GUI examples were driven with scripts of clicks and keys through `snow_harness` directly.

### The 128K and 512K

`tools/run-early.py` boots a copy of a system disk from the library, makes the program the startup application, runs it with clicks and keys (`--do click,X,Y`, `type,TEXT`, `key,cmd+q`, `wait,N`, `shot,NAME`), stops when it returns or shows a system error, and copies result files back out. `tools/early-matrix.py` runs the six `early_*` programs on every machine and System. See [The smallest Macs](../building/early-macs.md#running-them).

### Mac OS 9 and the Quadra 800

The std port's runner, `toolchain-macos9/test-programs/rust-std/run-std-test.py`, boots Mac OS 9.2.1 or a Quadra 800 with System 7.6.1 in QEMU (or a Plus in Snow), runs a program from a disk image, and judges it by a marker the program leaves in memory and a result file it writes:

```bash
python3 run-std-test.py --machine os9 --marker "pin_lend: 6/6 PASS" path/to/pin_lend.bin
python3 run-std-test.py --machine q800 --q800-first-poll 6 --q800-poll 1 ...
python3 run-std-test.py --machine os9 --net ...        # with the host's echo server
```

`--net` gives the guest QEMU's user network, where the host is `10.0.2.2`; `just net-echo` runs the echo server `net_check` talks to.

By hand: copy the `.bin` files to an HFS image with `hcopy -m` and attach it to QEMU as a CD. QEMU's `system_reset` does not revive a guest that has stopped: quit QEMU and start it again.

## How the examples report

The examples that are tests are written so that a runner can judge them without a person looking:

- each check is drawn in the window and written to a result file on the disk (`std-result.txt`, or "Files Result" on the early Macs);
- the program builds a marker string at run time, such as `AIO-CORE 9/9 PASS`, which the runner finds in the emulator's memory;
- bounds are built in: "the loop's longest gap is at most 2 ticks", "the 64 KB arrived in under 3 s".

## What has not been tested

Nothing here has been run on real hardware. The emulators are faithful where it was checked, but a real Mac's SCSI disk, serial hardware, NuBus video cards, AppleShare volumes and virtual memory have not been tried.
