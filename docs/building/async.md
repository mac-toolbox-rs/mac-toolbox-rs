# Async and await

The classic Mac has had asynchronous I/O since the first ROM. The File Manager, the Device Manager (serial ports, disks), MacTCP and the Time Manager all accept a request, return at once, and later call a **completion routine** at interrupt time ([Files](../history/files.md#the-file-managers-calls)). C programs rarely used them, because turning "the read finished" back into "go on with what I was doing" meant writing a [state machine by hand](../history/multitasking.md#in-c).

Rust's `async fn` *is* that state machine, written by the compiler. mac-toolbox-rs runs futures over the Mac's own asynchronous calls, on the main thread, between events. No threads are needed, so the same `async fn` runs on a **Macintosh 128K with System 1** and on **Mac OS 9**, and a task may use the Toolbox — draw, open a window, show an alert — between two awaits.

## A first look

```rust
#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use core::time::Duration;
use mac_toolbox::aio::{block_on, fs, io, time::{sleep, timeout}};
use mac_toolbox::prelude::*;

#[mac_main(with_alloc)]                                    // fs::read returns a Vec
fn main() {
    init::init_all();

    let read: io::Result<usize> = block_on(async {
        sleep(Duration::from_millis(100)).await;           // the Time Manager, or the clock
        fs::write("Notes", b"written asynchronously").await?;     // PBWriteAsync underneath
        let text = timeout(Duration::from_secs(2), fs::read("Notes")).await??;
        Ok(text.len())
    });
}
```

`block_on` runs one future to completion, sleeping in `WaitNextEvent` (or spinning on `TickCount` where there is none) until a completion routine or a timer wakes it. It needs no allocator: the future lives on the stack.

## Several tasks at once

**Without an allocator**, an `Executor<N>` runs up to `N` tasks pinned on the stack:

```rust
let ticker = pin!(async {
    let mut every = interval(Duration::from_millis(250));
    for _ in 0..8 { every.tick().await; count.set(count.get() + 1); }
});
let writer = pin!(async {
    let mut f = File::create("Big").await.unwrap();
    f.write_all_at(0, &block).await.unwrap();          // the ticker keeps ticking meanwhile
});

let mut ex = Executor::<2>::new();
ex.spawn(ticker).ok();
ex.spawn(writer).ok();
ex.run();                                              // until both are done
```

**With an allocator** (`alloc` or `std`), `spawn_local` returns a `JoinHandle`. Dropping it detaches the task; `abort()` ends it:

```rust
let a = spawn_local(fetch("10.0.2.2:47652"));
let b = spawn_local(copy("Disk:Big", "Disk:Big copy"));
let (fetched, copied) = join(a, b).await;
```

The combinators are there too: `join`, `select` (returns `Either`), `race`, `join_all` and `select_all` over many futures, `yield_now`, and in `sync` a `channel`, a `oneshot` and `Notify`.

## In a window

With the GUI library's feature `async`, a window spawns tasks with `ui.spawn` and gets a `Task` back. **The window's state owns the task:** dropping it, or assigning a new one, cancels it. `Shared<T>` values (an `Rc<RefCell<T>>`; tasks run on the main thread, so there is no lock) carry what a task wants to show, and `ui` runs again only when a `Shared` that it read has changed.

This is `ports/async_feed`, a program written the way a Rust programmer writes one today, on the facade alone. It connects to a server, reads its greeting, pings it twenty times at 100 ms, counts words off the main thread and saves the result — while the window stays live and Cancel or Command-period stops it at whatever `await` it is in:

```rust
use std::time::{Duration, Instant};
use mac_toolbox::aio::io::{self, AsyncReadExt};
use mac_toolbox::aio::net::TcpStream;
use mac_toolbox::aio::time::{interval, timeout};
use mac_toolbox::aio::{fs, spawn_blocking};
use mac_toolbox::gui::*;

// read_line (read_until b'\n') and secs (Duration::from_secs) as in ports/async_feed

#[derive(Clone, Default)]
struct View {
    greeting: Shared<Str<60>>,
    pings: Shared<u16>,
    avg_ms: Shared<u16>,
    status: Shared<Words>,
}

async fn fetch(view: View, note: String) -> io::Result<()> {
    view.status.set(p_rsrc!("Connecting"));
    let mut s = timeout(secs(5), TcpStream::connect("10.0.2.2:47652")).await??;
    let greeting = timeout(secs(10), read_line(&mut s)).await??;
    view.greeting.set(Str::from_str(&greeting));

    view.status.set(p_rsrc!("Pinging"));
    let mut every = interval(Duration::from_millis(100));
    let mut rtts = Vec::new();
    for n in 1..=20 {
        every.tick().await;
        let t = Instant::now();
        s.write_all(format!("{note}\r\n").as_bytes()).await?;
        timeout(secs(10), read_line(&mut s)).await??;
        rtts.push(t.elapsed());
        view.pings.set(n);
        view.avg_ms.set((rtts.iter().sum::<Duration>() / n as u32).as_millis() as u16);
    }
    s.shutdown().await?;

    let words = spawn_blocking(move || greeting.split_whitespace().count())  // on a thread
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::Interrupted))?;

    view.status.set(p_rsrc!("Saving"));
    fs::write("Feed", format!("{words} words").as_bytes()).await?;
    view.status.set(p_rsrc!("Saved"));
    Ok(())
}

struct Feed { view: View, note: Str<40>, job: Task<io::Result<()>> }

#[window(id = 128, title = "Async Feed")]
impl Feed {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        ui.horizontal(|ui| { ui.label("Note:"); ui.text_edit_singleline(&mut self.note); });
        ui.horizontal(|ui| { ui.label("Greeting:"); ui.add_sized([220, 16], Label::new(&self.view.greeting.get())); });
        ui.horizontal(|ui| {
            ui.label("Pings:"); ui.label(self.view.pings.get());
            ui.label("avg ms:"); ui.label(self.view.avg_ms.get());
        });
        ui.add_sized([120, 16], Label::new(self.view.status.get()));
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.job.running(), Button::new("Fetch").default()).clicked() {
                let note = String::from_utf8_lossy(self.note.as_bytes()).into_owned();
                self.job = ui.spawn(fetch(self.view.clone(), note));   // replaces (cancels) the last
            }
            if ui.add_enabled(self.job.running(), Button::new("Cancel")).clicked() {
                self.job.cancel();
            }
        });
    }
}

impl App for Feed {
    fn new() -> Self { Feed { view: View::default(), note: Str::from_str("hello"), job: Task::none() } }

    #[menu_bar]
    fn menus(&mut self, ui: &mut Menus<Self>) {
        ui.apple_menu(|_| {});
        ui.menu_button("File", |ui| {
            if ui.add_enabled(self.job.running(), Button::new("Stop").shortcut('.')).clicked() {
                self.job.cancel();
            }
            if ui.add(Button::new("Quit").shortcut('Q')).clicked() { ui.quit(); }
        });
    }
}

run_app!(Feed);
```

Every `await` is a point where the event loop runs: clicks, menus, redraws, desk accessories, other applications. Every `?` and every `timeout` is an exit that closes the stream and drops what the task held.

In the application framework (`mac-toolbox-app`, feature `async`) the `AppBuilder` loop runs the tasks the same way; spawn them with `spawn_local` from `init`, `update` or `idle`.

## How it works

Three levels, and only flags between them:

```text
interrupt level      completion routine · Time Manager task · Open Transport notifier
                     stores its call's `done`, then the shared PENDING flag,
                     then WakeUpProcess where the Process Manager has it.
                     Never touches a Waker, allocates, uses A5 or the Toolbox.
        │ flags only
        ▼
main thread, reactor the event loop's pass: takes PENDING, scans the calls in flight,
                     wakes the futures whose calls are done, frees blocks of
                     futures that were dropped while their call was in flight
        │ wakers
        ▼
main thread, tasks   polls only the tasks on the ready list; each may draw,
                     open windows, call the Toolbox, then await again
```

- **Operation blocks.** Each call gets one nonrelocatable block holding the parameter block and, for the copying forms, the call's own buffer. The system only ever sees addresses inside that block, or an *owned* buffer (`Vec<u8>`, `Box<[u8]>`, `IoBuffer`) that the call holds until it is done and then gives back (`write_owned`, `read_owned`). A borrowed `&mut [u8]` never reaches the system, so a future that is dropped cannot leave the File Manager writing into freed memory.
- **Completion routines.** On the 68k, register-based calls pass the parameter block in A0; a four-instruction thunk moves it to the stack for an `extern "C"` function that saves what it uses. On PowerPC the routines are routine descriptors, made once. `just check-irq` disassembles the routine, the Time Manager task and the notifier, and checks that none uses A5, that each stores `done` before signalling, and that the thunk is four instructions.
- **Timers.** One queue sorted by deadline, linked through the pinned `Sleep`s themselves (no allocation), driven by one Time Manager task where the revised Time Manager exists (System 6.0.3 on), and by polling the clock on older systems — where a Time Manager task primed during a floppy write was found to hang the write.
- **The cooperative budget.** Under QEMU, and on SCSI before SCSI Manager 4.3, the File Manager completes calls *inside* the trap, so a copy loop would never give the event loop a turn. Each already-finished call costs a task a unit of budget; after 8 units, or a tick, it yields once.
- **Sleeping.** Between passes the loop sleeps in `WaitNextEvent` until the earliest deadline, waking early through `WakeUpProcess` when a completion routine runs.

## Cancellation

Dropping a future is how Rust cancels, and on the Mac a call in flight cannot always be recalled. Each source says what a drop does:

| Dropped while in flight | What happens |
|---|---|
| `sleep`, `timeout`'s timer | Taken off the queue |
| A file write | It still happens (the File Manager cannot cancel); its block and buffer are freed after it |
| A file read | Completes into the operation block, which is then freed |
| `File::open`, `create` | A file the open did open is closed in the background |
| A `File` without `close()` | Closed in the background; its error is lost (`close().await` reports it) |
| A MacTCP read | The receive stays with the stream; the next read gets its data |
| A `TcpStream` | `TCPAbort` and `TCPRelease` end its calls |
| An Open Transport connect | The endpoint is closed |
| A serial read | `KillIO` on the driver; a byte that already came is kept |

A retry after a cancel never takes an older call's result: a read or write future dropped while pending marks its call abandoned, and the next call is a new one.

At exit the layer's own hook runs first: MacTCP streams are released, serial requests killed, the Time Manager task removed, File Manager calls waited for, files still open closed, and Open Transport closed if the layer opened it. A program that quits in the middle of a download returns cleanly to the Finder.

## The sources

| Module | Calls |
|---|---|
| `aio::fs` | `create`, `remove_file`, `rename`, `metadata`, `read`, `write`, `read_dir`, `create_dir`, `flush_volume`; `File::{open, open_read, create, read_at, write_at, write_all_at, read, write, read_owned, write_owned, len, set_len, close}`. Flat calls by name, so they work on MFS and HFS. |
| `aio::net` | `TcpStream::{connect, read, write, write_all, shutdown, peer_addr}`, `lookup_host`. Open Transport where it is installed, MacTCP where it is not, `NetworkDown` otherwise. |
| `aio::serial` | `Serial::{open, read, write, write_all}` on the modem or printer port. |
| `aio::time` | `sleep`, `timeout`, `interval`, `Instant`, on `core::time::Duration`. |
| `aio::io` | `AsyncRead`, `AsyncWrite` and their `Ext` traits (`read_exact`, `read_until`, `read_to_end`, `write_all`), `BufReader`. |

`futures-util` (`join!`, `select_biased!`, `FuturesUnordered`) and `async-lock` (`Mutex` across awaits, `Semaphore`) build for both CPUs and run on this executor. With `std`, `spawn_blocking` runs a closure on a thread and awaits its result, and `io::Compat` adapts to `futures-io`.

## What it costs, and where it has run

Sizes for the 68k (`CODE` resources, fat LTO): `aio_tiny` — sleeps, a timeout and an asynchronous MFS write, no allocator — is about 26 KB and runs on a Macintosh 128K. A GUI window with tasks, files, serial and timers (`async_plus` without its self-test) is about 46 KB, 35 KB more than the same window written with blocking calls.

Measured in emulators (Snow for the compact Macs, QEMU for the Quadra 800 and Mac OS 9):

| Machine | What was seen |
|---|---|
| Macintosh 128K and 512K, System 1.1 and 2.0, MFS | A 4 KB asynchronous floppy write with 641–708 loop passes while it was in flight; serial loop-back |
| Macintosh Plus, System 3.0 | A 32 KB floppy write over 67–88 ticks with the timers still running; 100 ms sleeps landing at 100 ms; serial echo in 2 ticks |
| Macintosh Plus, System 6.0.8 | The revised Time Manager and `WaitNextEvent` in use |
| Quadra 800, System 7.6.1 | A 128 KB copy with the event loop's longest gap at one tick |
| Mac OS 9.2.1, PowerPC and 68k | 50 TCP echoes per stack, each one tick or less from completion to task; 8 connections at once; 64 KB fetched in 47–57 ms with a loop gap of 0–2 ms |

None of this has been run on real hardware yet.
