# The Toolbox belongs to the main thread

On Mac OS 8.6 and 9, a PowerPC program's `std::thread` threads are Multiprocessing Services tasks: preemptive, possibly on another processor. Elsewhere they are the Thread Manager's cooperative threads, and on a Macintosh Plus there are none. A preemptive task must not call the Toolbox; a cooperative thread may, and so a C program that works with cooperative threads can fail under preemption ([Threads](../history/threads.md)).

mac-toolbox-rs has one rule for every system, so that a program tested on a Quadra behaves the same on a G4:

> **Only the main thread calls the Toolbox.** Workers compute, and send their results back.

The rule is enforced twice: by the type system, at compile time, and by a check at run time for the calls the types cannot catch.

## At compile time: `!Send`

Rust lets a value move to another thread only if its type is `Send`, and lets it be shared between threads only if it is `Sync`. Every type through which the Toolbox is reached is neither:

- Handles and handle collections: `RawHandle`, `Handle<T>`, `HVec<T>`, `Hrc<T>`, `MacString`, `StringHandle` have `impl !Send`.
- Windows, dialogs, controls and TextEdit records hold raw Toolbox pointers, which are `!Send` already.
- The managers and contexts — `QuickDraw`, `OpenTransport`, `MacTcp`, the resource lists, `MenuBar`, the app's `AppContext` and `AppBuilder`, the drawing pens — carry a zero-sized `MainThreadOnly` marker. The GUI library's `Ui` and `Port` carry a raw pointer marker.

So the compiler refuses the mistake before the program runs:

```rust
let window = windows.create(&bounds, p!("Working"), true).unwrap();
let data: HVec<u8> = load();

std::thread::spawn(move || {
    window.set_title(p!("Done"));     // the window moved into a thread
    data.len()                        // and the handle
});
```

```text
error[E0277]: `*mut GrafPort` cannot be sent between threads safely
error[E0277]: `HVec<u8>` cannot be sent between threads safely
```

```rust
fn idle(&mut self, ctx: &mut Ctx) {
    std::thread::scope(|s| {
        s.spawn(|| ctx.get::<WindowManager>());    // even a scoped thread
    });
}
```

```text
error[E0277]: `MainThreadOnly` cannot be sent between threads safely
```

What stays `Send` is plain data: numbers, `String`, `Vec`, the GUI library's `Str` and `Words`, `Rect`, `Command`, `MacAllocator`, and the app's zero-sized manager names.

## At run time: `assert_main`

Some Toolbox functions take no value that could carry the marker — `sys_beep`, `Handle::new`, the drawing calls on the current port, `init_*`. With `std`, each of them starts with `main_thread::assert_main`, which panics off the main thread with a message that names the call and the program's line:

```text
thread '<unnamed>' panicked at src/main.rs:41:9:
sound::sys_beep called off the main thread: only the main thread may call the Toolbox
(send it what to do through a std::sync::mpsc channel)
```

The main thread is recognized by its stack: the range the C library gives it at start-up, read once by a constructor before `main`. Without `std` there are no threads, and the check compiles to nothing.

## Getting results back

Results come back through plain `std`: a `std::sync::mpsc` channel, an `Arc<Mutex<…>>` or atomics. The main thread empties the channel where the framework gives it a turn — in `Application::idle`, or in the GUI library's `ui`:

```rust
struct App {
    results: Option<mpsc::Receiver<u64>>,
    total: u64,
    window: Option<WindowHandle>,
}

impl Application for App {
    fn init(&mut self, ctx: &mut Ctx) {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for batch in 0..40 {
                tx.send(count_primes(batch)).ok();      // plain data crosses
                main_thread::wake();                    // optional: don't sleep before looking
            }
        });
        self.results = Some(rx);
        // …
    }

    fn idle(&mut self, ctx: &mut Ctx) {
        if let Some(rx) = &self.results {
            for n in rx.try_iter() {
                self.total += n;
                self.invalidate(ctx);                   // the main thread draws
            }
        }
    }
    // …
}
```

`main_thread::wake()` may be called from any thread. It only marks that something came — it calls nothing in the Toolbox — and the event loop's next sleep is then zero ticks.

## Why one rule for every system

The alternative — "cooperative threads may call the Toolbox" — is true on a 68k Mac and false on Mac OS 9 under Multiprocessing Services. A program written to it works in testing and corrupts the heap on another machine. With one rule, a program that compiles and runs on a Quadra 800 with cooperative threads runs the same on a G4 with preemptive ones: the compiler checked the same things for both.

[Threads](../building/threads.md) covers the rest: how handle memory is lent to workers, what happens on each system, and what a thread that never yields does.
