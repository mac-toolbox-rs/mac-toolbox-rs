//! fetch_threads: what `async_fetch` does, the threads + `mpsc` way, to
//! compare the two (code size, and how the window keeps up). No `unsafe`.
//!
//! A `std::thread` worker does the blocking calls (`std::net`, `std::fs`)
//! and sends its progress to the window through a `std::sync::mpsc`
//! channel; the window empties the channel on its timer (`every(1)`) and
//! measures the longest gap between two of those runs. Cancelling sets a
//! flag the worker reads between chunks: a blocking call in progress cannot
//! be stopped.
//!
//! At start: 64 KB downloaded into `std-test:Fetched T` (the runner's echo
//! server sends a greeting line, then echoes 2 KB chunks of a known pattern),
//! read back and compared, then `std-result.txt` with the checks and the
//! marker `FETCH-THREADS k/k PASS`. Then Fetch (Return) downloads 8 MB into
//! `Fetched T2`; Escape cancels; Quit ends.
//!
//! With std only (Mac OS 9 PowerPC in the runner, `--net --os9-volume`).
#![forbid(unsafe_code)]

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {
    println!("fetch_threads runs on a classic Mac only");
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
fn main() {
    program::main()
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod program {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use mac_toolbox::gui::*;

    const SERVER: ([u8; 4], u16) = ([10, 0, 2, 2], 47652);
    const CHUNK: usize = 2048;
    const AUTO_BYTES: u32 = 64 * 1024;
    const BIG_BYTES: u32 = 8 * 1024 * 1024;

    fn pattern(pos: u32) -> u8 {
        (pos.wrapping_mul(31) ^ (pos >> 9)) as u8
    }

    enum Msg {
        Greeting(String),
        Bytes(u32),
        Done(std::io::Result<u32>, u32),
    }

    /// The worker: blocking calls, progress through the channel.
    fn download(total: u32, path: &'static str, stop: Arc<AtomicBool>, tx: Sender<Msg>) {
        let t0 = Instant::now();
        let r = (|| -> std::io::Result<u32> {
            let addr: SocketAddr = SERVER.into();
            let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
            s.set_read_timeout(Some(Duration::from_secs(10)))?;
            let mut line = Vec::new();
            let mut b = [0u8; 64];
            while !line.contains(&b'\n') {
                let n = s.read(&mut b)?;
                if n == 0 {
                    return Err(std::io::ErrorKind::UnexpectedEof.into());
                }
                line.extend_from_slice(&b[..n]);
            }
            let _ = tx.send(Msg::Greeting(String::from_utf8_lossy(&line).trim_end().to_string()));
            let mut f = std::fs::File::create(path)?;
            let (mut out, mut back) = (vec![0u8; CHUNK], vec![0u8; CHUNK]);
            let mut pos = 0u32;
            while pos < total {
                if stop.load(Ordering::Relaxed) {
                    return Err(std::io::ErrorKind::Interrupted.into());
                }
                let n = CHUNK.min((total - pos) as usize);
                for (i, b) in out[..n].iter_mut().enumerate() {
                    *b = pattern(pos + i as u32);
                }
                s.write_all(&out[..n])?;
                s.read_exact(&mut back[..n])?;
                f.write_all(&back[..n])?;
                pos += n as u32;
                let _ = tx.send(Msg::Bytes(pos));
                mac_toolbox::main_thread::wake();
            }
            f.sync_all()?;
            Ok(pos)
        })();
        let _ = tx.send(Msg::Done(r, t0.elapsed().as_millis() as u32));
        mac_toolbox::main_thread::wake();
    }

    fn start(total: u32, path: &'static str) -> std::io::Result<(Receiver<Msg>, Arc<AtomicBool>)> {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::Builder::new().spawn(move || download(total, path, flag, tx))?;
        Ok((rx, stop))
    }

    struct Job {
        rx: Receiver<Msg>,
        stop: Arc<AtomicBool>,
        auto: bool,
    }

    struct Fetch {
        greeting: Str<60>,
        kb: u16,
        total_kb: u16,
        gap: u16,
        status: Words,
        job: Option<Job>,
        last: Option<Instant>,
        report: String,
        fetches: u16,
        cancels: u16,
        bytes: u32,
    }

    #[window(id = 128, title = "Fetch (threads)", at = (40, 60))]
    impl Fetch {
        fn ui(&mut self, ui: &mut Ui<Self>) {
            if ui.every(1) {
                let now = Instant::now();
                if let (Some(last), Some(_)) = (self.last, &self.job) {
                    let gap = now.duration_since(last).as_millis().min(65535) as u16;
                    self.gap = self.gap.max(gap);
                }
                self.last = Some(now);
                self.drain();
            }
            ui.horizontal(|ui| {
                ui.label("Greeting:");
                ui.add_sized([240, 16], Label::new(&self.greeting));
            });
            ui.horizontal(|ui| {
                ui.label("Received KB:");
                ui.label(self.kb);
                ui.label("of");
                ui.label(self.total_kb);
            });
            ui.horizontal(|ui| {
                ui.label("Gap ms:");
                ui.label(self.gap);
            });
            ui.horizontal(|ui| {
                ui.label("Status:");
                ui.add_sized([200, 16], Label::new(self.status));
            });
            ui.horizontal(|ui| {
                if ui.add_enabled(self.job.is_none(), Button::new("Fetch").default()).clicked() {
                    self.fetches += 1;
                    self.begin(BIG_BYTES, "/std-test/Fetched T2", false);
                }
                if ui.add_enabled(self.job.is_some(), Button::new("Cancel")).clicked() {
                    self.cancel();
                }
            });
            if ui.key_pressed() == Some(27) {
                self.cancel();
            }
        }
    }

    impl Fetch {
        fn begin(&mut self, total: u32, path: &'static str, auto: bool) {
            self.total_kb = (total / 1024) as u16;
            self.kb = 0;
            self.gap = 0;
            self.status = p_rsrc!("Downloading");
            match start(total, path) {
                Ok((rx, stop)) => self.job = Some(Job { rx, stop, auto }),
                Err(_) => self.status = p_rsrc!("No thread"),
            }
        }

        fn cancel(&mut self) {
            if let Some(job) = &self.job {
                job.stop.store(true, Ordering::Relaxed);
                self.cancels += 1;
                self.status = p_rsrc!("Cancelling");
            }
        }

        /// What the worker sent since the last look.
        fn drain(&mut self) {
            let mut done = None;
            if let Some(job) = &self.job {
                while let Ok(m) = job.rx.try_recv() {
                    match m {
                        Msg::Greeting(g) => self.greeting = Str::from_str(&g),
                        Msg::Bytes(n) => {
                            self.kb = (n / 1024) as u16;
                            self.bytes = n;
                        }
                        Msg::Done(r, ms) => done = Some((r, ms, job.auto)),
                    }
                }
            }
            let Some((r, ms, auto)) = done else { return };
            self.job = None;
            self.status = if r.is_ok() { p_rsrc!("Fetched") } else { p_rsrc!("Stopped") };
            if auto {
                self.finish(r, ms);
            }
        }

        fn finish(&mut self, r: std::io::Result<u32>, ms: u32) {
            let mut checks = 0;
            let mut passed = 0;
            let mut check = |ok: bool, line: String, report: &mut String| {
                checks += 1;
                passed += ok as u32;
                report.push_str(&format!("{} {}\r", if ok { "PASS" } else { "FAIL" }, line));
            };
            let mut report = String::new();
            let n = *r.as_ref().unwrap_or(&0);
            // The gap is measured, not judged: it is what this way costs.
            check(n == AUTO_BYTES, format!("download {n} bytes in {ms} ms ({:?}), longest gap between the window's timer runs {} ms", r.as_ref().err(), self.gap), &mut report);
            let data = std::fs::read("/std-test/Fetched T").unwrap_or_default();
            let same = data.len() == AUTO_BYTES as usize && data.iter().enumerate().all(|(i, b)| *b == pattern(i as u32));
            check(same, format!("file {} bytes read back, same {same}", data.len()), &mut report);
            let verdict = format!("FETCH-THREADS {passed}/{checks} {}", if passed == checks { "PASS" } else { "FAIL" });
            println!("{verdict}"); // for a runner that reads the program's output
            report.push_str(&verdict);
            report.push('\r');
            let _ = std::fs::write("/std-test/std-result.txt", report.as_bytes());
            self.report = report;
            self.status = p_rsrc!("Ready");
        }
    }

    impl App for Fetch {
        fn new() -> Self {
            Fetch {
                greeting: Str::new(),
                kb: 0,
                total_kb: 0,
                gap: 0,
                status: p_rsrc!("Starting"),
                job: None,
                last: None,
                report: String::new(),
                fetches: 0,
                cancels: 0,
                bytes: 0,
            }
        }

        fn start(&mut self, _cx: &mut Start<'_>) {
            self.begin(AUTO_BYTES, "/std-test/Fetched T", true);
        }

        #[menu_bar]
        fn menus(&mut self, ui: &mut Menus<Self>) {
            ui.apple_menu(|_| {});
            ui.menu_button("File", |ui| {
                if ui.add(Button::new("Quit").shortcut('Q')).clicked() {
                    ui.quit();
                }
            });
        }
    }

    impl Drop for Fetch {
        fn drop(&mut self) {
            if let Some(job) = &self.job {
                job.stop.store(true, Ordering::Relaxed);
            }
            let line = format!("quit: fetches {} cancels {}, big download {} bytes, a worker still running {}\r",
                self.fetches, self.cancels, self.bytes, self.job.is_some());
            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open("/std-test/std-result.txt") {
                let _ = f.write_all(line.as_bytes());
                let _ = f.sync_all();
            }
        }
    }

    run_app!(Fetch);
}
