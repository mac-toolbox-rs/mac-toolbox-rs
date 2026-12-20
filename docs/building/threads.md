# Threads

With the `std` feature, a program has `std::thread`. What a thread is depends on the Mac it runs on:

| Mac | `std::thread` is | What a thread that never waits does |
|---|---|---|
| PowerPC, Mac OS 8.6 and 9 | A Multiprocessing Services task: preemptive, on any processor | Takes a processor's time; the window goes on |
| PowerPC before 8.6, and every 68k with the Thread Manager (built into System 7.5; an extension for earlier System 7) | A Thread Manager cooperative thread | Holds the whole Mac until it stops |
| A Macintosh Plus with System 6 or earlier | Nothing: `thread::Builder::spawn` gives `WouldBlock`, `thread::spawn` panics | — |

!!! note "On a branch"
    The thread rules, `main_thread` and handle lending described here are on the branch `mac-toolbox-async`, not yet merged.

## One rule

A preemptive task must not call the Toolbox. A cooperative thread may, and that is how a C program goes wrong: it works with the Thread Manager on a Quadra and fails under Multiprocessing Services ([Threads: Thread Manager and Multiprocessing Services](../history/threads.md)). mac-toolbox-rs keeps one rule on every system, so a program tested on one behaves on the other:

**Only the main thread calls the Toolbox.** Threads compute and do std I/O; they send results back as plain data; the main thread draws.

The rule is checked twice ([The Toolbox belongs to the main thread](../safety/main-thread.md)):

- **At compile time.** Every type through which the Toolbox is reached is `!Send`: windows, dialogs, controls, TextEdit, handles, `MacString`, the app's context, the GUI's `Ui`. Moving one into `thread::spawn` is error E0277.
- **At run time.** A free function that takes no such value — `sys_beep`, `Handle::new`, `init_*`, the drawing calls, menus — starts with `main_thread::assert_main`, which panics off the main thread with a message that names the call and what to do instead.

```rust
thread::spawn(|| sys_beep(1));
// panics on the worker:
// sound::sys_beep called off the main thread: only the main thread may call
// the Toolbox (send it what to do through a std::sync::mpsc channel)
```

## A worker and a window

`examples/threads_window.rs` (in the `mac-toolbox` facade) has two workers beside a window: a *spinner* that counts and never yields, and a *computer* that finds primes in 40 batches and sends each result through a channel. Here is its shape, shortened:

```rust
#![forbid(unsafe_code)]

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use mac_toolbox::main_thread;
use mac_toolbox::prelude::*;

/// One batch's result: plain data, so it is `Send`.
struct Found { batch: u32, primes: u32, largest: u64, sent: Instant }

fn computer(tx: Sender<Found>) {
    let mut candidate = 1u64;
    for batch in 1..=40 {
        let mut primes = 0;
        for _ in 0..50 {
            candidate += 1;
            while !is_prime(candidate) { candidate += 1; }
            primes += 1;
        }
        if tx.send(Found { batch, primes, largest: candidate, sent: Instant::now() }).is_err() {
            return;                                   // the program is quitting
        }
        main_thread::wake();                          // optional: look now
        thread::sleep(Duration::from_millis(137));
    }
}

struct ThreadsWindow {
    window: Option<WindowHandle>,
    rx: Option<Receiver<Found>>,
    no_threads: Option<String>,
    last: Option<Found>,
}

impl Application for ThreadsWindow {
    fn new() -> Self { Self { window: None, rx: None, no_threads: None, last: None } }

    fn init(&mut self, ctx: &mut Ctx) {
        ctx.get::<MenuManager>().setup::<MenuSelection>();
        self.window = ctx.get::<WindowManager>().create(&BOUNDS, p!("Threads"), true);

        let (tx, rx) = mpsc::channel();
        match thread::Builder::new().name("computer".into()).spawn(move || computer(tx)) {
            Ok(_) => self.rx = Some(rx),
            Err(e) => self.no_threads = Some(format!("{:?}", e.kind())),   // a Plus: WouldBlock
        }
    }

    fn idle(&mut self, _ctx: &mut Ctx) {
        let Some(rx) = &self.rx else { return };
        loop {
            match rx.try_recv() {
                Ok(found) => { self.last = Some(found); self.invalidate(); }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => { self.rx = None; break; }
            }
        }
    }
    // update: draw self.last on Event::Update; menus as in any application
}

fn main() {                                           // with std: a plain fn main
    AppBuilder::new().standard().run::<ThreadsWindow>();
}
```

What to notice:

- **No message type of the framework's, no sender wrapper.** It is `std::sync::mpsc`, an `Arc<Mutex<…>>` or atomics, as in any Rust program.
- **The receiver is emptied where the main thread has a turn**: `Application::idle` in the application framework, the window's `ui` in the GUI library (which, while threads run, gets a pass with no event for this), or before each `wait_next_event` in a loop of the program's own.
- **A Mac without threads is an `Err`, not a crash.** The same binary runs on a Plus and says so in its window.

### `main_thread::wake()`

While a thread runs, the event loops sleep at most one tick in `WaitNextEvent`, so a result is seen within about 17 ms. `main_thread::wake()` may be called from any thread: it only marks that something came — it calls nothing in the Toolbox, since even `WakeUpProcess` is not on Apple's list of calls a task may make — and the loop's next sleep is zero ticks.

Measured with `threads_window`, from the worker's `send` to the window having drawn the result:

| Machine | Threads | Without `wake` | With `wake` |
|---|---|---|---|
| Mac OS 9.2.1, PowerPC (QEMU) | Preemptive | 20 to 39 ms on average | 14 to 19 ms |
| Quadra 800, System 7.6.1 | Cooperative | 17 to 20 ms | 3 to 6 ms |
| Macintosh Plus, System 3.0 | None | "no threads on this Mac: WouldBlock" | |

### The thread that never yields

The spinner shows the difference between the two kinds of thread. On Mac OS 9 the window stays live beside it: the event loop called `idle` about 440 times in 9 seconds, and its longest pause was 0.35 s, at start-up. On the Quadra 800 the threads are cooperative, the spinner never waits, and the window stands still for the spinner's 12 seconds; then the 40 results come.

A cooperative thread runs only when the running thread waits: in `thread::sleep`, on a lock, in a channel's `recv`, in I/O. A long computation on 68k should wait now and then — a `thread::yield_now()` every few thousand turns is enough — or run in [async](async.md) pieces on the main thread instead.

### Modal dialogs

A modal dialog has its own loop inside the Toolbox (`ModalDialog`, `Alert`). With `std` and threads running, the framework passes these calls a filter procedure that yields to the threads on null events and update events, so a worker is not stopped by an alert. The GUI library's modal loop also ends the call now and then so that `ui` can read the channel.

## Handles and threads

Handles are never `Send`: a relocatable block belongs to the Memory Manager, and the Memory Manager belongs to the main thread. Yet the data in a handle is what a worker most often wants. There are two ways to give it.

### Lend: a scoped borrow

`lend()` and `lend_mut()` lock the block and give a guard that dereferences to a slice ([Handles](../safety/handles.md)). The guard is not `Send` either, but the slice is, and `std::thread::scope` lets workers borrow it. The scope ends every worker before the code after it runs, so the guard outlives them all, and the block cannot move or be freed while a worker reads it:

```rust
let mut buffer = RawHandle::try_new_large(256 * 1024)?;      // temporary memory if there is any

{
    let mut lent = buffer.lend_mut();                        // HGetState, MoveHHi, HLock
    thread::scope(|s| {
        for (k, part) in lent.chunks_mut(64 * 1024).enumerate() {
            s.spawn(move || {                                // each worker its own &mut quarter
                for (i, b) in part.iter_mut().enumerate() {
                    *b = pattern(k * 64 * 1024 + i);
                }
            });
        }
    });                                                      // every worker has ended here
}                                                            // HSetState: the old state is back

buffer.resize(512 * 1024)?;                                  // fine: nothing is lent any more
```

The borrow checker refuses the mistakes:

```rust
let lent = buffer.lend();
buffer.resize(512 * 1024)?;            // error[E0502]: cannot borrow `buffer` as mutable
                                        // because it is also borrowed as immutable

let lent = buffer.lend();
thread::spawn(move || lent[0]);        // error[E0277]: `Lent<'_, [u8]>` cannot be sent
                                        // between threads safely

let lent = buffer.lend();
let part = &lent[..];
thread::spawn(move || part[0]);        // error[E0597]: `lent` does not live long enough
                                        // (a plain thread may outlive the guard; use scope)
```

### Pin: hand it over

A worker that keeps the data longer than one call — across several turns of the event loop — needs it handed over. `pin()` consumes the handle on the main thread, locks the block high and makes it non-purgeable, and returns a `Pinned<[u8]>` (or `Pinned<[T]>`, `Pinned<T>`), which is `Send`. It dereferences to the data and has no Memory Manager method:

```rust
// On the main thread:
let pinned: Pinned<[u8]> = buffer.pin();
jobs.send(pinned)?;                                 // to a long-running worker

// On the worker:
let mut buffer = jobs.recv()?;
for b in buffer.iter_mut() { *b = transform(*b); }
results.send(Done { buffer, sum })?;                // back to the main thread
main_thread::wake();

// On the main thread, in idle:
if let Ok(Done { buffer, sum }) = results.try_recv() {
    let mut handle = buffer.unpin_raw();            // a RawHandle again: unlocked, movable
    handle.resize(new_len)?;
}
```

While the block is pinned, the main thread can allocate, resize and compact other handles freely: `pin_lend` checks that other handles move and the pinned one does not.

**A `Pinned` dropped on a worker is not lost.** Freeing it there would be a Memory Manager call off the main thread. Instead the drop writes a link into the block's own first eight bytes and pushes it on a lock-free list — no allocation, no Toolbox call, no lock. The main thread disposes of the blocks on that list at its next wait in the event loop (`handle::reclaim_returned()`), and at exit. This also covers a worker that panics while it holds one, when the program is built for unwinding.

The pattern: **lend for one job, pin only while a worker holds the data**, and keep both short. A locked block is a rock in the heap.

### What was run

`pin_lend` (256 KB lent to four scoped workers, then pinned to a worker while the main thread churns other handles) passed 6 of 6 checks on Mac OS 9.2.1 as PowerPC and as 68k and on a Quadra 800. Under preemption (Mac OS 9.2.1, std threads as MP tasks) a stress run dropped 1,320,000 pinned blocks from four workers while the main thread drained them, with the count exact and free memory unchanged; scoped workers read and wrote a lent block while the main thread moved other handles 12,000 to 890,000 times, and the lent block never moved. On PowerPC the list's push is a real `lwarx`/`stwcx.` compare-and-swap; on 68k the atomics are plain loads and stores, which is sound only because threads there are cooperative.

## From async code

An async task can give a computation to a thread and await it: `aio::spawn_blocking(|| count_words(&text)).await` (with `std`). The task waits without blocking the event loop, and the closure runs off the main thread. See [Async and await](async.md).

## What is not done

- On 68k, std code can meet an LLVM code generation bug: an internal function that returns a structure through memory pops four bytes it never pushed. `pin_lend` boxes its channel messages to keep `send`'s result pointer-sized. See [Status](../reference/status.md).
- With the toolchain as installed today, `std::thread` is cooperative on every machine, Mac OS 9 PowerPC included; the preemptive runs above used a build of std and the C library from the Multiprocessing Services work.
