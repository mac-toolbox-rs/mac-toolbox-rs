// The Mac program of `main.rs`, included there.

extern crate alloc;

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::Cell;
use core::time::Duration;

use mac_toolbox::aio::fs::{self, File};
use mac_toolbox::aio::io::{self, ErrorKind};
use mac_toolbox::aio::net::TcpStream;
use mac_toolbox::aio::runtime;
use mac_toolbox::aio::time::{interval, sleep, timeout, Instant};
use mac_toolbox::gui::*;

const SERVER: &str = "10.0.2.2:47652";
const CHUNK: usize = 2048;
const AUTO_BYTES: u32 = 64 * 1024;
const BIG_BYTES: u32 = 8 * 1024 * 1024;

fn secs(n: u64) -> Duration { Duration::from_secs(n) }
fn now_ms() -> u32 { Instant::now().as_millis() }

/// The byte at `pos` of what is "downloaded".
fn pattern(pos: u32) -> u8 { (pos.wrapping_mul(31) ^ (pos >> 9)) as u8 }

/// What the window shows and the tasks change.
#[derive(Clone, Default)]
struct View {
    greeting: Shared<Str<60>>,
    kb: Shared<u16>,
    total_kb: Shared<u16>,
    rate: Shared<u16>,
    gap: Shared<u16>,
    secs: Shared<u16>,
    status: Shared<Words>,
    /// The pulse counts only sleeps begun after this (ms).
    since: Rc<Cell<u32>>,
    /// Files go to `std-test:` (the runner's volume on Mac OS 9).
    std_test: Rc<Cell<bool>>,
    /// Bytes of the download that runs now.
    bytes: Rc<Cell<u32>>,
    /// The result file's text.
    result: Shared<String>,
}

impl View {
    fn path(&self, name: &str) -> String {
        if self.std_test.get() { format!("std-test:{name}") } else { String::from(name) }
    }
    fn reset_gap(&self) {
        self.gap.set(0);
        self.since.set(now_ms());
    }
}

/// Sleeps a tick at a time; the latest wake since `since` is the event
/// loop's longest gap.
async fn pulse(v: View) {
    loop {
        let t = now_ms();
        sleep(Duration::from_millis(17)).await;
        let late = now_ms().wrapping_sub(t).saturating_sub(17).min(65535) as u16;
        if (t.wrapping_sub(v.since.get()) as i32) >= 0 && late > v.gap.get() {
            v.gap.set(late);
        }
    }
}

/// Seconds since the start, on a 1 s interval.
async fn clock(v: View) {
    let mut every = interval(secs(1));
    loop {
        every.tick().await;
        v.secs.set(v.secs.get().wrapping_add(1));
    }
}

/// One line from the server (the greeting).
async fn read_line(s: &mut TcpStream) -> io::Result<String> {
    let mut line = Vec::new();
    let mut b = [0u8; 64];
    while !line.contains(&b'\n') {
        let n = s.read(&mut b).await?;
        if n == 0 {
            return Err(io::Error::new(ErrorKind::UnexpectedEof));
        }
        line.extend_from_slice(&b[..n]);
    }
    Ok(String::from_utf8_lossy(&line).trim_end().into())
}

async fn connect(v: &View) -> io::Result<TcpStream> {
    v.status.set(p_rsrc!("Connecting"));
    let mut s = timeout(secs(5), TcpStream::connect(SERVER)).await??;
    let greeting = timeout(secs(10), read_line(&mut s)).await??;
    v.greeting.set(Str::from_str(&greeting));
    Ok(s)
}

/// Downloads `total` bytes into `file` (see `main.rs`), with progress.
async fn download(v: &View, s: &mut TcpStream, file: &mut File, total: u32) -> io::Result<u32> {
    v.status.set(p_rsrc!("Downloading"));
    v.total_kb.set((total / 1024) as u16);
    v.kb.set(0);
    v.bytes.set(0);
    let (mut out, mut back) = (vec![0u8; CHUNK], vec![0u8; CHUNK]);
    let t0 = now_ms();
    let mut pos = 0u32;
    while pos < total {
        let n = CHUNK.min((total - pos) as usize);
        for (i, b) in out[..n].iter_mut().enumerate() {
            *b = pattern(pos + i as u32);
        }
        s.write_all(&out[..n]).await?;
        let mut got = 0;
        while got < n {
            let k = timeout(secs(10), s.read(&mut back[got..n])).await??;
            if k == 0 {
                return Err(io::Error::new(ErrorKind::UnexpectedEof));
            }
            got += k;
        }
        file.write_all_at(pos, &back[..n]).await?;
        pos += n as u32;
        v.bytes.set(pos);
        v.kb.set((pos / 1024) as u16);
        v.rate.set((pos / now_ms().wrapping_sub(t0).max(1)).min(65535) as u16); // bytes per ms = KB/s
    }
    Ok(pos)
}

/// The file read back and compared with the pattern; gives its bytes.
async fn verify(name: &str, total: u32) -> io::Result<(bool, Vec<u8>)> {
    let data = fs::read(name).await?;
    let same = data.len() == total as usize && data.iter().enumerate().all(|(i, b)| *b == pattern(i as u32));
    Ok((same, data))
}

/// Busy work on the main thread for `ticks`, with no await in it.
fn compute(ticks: u32) -> u32 {
    let end = now_ms().wrapping_add(ticks * 50 / 3);
    let mut x: u32 = 1;
    while (now_ms().wrapping_sub(end) as i32) < 0 {
        for _ in 0..256 {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        }
    }
    x
}

fn checksum(data: &[u8]) -> u32 {
    // FNV-1a.
    data.iter().fold(0x811c_9dc5u32, |a, b| (a ^ *b as u32).wrapping_mul(0x0100_0193))
}

struct Checks { text: String, passed: u32, checks: u32 }
impl Checks {
    fn check(&mut self, ok: bool, name: &str, detail: String) {
        self.checks += 1;
        if ok { self.passed += 1 }
        self.text += &format!("{} {} {}\r", if ok { "PASS" } else { "FAIL" }, name, detail);
    }
}

/// The run at start: every step once, measured, then the result file.
async fn autorun(v: View) {
    v.std_test.set(fs::volume_ref("std-test:").await.is_ok());
    let mut c = Checks { text: String::new(), passed: 0, checks: 0 };
    let st = runtime::stats();
    c.text += &format!("env tm {} wne {} wake {} std {} stack {:?}\r", st.time_manager as u8, st.wait_next_event as u8,
        st.wakes_process as u8, cfg!(feature = "std") as u8, mac_toolbox::aio::net::stack());
    sleep(Duration::from_millis(500)).await;
    let t = now_ms();
    let mut s = match connect(&v).await {
        Ok(s) => s,
        Err(e) => {
            // No TCP/IP (the Quadra 800's CD system has neither stack): say so and stop.
            let down = e.kind() == ErrorKind::NetworkDown;
            v.status.set(if down { p_rsrc!("No network") } else { p_rsrc!("Connect failed") });
            c.check(down && !mac_toolbox::aio::net::available(), "connect", format!("{:?} after {} ms (NetworkDown is the expected answer without TCP/IP)", e, now_ms().wrapping_sub(t)));
            finish(&v, c).await;
            return;
        }
    };
    c.check(true, "connect+greeting", format!("{} ms, {:?}", now_ms().wrapping_sub(t), core::str::from_utf8(v.greeting.get().as_bytes())));

    // 64 KB into `Fetched`, with the event loop's longest gap.
    let name = v.path("Fetched");
    let got = async {
        let mut f = File::create(&*name).await?;
        v.reset_gap();
        let (t, p0) = (now_ms(), runtime::stats().passes);
        let n = download(&v, &mut s, &mut f, AUTO_BYTES).await?;
        let took = now_ms().wrapping_sub(t);
        f.close().await?;
        Ok::<_, io::Error>((n, took, runtime::stats().passes - p0))
    }
    .await;
    let gap = v.gap.get();
    match got {
        Ok((n, took, passes)) => c.check(n == AUTO_BYTES && gap <= 100, "download", format!(
            "{n} bytes in {took} ms ({} KB/s), {passes} loop passes, longest loop gap {gap} ms", n / took.max(1))),
        Err(e) => c.check(false, "download", format!("{:?}", e)),
    }

    // Read back and compare.
    let data = match verify(&name, AUTO_BYTES).await {
        Ok((same, data)) => { c.check(same, "file", format!("{} bytes read back, same as sent {}", data.len(), same)); data }
        Err(e) => { c.check(false, "file", format!("{:?}", e)); Vec::new() }
    };

    // 8 KB of echo left to come back while the main thread computes for a
    // second with no await: the stack (Open Transport's or MacTCP's) takes
    // it meanwhile, so the first read after has it at once.
    v.status.set(p_rsrc!("Computing"));
    let blob: Vec<u8> = (0..8192u32).map(pattern).collect();
    let sent = s.write_all(&blob).await;
    let t = now_ms();
    let x = compute(60);
    let computed = now_ms().wrapping_sub(t);
    let mut back = vec![0u8; 8192];
    let first = s.read(&mut back).await.unwrap_or(0);
    let mut all = first;
    while all < 8192 {
        match timeout(secs(10), s.read(&mut back[all..])).await {
            Ok(Ok(k)) if k > 0 => all += k,
            _ => break,
        }
    }
    c.check(sent.is_ok() && first > 0 && all == 8192 && back == blob, "progress-while-computing", format!(
        "{computed} ms of computing (x {}); the first read after it had {first} bytes at once, {all} in all", x & 1));

    // With std: a checksum off the main thread.
    #[cfg(feature = "std")]
    {
        let t = now_ms();
        let job = mac_toolbox::aio::spawn_blocking(move || (checksum(&data), mac_toolbox::main_thread::is_current()));
        match job.await {
            Ok((sum, on_main)) => c.check(sum == checksum(&(0..AUTO_BYTES).map(pattern).collect::<Vec<_>>()), "spawn_blocking",
                format!("checksum {sum:08x} in {} ms, on the main thread {on_main}", now_ms().wrapping_sub(t))),
            Err(e) => c.check(false, "spawn_blocking", format!("{e:?}")),
        }
    }
    #[cfg(not(feature = "std"))]
    {
        c.text += &format!("checksum {:08x} (no spawn_blocking without std)\r", checksum(&data));
    }

    let _ = s.shutdown().await;
    drop(s);
    finish(&v, c).await;
}

/// The result file, and the marker (also in RAM, as the file's text).
async fn finish(v: &View, mut c: Checks) {
    let st = runtime::stats();
    c.text += &format!("stats passes {} polls {} issued {} completed {} inline {} orphaned {} reaped {} in flight {} max wake {}t long oversleeps {}\r",
        st.passes, st.polls, st.io.issued, st.io.completed, st.io.inline, st.io.orphaned, st.io.reaped, st.io.in_flight, st.io.max_wake_ticks, st.long_oversleeps);
    let (p, n) = (c.passed, c.checks);
    c.text += &format!("ASYNC-FETCH {}/{} {}\r", p, n, if p == n && n > 0 { "PASS" } else { "FAIL" });
    // With std, the verdict also goes to standard output, for a runner that reads it.
    #[cfg(feature = "std")]
    println!("ASYNC-FETCH {}/{} {}", p, n, if p == n && n > 0 { "PASS" } else { "FAIL" });
    let ok = fs::write(&*v.path("std-result.txt"), c.text.as_bytes()).await.is_ok();
    let _ = fs::flush_volume(if v.std_test.get() { "std-test:" } else { "" }).await;
    if !ok { v.status.set(p_rsrc!("No result file")) }
    else if v.status.get() != p_rsrc!("No network") { v.status.set(p_rsrc!("Ready")) }
    // Kept: the runner looks for the marker in memory too.
    v.result.set(c.text);
}

/// The big download of `Fetch`: 8 MB into `Fetched 2`.
async fn big(v: View) -> io::Result<u32> {
    let mut s = connect(&v).await?;
    let mut f = File::create(&*v.path("Fetched 2")).await?;
    v.reset_gap();
    let n = download(&v, &mut s, &mut f, BIG_BYTES).await?;
    f.close().await?;
    let _ = s.shutdown().await;
    Ok(n)
}

struct Fetch {
    v: View,
    auto: Task<()>,
    tasks: (Task<()>, Task<()>),
    job: Task<io::Result<u32>>,
    fetches: u16,
    cancels: u16,
}

#[window(id = 128, title = "Async Fetch", at = (40, 60))]
impl Fetch {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        if let Some(r) = self.job.take_result() {
            self.v.status.set(if r.is_ok() { p_rsrc!("Fetched") } else { p_rsrc!("Fetch failed") });
        }
        ui.horizontal(|ui| {
            ui.label("Greeting:");
            ui.add_sized([240, 16], Label::new(&self.v.greeting.get()));
        });
        ui.horizontal(|ui| {
            ui.label("Received KB:");
            ui.label(self.v.kb.get());
            ui.label("of");
            ui.label(self.v.total_kb.get());
        });
        ui.horizontal(|ui| {
            ui.label("KB/s:");
            ui.label(self.v.rate.get());
            ui.label("Gap ms:");
            ui.label(self.v.gap.get());
            ui.label("Time:");
            ui.label(self.v.secs.get());
        });
        ui.horizontal(|ui| {
            ui.label("Status:");
            ui.add_sized([200, 16], Label::new(self.v.status.get()));
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.auto.running() && !self.job.running(), Button::new("Fetch").default()).clicked() {
                self.fetches += 1;
                self.job = ui.spawn(big(self.v.clone()));
            }
            if ui.add_enabled(self.job.running(), Button::new("Cancel")).clicked() {
                self.cancel();
            }
        });
        if ui.key_pressed() == Some(27) {
            self.cancel();
        }
    }
}

impl Fetch {
    fn cancel(&mut self) {
        if self.job.running() {
            self.job.cancel();
            self.cancels += 1;
            self.v.status.set(p_rsrc!("Cancelled"));
        }
    }
}

impl App for Fetch {
    fn new() -> Self {
        let v = View::default();
        v.status.set(p_rsrc!("Starting"));
        Fetch { v, auto: Task::none(), tasks: (Task::none(), Task::none()), job: Task::none(), fetches: 0, cancels: 0 }
    }

    fn start(&mut self, cx: &mut Start<'_>) {
        self.tasks = (cx.spawn(pulse(self.v.clone())), cx.spawn(clock(self.v.clone())));
        self.auto = cx.spawn(autorun(self.v.clone()));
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

/// After Quit (the event loop has dropped every task and waited for their
/// calls): what is left, appended to the result file.
impl Drop for Fetch {
    fn drop(&mut self) {
        let st = runtime::stats();
        let line = format!(
            "quit: in flight {}, timer task {}, tasks {}, fetches {} cancels {}, big download {} bytes when it ended, orphaned {} reaped {}\r",
            st.io.in_flight, st.time_manager_task as u8, mac_toolbox::aio::tasks(), self.fetches, self.cancels, self.v.bytes.get(),
            st.io.orphaned, st.io.reaped
        );
        append_result(self.v.std_test.get(), line.as_bytes());
    }
}

/// Appends to the result file synchronously (after the end no asynchronous
/// call starts): with std through `std::fs`, else the File Manager.
#[cfg(feature = "std")]
fn append_result(std_test: bool, text: &[u8]) {
    use std::io::Write;
    let path = if std_test { "/std-test/std-result.txt" } else { "std-result.txt" };
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(path) {
        let _ = f.write_all(text);
        // fsync: the file and then its volume (the catalog entry of a
        // file that grew stays in the cache otherwise).
        let _ = f.sync_all();
    }
}
#[cfg(not(feature = "std"))]
fn append_result(std_test: bool, text: &[u8]) {
    use mac_toolbox::files;
    let name = if std_test { mac_toolbox::p!("std-test:std-result.txt") } else { mac_toolbox::p!("std-result.txt") };
    if let Ok(mut f) = files::File::open(name, 0) {
        let _ = f.seek(files::SeekFrom::End(0));
        let _ = f.write(text);
        let _ = f.close();
    }
    let _ = files::flush_volume(0);
}

run_app!(Fetch, with_alloc);
