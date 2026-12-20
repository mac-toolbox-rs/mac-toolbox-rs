# Status

mac-toolbox-rs is work in progress. This page says what is on which branch, what is known not to work, and what has not been tried.

## Branches

| Branch | What is on it |
|---|---|
| `main` | The bindings, `mac-toolbox-base` and `-core`, the application framework, the GUI library, the resource macros and linker |
| `std-macosclassic` | The `std` feature: the framework over the SDK's C library, the console, `#[mac_main(std)]`; matches the compiler's branch of the same name |
| `mac-toolbox-async` | The `mac-toolbox` facade crate; `mac-toolbox-async` (`aio`); `main_thread` and the thread rules; `lend`, `pin` and `Pinned`; the early-Mac checks and the `files`, `ResFile` and `serial` APIs; a plain `fn main` with std |

The pages of this site describe the last of these, and say so where it matters. Its examples and the runs reported here were made with its target names (`powerpc-unknown-macos9`, `m68k-unknown-macosclassic`).

## Known problems

### The older lock guards

`Handle<T>` and `HVec<T>` have `lock()`, `lock_mut()`, `lock_high()` and the `with` closures, from before `lend`. Their guards take the handle by `&self` and call `HUnlock` when dropped, whatever the block's state was before. So the compiler does not catch:

- two `lock_mut()` guards on one handle at once: two `&mut` to the same data;
- a guard nested in another: the inner one's drop unlocks the block while the outer one still points into it, and the next allocation may move it.

`lend()` and `lend_mut()` take `&mut self` and restore the state with `HSetState`, and have neither problem. Use them; the old guards should take `&mut self` or be retired.

### The m68k sret bug

An internal function that LLVM makes `fastcc` and that returns its result through memory (sret) gets the result's address in A0. The M68k back end still treats it as a stack sret, so the callee pops four bytes that were never pushed, and the return address lands on the caller's stack where the result often is. Seen: `Sender::send` returning `Err` with garbage, and an address error in its drop on the Plus. The cause is in `clang-retro-llvm`'s `M68kISelLowering.cpp` (`callIsStructReturn` and `argsAreStructReturn` look only at `inreg`). Any std code on 68k can meet it until the back end is fixed; `pin_lend` boxes its channel messages so that `send`'s result is pointer-sized.

### 68k with std

With fat LTO some std programs do not link (`undefined symbol pthread_mutex_destroy`); without LTO they meet the sret bug above. 68k std programs without threads and channels (`std_demo`, `std_counter`) run.

### Others

- **The 68k clock:** on a Quadra 800 the `Microseconds` trap now and then reads 83 ms ahead and then back. The SDK's C library filters it (clang-retro-mac-sdk `70e2201`); a program linked against an older C library sees `Instant` go backwards.
- **Async on Mac OS 9 PowerPC:** in 2 of 5 runs of `async_many`, eight reads of data already there took 223 to 651 ms (2 ms in the others), with no oversleep of `WaitNextEvent` counted. Cause not found; not seen on 68k.
- **Async costs:** spawning costs a `NewPtr` each; `join_all` polls every pending child on each wake (use `FuturesUnordered` for many); `spawn_blocking` is a cooperative thread with the installed C library.
- **Modal dialog loops** (`DialogManager::modal`, `run_dialog!`) do not redraw the console window.

## Not done yet

**The GUI library:**

- `Image` and `Picture` items have not been run on a Mac.
- A slider's arrows and page areas do nothing: the Dialog Manager tracks only the thumb.
- An application has one window (itself) and its modal dialogs.
- A window larger than the screen is not reported.
- No Apple events, so System 7's Finder cannot ask the program to quit.

**The framework:**

- No AppleTalk API (the bindings are there).
- No Navigation Services on 68k; no Apple events, no scripting.
- The framework's networking (`net`) and `std::net` never meet in one program: with `std`, `net` is hidden.

**The toolchain:**

- No cross-crate LTO on PowerPC.
- The 68k target name is provisional.

## Not tried

- **Real hardware.** Everything reported on this site ran in Snow or QEMU.
- System 6 or 7 with MacTCP on 68k; Open Transport on 68k System 7.5 or 7.6.
- Virtual memory, AppleShare volumes, and completion routines deferred by VM.
- A program's menus chosen with the mouse in QEMU (the runner cannot click there; it runs the menu's code on a timer instead).
