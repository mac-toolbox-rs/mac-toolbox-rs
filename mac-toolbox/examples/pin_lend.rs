//! pin_lend: handle memory given to threads, both ways, with a live window.
//!
//! The program keeps a 256 KB work buffer in a handle (from temporary memory
//! where the system has it, otherwise from the application heap:
//! `RawHandle::try_new_large`) and gives it to threads in the two ways the
//! framework has, in safe Rust:
//!
//! 1. **Lend** (`lend_mut`, `lend`): the main thread locks the handle and
//!    gets a guard; four `std::thread::scope` workers each take a quarter
//!    of the slice, first to fill it, then to checksum it. The borrow
//!    checker makes them end before the guard unlocks the handle.
//! 2. **Hand over** (`pin`): the handle becomes a `Pinned<[u8]>`, which is
//!    `Send`, and goes over a channel to a worker that keeps it for a few
//!    seconds (rounds of work on every byte, with progress sent back), while
//!    the window animates and the main thread allocates, resizes and
//!    compacts other handles. The `Pinned` comes back over a channel with
//!    the result and is unpinned on the main thread.
//! 3. **A resource's data:** the program's `STR#` 200, loaded by the
//!    Resource Manager and copied into a handle of the program's own
//!    (`Resource::to_handle`; the Resource Manager's own handle is never
//!    lent), lent read-only to a worker that checksums it.
//!
//! Each check prints a `PASS` or `FAIL` line to the console window; when all
//! have run the program keeps the line `pin_lend: N/N PASS` in memory (the
//! emulator runner's marker) and in the window. Without threads (a Macintosh
//! Plus) the same work runs on the main thread, the lent slices and the
//! `Pinned` just the same.
//!
//! Build (PowerPC): cargo build -p mac-toolbox --features std --example pin_lend --release
//!        --target powerpc-unknown-macos9 -Zbuild-std=std,panic_abort
//!        (68k: --target m68k-unknown-macosclassic)
#![forbid(unsafe_code)]

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
fn main() {
    program::main()
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod program {
    use std::fmt::Write as _;
    use std::hint::black_box;
    use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
    use std::thread;
    use std::time::{Duration, Instant};

    use mac_toolbox::handle::{Pinned, RawHandle};
    use mac_toolbox::main_thread;
    use mac_toolbox::mem;
    use mac_toolbox::prelude::*;
    use mac_toolbox::resources::{ResType, Resource};
    use mac_toolbox::strings::Pstr255;

    #[menu_rsrc(id = 128, title = "\x14")]
    pub enum AppleMenu {
        #[item("About pin_lend")]
        About,
    }

    #[menu_rsrc(id = 129, title = "File")]
    pub enum FileMenu {
        #[item("Quit", cmd = 'Q')]
        Quit,
    }

    #[menu_bar_rsrc]
    pub enum MenuSelection {
        Apple(AppleMenu),
        File(FileMenu),
    }

    /// The program's own data, which the Resource Manager loads into a handle.
    #[resource(STRn, id = 200, name = "Lent text")]
    const LENT_TEXT: StringListResource = string_list![
        "A handle's block can be lent to scoped threads while the main thread holds the lock,",
        "or handed over as a Pinned block that a worker keeps while the event loop goes on.",
        "Either way the block is locked and cannot move, and only the main thread",
        "calls the Memory Manager: a Pinned dropped on a worker comes back to it.",
        "The quick brown fox jumps over the lazy dog, 0123456789 times."
    ];

    const BUFFER: usize = 256 * 1024;
    const WORKERS: usize = 4;
    /// The pinned worker's rounds over the whole buffer, a pause after each.
    const ROUNDS: u32 = 8;
    const PAUSE: Duration = Duration::from_millis(300);
    const BOUNDS: Rect = Rect::new(44, 8, 236, 504);
    const CHECKS: u32 = 6;

    /// The byte the fill pass writes at `i`. (Byte and 16-bit arithmetic
    /// only, which the 68000 has instructions for: a Macintosh Plus runs
    /// every pass on its main thread.)
    fn pattern(i: usize) -> u8 {
        (i as u8).wrapping_mul(31) ^ (i >> 9) as u8
    }

    /// One round of the pinned worker's work on a byte.
    fn round(b: u8, r: u32) -> u8 {
        b.wrapping_mul(5).wrapping_add(r as u8 | 1)
    }

    /// A checksum of `bytes` at offset `base`, which adds up over chunks.
    fn checksum(base: usize, bytes: &[u8]) -> u32 {
        bytes.iter().enumerate().fold(0u32, |s, (i, &b)| {
            let weight = ((base + i) as u16 & 0xFF) + 1;
            s.wrapping_add(((b as u16 + 1).wrapping_mul(weight)) as u32)
        })
    }

    /// What the pinned worker sends to the window. The channels carry
    /// boxes: a pointer-sized message keeps `send`'s result in a register.
    /// (Today's m68k code generator miscompiles a call that returns a
    /// larger result through memory from an internal function: the callee
    /// pops four bytes that were never pushed, which can overwrite that
    /// result. Boxing keeps the example clear of it.)
    enum FromWorker {
        Progress(u32),
        Done { buffer: Pinned<[u8]>, sum: u32, ptr_start: usize, ptr_end: usize },
    }

    /// The pinned worker: waits for the buffer, keeps it for `ROUNDS`
    /// rounds, then sends it back with the checksum.
    fn pinned_worker(jobs: Receiver<Box<Pinned<[u8]>>>, to_main: Sender<Box<FromWorker>>) {
        let Ok(buffer) = jobs.recv() else { return };
        run_pinned_job(*buffer, |m| {
            let _ = to_main.send(Box::new(m));
            main_thread::wake();
        }, true);
    }

    /// The pinned job itself, on whichever thread has the buffer.
    fn run_pinned_job(mut buffer: Pinned<[u8]>, mut send: impl FnMut(FromWorker), pause: bool) {
        let ptr_start = buffer.as_ptr() as *const u8 as usize;
        for r in 0..ROUNDS {
            for b in buffer.iter_mut() {
                *b = round(*b, r);
            }
            send(FromWorker::Progress(r + 1));
            if pause {
                thread::sleep(PAUSE);
            }
        }
        let sum = checksum(0, &buffer);
        let ptr_end = buffer.as_ptr() as *const u8 as usize;
        send(FromWorker::Done { buffer, sum, ptr_start, ptr_end });
    }

    enum Phase {
        /// The pinned buffer is with the worker.
        Pinned { since: Instant, frames_at_start: u32 },
        Finished,
    }

    struct PinLend {
        window: Option<WindowHandle>,
        /// The buffer while it is the main thread's.
        buffer: Option<RawHandle>,
        from_temp: bool,
        threads: bool,
        phase: Phase,
        to_worker: Option<Sender<Box<Pinned<[u8]>>>>,
        from_worker: Option<Receiver<Box<FromWorker>>>,
        rounds_done: u32,
        /// Frames drawn while the buffer was pinned, and the event loop's idle passes.
        frames: u32,
        idle_passes: u32,
        /// Handles the main thread churns while the buffer is pinned.
        churn: Vec<RawHandle>,
        churn_moves: u32,
        passed: u32,
        lines: Vec<String>,
        marker: String,
    }

    impl PinLend {
        fn check(&mut self, ok: bool, what: String) {
            let line = format!("{} {what}", if ok { "PASS" } else { "FAIL" });
            println!("pin_lend: {line}");
            self.passed += ok as u32;
            self.lines.push(line);
        }

        /// 1. Lend the buffer to four scoped workers: fill it, then checksum it.
        fn lend_passes(&mut self) {
            let threads = self.threads;
            let Some(buffer) = self.buffer.as_mut() else { return };
            let chunk = BUFFER / WORKERS;
            let mut on_threads = 0;
            {
                let mut lent = buffer.lend_mut();
                thread::scope(|s| {
                    for (k, part) in lent.chunks_mut(chunk).enumerate() {
                        // Each worker gets its own `&mut [u8]` quarter.
                        let mut fill = move || {
                            for (i, b) in part.iter_mut().enumerate() {
                                *b = pattern(k * chunk + i);
                            }
                        };
                        if threads {
                            s.spawn(fill);
                            on_threads += 1;
                        } else {
                            fill();
                        }
                    }
                });
            } // every worker has ended; the handle's state is put back here
            let mut sums = [0u32; WORKERS];
            {
                let lent = buffer.lend();
                let whole: &[u8] = &lent;
                thread::scope(|s| {
                    let mut handles = Vec::new();
                    for (k, part) in whole.chunks(chunk).enumerate() {
                        // `&[u8]` is `Send` (u8 is `Sync`), so each worker reads a quarter.
                        if threads {
                            handles.push((k, Some(s.spawn(move || checksum(k * chunk, part))), 0));
                        } else {
                            handles.push((k, None, checksum(k * chunk, part)));
                        }
                    }
                    for (k, h, here) in handles {
                        sums[k] = match h {
                            Some(h) => h.join().unwrap_or(0),
                            None => here,
                        };
                    }
                });
            }
            let parallel = sums.iter().fold(0u32, |a, &s| a.wrapping_add(s));
            let serial = buffer.with_bytes(|b| checksum(0, b));
            // The expected sum, from the pattern itself (no second 256 KB copy).
            let expected = (0..BUFFER).fold(0u32, |s, i| {
                let weight = (i as u16 & 0xFF) + 1;
                s.wrapping_add(((pattern(i) as u16 + 1).wrapping_mul(weight)) as u32)
            });
            let size = buffer.size();
            self.check(
                parallel == expected && serial == expected && size == BUFFER,
                format!("lend: {WORKERS} scoped workers filled and summed {BUFFER} bytes ({on_threads} on threads), sum {parallel:x}"),
            );
        }

        /// 2. Hand the buffer over to the long-running worker.
        fn start_pinned(&mut self) {
            let Some(buffer) = self.buffer.take() else { return };
            let pinned = buffer.pin();
            match (self.to_worker.take(), self.threads) {
                (Some(tx), true) => {
                    if let Err(back) = tx.send(Box::new(pinned)) {
                        // The worker is gone: do the job here.
                        self.run_here(*back.0);
                        return;
                    }
                    self.phase = Phase::Pinned { since: Instant::now(), frames_at_start: self.frames };
                }
                _ => self.run_here(pinned),
            }
        }

        /// No threads: the same job on the main thread, through the same `Pinned`.
        fn run_here(&mut self, pinned: Pinned<[u8]>) {
            let (tx, rx) = mpsc::channel();
            run_pinned_job(pinned, |m| { let _ = tx.send(Box::new(m)); }, false);
            self.from_worker = Some(rx);
            self.phase = Phase::Pinned { since: Instant::now(), frames_at_start: self.frames };
        }

        /// While the buffer is pinned: allocate, resize and compact other
        /// handles, and see that they move (the pinned block must not).
        fn churn(&mut self) {
            let before: Vec<usize> = self.churn.iter().map(|h| h.with_bytes(|b| b.as_ptr() as usize)).collect();
            self.churn.push(RawHandle::new_clear(2048 + 64 * (self.idle_passes as usize % 16)));
            if self.churn.len() > 12 {
                self.churn.remove(self.idle_passes as usize % 6);
            }
            if let Some(h) = self.churn.last_mut() {
                let _ = h.resize(3000);
            }
            mem::compact_mem(usize::MAX >> 1);
            let after: Vec<usize> = self.churn.iter().map(|h| h.with_bytes(|b| b.as_ptr() as usize)).collect();
            self.churn_moves += before.iter().zip(&after).filter(|(a, b)| a != b).count() as u32;
        }

        fn read_worker(&mut self) {
            let Some(rx) = self.from_worker.as_ref() else { return };
            loop {
                match rx.try_recv().map(|m| *m) {
                    Ok(FromWorker::Progress(r)) => self.rounds_done = r,
                    Ok(FromWorker::Done { buffer, sum, ptr_start, ptr_end }) => {
                        self.finish_pinned(buffer, sum, ptr_start, ptr_end);
                        return;
                    }
                    Err(TryRecvError::Empty) => return,
                    Err(TryRecvError::Disconnected) => {
                        self.from_worker = None;
                        return;
                    }
                }
            }
        }

        fn finish_pinned(&mut self, pinned: Pinned<[u8]>, sum: u32, ptr_start: usize, ptr_end: usize) {
            let (ms, frames) = match self.phase {
                Phase::Pinned { since, frames_at_start } => (since.elapsed().as_millis(), self.frames - frames_at_start),
                Phase::Finished => (0, 0),
            };
            self.phase = Phase::Finished;
            let len = pinned.len();
            let mut buffer = pinned.unpin_raw();
            // The worker's sum is that of the bytes that came back, and every
            // 61st byte is what the rounds make of the pattern.
            let (here, sampled) = {
                let lent = buffer.lend();
                let sampled = (0..BUFFER).step_by(61).all(|i| lent[i] == (0..ROUNDS).fold(pattern(i), round));
                (checksum(0, &lent), sampled)
            };
            let expected = if sampled { here } else { here ^ 1 };
            let unlocked = !buffer.is_locked() && !buffer.is_purgeable();
            self.check(
                sum == expected && here == expected && len == BUFFER && buffer.size() == BUFFER && unlocked,
                format!("pin: the worker kept it {ms} ms, {ROUNDS} rounds, sum {sum:x}; unpinned, unlocked"),
            );
            self.check(ptr_start == ptr_end, format!("pin: the pinned block stayed at {ptr_start:x}"));
            let live = !self.threads || frames >= 10;
            self.check(
                live,
                format!("pin: the window drew {frames} frames meanwhile; other handles moved {} times", self.churn_moves),
            );
            self.churn.clear();
            self.buffer = Some(buffer);
            self.resource_pass();
        }

        /// 3. A copy of the program's `STR#` 200, lent read-only to a worker.
        fn resource_pass(&mut self) {
            let Some(text) = Resource::get(ResType::new(b"STR#"), 200) else {
                self.check(false, "resource: STR# 200 not found".into());
                return;
            };
            let here = text.with_data(|b| checksum(0, b));
            let size = text.size();
            let Some(mut copy) = text.to_handle() else {
                self.check(false, "resource: STR# 200 could not be loaded or copied".into());
                return;
            };
            let (sum, on_thread) = {
                let lent = copy.lend();
                let bytes: &[u8] = &lent;
                if self.threads {
                    thread::scope(|s| (s.spawn(move || checksum(0, bytes)).join().unwrap_or(0), true))
                } else {
                    (checksum(0, bytes), false)
                }
            }; // the copy's state is put back here
            drop(copy);
            self.check(
                sum == here && size > 300,
                format!("resource: STR# 200 ({size} bytes) copied, lent read-only, checksum {sum:x} ({})", if on_thread { "on a thread" } else { "here" }),
            );
            // The two checks that need no thread: a buffer from `try_new_buffer`, dropped here.
            let small = Pinned::try_new_buffer(4096).map(|p| p.iter().all(|&b| b == 0) && p.len() == 4096);
            self.check(small == Ok(true), "pin: Pinned::try_new_buffer(4096) zeroed, dropped on the main thread".into());
            self.marker = format!("pin_lend: {}/{} {}", black_box(self.passed), CHECKS, if self.passed == CHECKS { "PASS" } else { "FAIL" });
            println!("{}", self.marker);
            self.invalidate();
        }

        fn invalidate(&self) {
            if let Some(ref w) = self.window {
                w.inval_rect(&BOUNDS.to_local());
            }
        }

        fn draw(&mut self, ctx: &mut Ctx) {
            let Some(ref window) = self.window else { return };
            let mut windows = ctx.get::<WindowManager>();
            let port = windows.set_port(window);
            let area = BOUNDS.to_local();
            port.erase_rect(&area);
            if let Phase::Pinned { .. } = self.phase {
                self.frames += 1;
            }
            // The animation: a block that runs along the top, one step a frame.
            let x = (self.frames % 60) as i16 * 8;
            port.paint_rect(&Rect::new(4, 10 + x, 12, 18 + x));
            let mut v = 30;
            let mut line = Pstr255::new();
            let mut show = |text: &str| {
                line.clear();
                let _ = line.write_str(text);
                port.move_to(10, v);
                port.draw_string(&line);
                v += 15;
            };
            show(&format!(
                "buffer: {} KB from {}; threads: {}",
                BUFFER / 1024,
                if self.from_temp { "temporary memory" } else { "the application heap" },
                if self.threads { "yes" } else { "none" }
            ));
            if let Phase::Pinned { .. } = self.phase {
                show(&format!("pinned, with the worker: round {}/{ROUNDS}; frame {}", self.rounds_done, self.frames));
            }
            for l in &self.lines {
                show(l);
            }
            if !self.marker.is_empty() {
                show(&self.marker);
            }
        }
    }

    impl Application for PinLend {
        fn new() -> Self {
            Self {
                window: None,
                buffer: None,
                from_temp: false,
                threads: false,
                phase: Phase::Finished,
                to_worker: None,
                from_worker: None,
                rounds_done: 0,
                frames: 0,
                idle_passes: 0,
                churn: Vec::new(),
                churn_moves: 0,
                passed: 0,
                lines: Vec::new(),
                marker: String::new(),
            }
        }

        fn init(&mut self, ctx: &mut Ctx) {
            ctx.get::<MenuManager>().setup::<MenuSelection>();
            let w = ctx.get::<WindowManager>().create(&BOUNDS, p!("pin_lend"), true);
            if let Some(ref w) = w {
                w.show();
            }
            self.window = w;

            let buffer = match RawHandle::try_new_large(BUFFER) {
                Ok(b) => b,
                Err(e) => {
                    self.check(false, format!("no {BUFFER}-byte buffer: {e}"));
                    return;
                }
            };
            self.from_temp = !buffer.in_application_heap();
            println!("pin_lend: buffer of {BUFFER} bytes from {}", if self.from_temp { "temporary memory" } else { "the application heap" });
            self.buffer = Some(buffer);

            // The long-running worker, waiting for the pinned buffer.
            let (jobs_tx, jobs_rx) = mpsc::channel();
            let (to_main, from_worker) = mpsc::channel();
            match thread::Builder::new().name("pinned".into()).spawn(move || pinned_worker(jobs_rx, to_main)) {
                Ok(_) => {
                    self.threads = true;
                    self.to_worker = Some(jobs_tx);
                    self.from_worker = Some(from_worker);
                }
                Err(e) => println!("pin_lend: no threads ({:?}): the work runs on the main thread", e.kind()),
            }

            self.lend_passes();
            self.start_pinned();
            self.invalidate();
        }

        fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
            match event {
                Event::MenuSelect(raw) => match raw.as_menu::<MenuSelection>() {
                    Some(MenuSelection::File(FileMenu::Quit)) => Command::Quit,
                    _ => Command::None,
                },
                Event::KeyDown(key) if key.modifiers().command() && matches!(key.char_code(), b'q' | b'Q') => {
                    Command::Quit
                }
                Event::Update(id) if self.window.as_ref().map(|w| w.id()) == Some(id) => {
                    self.draw(ctx);
                    Command::None
                }
                Event::MouseDown(e) => {
                    let _ = e.find_window().default_behavior(&e, &ctx.drag_bounds());
                    Command::None
                }
                _ => Command::None,
            }
        }

        fn idle(&mut self, _ctx: &mut Ctx) {
            if let Phase::Pinned { .. } = self.phase {
                self.idle_passes += 1;
                if self.idle_passes % 4 == 0 {
                    self.churn();
                }
                self.invalidate();
            }
            self.read_worker();
        }
    }

    pub fn main() {
        AppBuilder::new().standard().run::<PinLend>();
    }
}
