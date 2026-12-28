// The Mac program of `main.rs`, included there.

extern crate alloc;

use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::Cell;
use core::future::{poll_fn, Future};
use core::pin::pin;
use core::task::Poll;
use core::time::Duration;

use mac_toolbox::aio::fs::{self, File};
use mac_toolbox::aio::serial::{Config, Port, Serial};
use mac_toolbox::aio::time::{interval, sleep, timeout, Instant};
use mac_toolbox::aio::{io, runtime};
use mac_toolbox::gui::*;

/// The files, beside the program.
const DATA: &str = "Plus Data";
const NOTE: &str = "Plus Note";
const BIG: &str = "Plus Big";
const RESULT: &str = "std-result.txt";
/// The file `Save` writes and `Load` reads back is the note repeated to this size.
const DATA_BYTES: usize = 8 * 1024;
/// The write left in flight while the main thread computes.
const BIG_BYTES: usize = 16 * 1024;

fn ms(n: u64) -> Duration { Duration::from_millis(n) }
fn now_ms() -> u32 { Instant::now().as_millis() }

/// Text for the result file, without `core::fmt`.
#[derive(Default)]
struct Out { text: Vec<u8>, passed: u32, checks: u32 }
impl Out {
    fn s(&mut self, t: &str) -> &mut Self { self.text.extend_from_slice(t.as_bytes()); self }
    fn n(&mut self, v: u32) -> &mut Self {
        let (mut digits, mut i, mut v) = ([0u8; 10], 10, v);
        loop { i -= 1; digits[i] = b'0' + (v % 10) as u8; v /= 10; if v == 0 { break } }
        self.text.extend_from_slice(&digits[i..]);
        self
    }
    fn check(&mut self, ok: bool, name: &str) -> &mut Self {
        self.checks += 1;
        if ok { self.passed += 1 }
        self.s(if ok { "PASS " } else { "FAIL " }).s(name).s(" ")
    }
    fn end(&mut self) { self.text.push(b'\r') }
}

/// What the window shows and the tasks change.
#[derive(Clone, Default)]
struct View {
    left: Shared<u16>,
    laps: Shared<u16>,
    saved: Shared<u16>,
    loaded: Shared<u16>,
    serial: Shared<Words>,
    status: Shared<Words>,
    /// The pulse's longest lateness (ms) since the last reset, shown.
    gap: Shared<u16>,
    /// The countdown's latest tick, against its schedule (ms).
    tick_worst: Rc<Cell<u32>>,
    /// When the pulse saw its longest gap (ms on the clock).
    gap_at: Rc<Cell<u32>>,
    /// The pulse counts only sleeps that began after this (ms on the clock).
    since: Rc<Cell<u32>>,
    /// Result lines and the marker: in RAM until the program ends.
    out: Shared<Out>,
}

/// The countdown: 10 to 0, again and again, on a 1 s interval.
async fn countdown(v: View) {
    let mut every = interval(Duration::from_secs(1));
    let mut first = true;
    v.left.set(10);
    loop {
        let at = every.tick().await;
        let late = now_ms().wrapping_sub(at.as_millis());
        let counted = (at.as_millis().wrapping_sub(v.since.get()) as i32) >= 0;
        if !first && counted && late > v.tick_worst.get() { v.tick_worst.set(late) }
        first = false;
        match v.left.get() {
            0 => { v.left.set(10); v.laps.set(v.laps.get() + 1) }
            n => v.left.set(n - 1),
        }
    }
}

/// The pulse: sleeps one tick at a time and keeps how late it woke at
/// worst, which is the longest gap in the event loop's passes.
async fn pulse(v: View) {
    loop {
        let t = now_ms();
        sleep(ms(17)).await;
        let late = now_ms().wrapping_sub(t).saturating_sub(17).min(65535) as u16;
        let counted = (t.wrapping_sub(v.since.get()) as i32) >= 0;
        if counted && late > v.gap.get() { v.gap.set(late); v.gap_at.set(now_ms()) }
    }
}

/// The pulse starts again: its longest gap from now on.
fn reset_gap(v: &View) {
    v.gap.set(0);
    v.since.set(now_ms());
}

/// The note, repeated to `len` bytes.
fn data_of(note: &[u8], len: usize) -> Vec<u8> {
    let note: &[u8] = if note.is_empty() { b"async plus " } else { note };
    note.iter().copied().cycle().take(len).collect()
}

/// Save: the data written with the File Manager's asynchronous calls.
async fn save(name: &'static str, data: Vec<u8>) -> io::Result<u32> {
    let mut f = File::create(name).await?;
    let (written, _data) = f.write_owned(0, data).await;
    let written = written?;
    f.close().await?;
    fs::flush_volume("").await.ok();
    Ok(written as u32)
}

/// Load: the whole file read back, compared with what was saved.
async fn load(name: &'static str, expect: &[u8]) -> io::Result<(u32, bool)> {
    let mut f = File::open_read(name).await?;
    let len = f.len().await? as usize;
    let mut back = Vec::new();
    back.resize(len, 0u8);
    let (got, back) = f.read_owned(0, back).await;
    let got = got?;
    f.close().await?;
    Ok((got as u32, back.as_slice() == expect))
}

/// Send: 64 bytes out of the modem port and back through the SCC's loop-back.
async fn send() -> Words {
    let Ok(mut port) = Serial::open(Port::Modem, Config::new(9600)).await else { return p_rsrc!("No port") };
    if port.port().set_local_loopback(true).is_err() { return p_rsrc!("No loop-back") }
    // The driver's own input buffer is 64 bytes: room for what comes back.
    let _ = port.port().set_input_buffer(512);
    let mut msg = [0u8; 64];
    msg.iter_mut().enumerate().for_each(|(i, b)| *b = (i * 7 + 3) as u8);
    if port.write_all(&msg).await.is_err() { return p_rsrc!("Write failed") }
    let mut back = [0u8; 64];
    let mut n = 0;
    let got = timeout(Duration::from_secs(2), async {
        while n < back.len() {
            n += port.read(&mut back[n..]).await?;
        }
        Ok::<(), io::Error>(())
    })
    .await;
    let _ = port.port().set_local_loopback(false);
    match got {
        Ok(Ok(())) if back == msg => p_rsrc!("Echoed"),
        Ok(Ok(())) => p_rsrc!("Garbled"),
        _ => p_rsrc!("No reply"),
    }
}

/// Polls a future once (its call is then in flight), giving what it
/// returned if it finished at once: it must not be polled again then.
async fn start<F: Future + Unpin>(f: &mut F) -> Option<F::Output> {
    poll_fn(|cx| Poll::Ready(match core::pin::Pin::new(&mut *f).poll(cx) { Poll::Ready(v) => Some(v), Poll::Pending => None })).await
}

/// Ticks of busy work on the main thread, with no await in it.
fn compute(ticks: u32) -> u32 {
    let end = Instant::now().as_millis().wrapping_add(ticks * 50 / 3);
    let mut x: u32 = 1;
    while (now_ms().wrapping_sub(end) as i32) < 0 {
        for _ in 0..64 { x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345) }
    }
    x
}

/// The self-test, started at the start; left out of a build made with
/// `RUSTFLAGS="--cfg async_plus_no_test"` (for size comparisons).
#[cfg(not(async_plus_no_test))]
fn self_test(cx: &mut Start<'_>, v: &View, note: &Str<40>) -> Task<()> {
    cx.spawn(autorun(v.clone(), note.as_bytes().to_vec()))
}
#[cfg(async_plus_no_test)]
fn self_test(_: &mut Start<'_>, _: &View, _: &Str<40>) -> Task<()> {
    Task::none()
}

/// Every step once, measured; then the result file.
#[cfg_attr(async_plus_no_test, allow(dead_code))]
async fn autorun(v: View, note: Vec<u8>) {
    let mut o = Out::default();
    let io0 = runtime::stats();
    o.s("env tm ").n(io0.time_manager as u32).s(" wne ").n(io0.wait_next_event as u32).s(" wake ").n(io0.wakes_process as u32).end();
    // Let the window settle and the countdown run a while.
    sleep(ms(1500)).await;

    // What the start cost: the first drawing loads the window's resources
    // from the disk, synchronously.
    o.s("start: longest gap ").n(v.gap.get() as u32).s(" ms at ").n(v.gap_at.get()).s(", latest countdown tick ").n(v.tick_worst.get()).s(" ms").end();
    v.tick_worst.set(0);

    // Save, with the loop's longest gap and the passes while it runs.
    v.status.set(p_rsrc!("Saving"));
    let data = data_of(&note, DATA_BYTES);
    reset_gap(&v);
    let (t, p0, c0) = (now_ms(), runtime::stats().passes, runtime::stats().io.completions);
    let saved = save(DATA, data.clone()).await;
    let (took, passes, done) = (now_ms().wrapping_sub(t), runtime::stats().passes - p0, runtime::stats().io.completions - c0);
    let gap = v.gap.get() as u32;
    o.s("save from ").n(t).s(" gap at ").n(v.gap_at.get()).end();
    let bytes = *saved.as_ref().unwrap_or(&0);
    v.saved.set(bytes as u16);
    o.check(bytes == DATA_BYTES as u32 && gap <= 100, "save").n(bytes).s(" bytes in ").n(took).s(" ms, passes ").n(passes)
        .s(", completions ").n(done).s(", longest gap ").n(gap).s(" ms").end();

    // Load it back.
    v.status.set(p_rsrc!("Loading"));
    reset_gap(&v);
    let t = now_ms();
    let loaded = load(DATA, &data).await;
    let took = now_ms().wrapping_sub(t);
    let (n, same) = *loaded.as_ref().unwrap_or(&(0, false));
    v.loaded.set(n as u16);
    o.check(same && n == DATA_BYTES as u32, "load").n(n).s(" bytes in ").n(took).s(" ms, same ").n(same as u32)
        .s(", longest gap ").n(v.gap.get() as u32).s(" ms").end();

    // Serial: what is sent comes back.
    v.status.set(p_rsrc!("Sending"));
    reset_gap(&v);
    let t = now_ms();
    let answer = send().await;
    v.serial.set(answer);
    o.check(answer == p_rsrc!("Echoed"), "serial").s("64 bytes in ").n(now_ms().wrapping_sub(t)).s(" ms, from ").n(t)
        .s(", longest gap ").n(v.gap.get() as u32).s(" ms at ").n(v.gap_at.get()).end();

    // The countdown kept time while the I/O ran (from the save on: the
    // resets above clear only the pulse's and the countdown's worst).
    let late = v.tick_worst.get();
    o.check(late <= 100, "countdown").s("laps ").n(v.laps.get() as u32).s(", latest tick ").n(late).s(" ms late").end();

    // A 16 KB write in flight while the main thread computes for 1.5 s.
    v.status.set(p_rsrc!("Computing"));
    match File::create(BIG).await {
        Ok(mut f) => {
            let (ok, in_flight, finished_at_once, took, done_in_compute, done_tick_in, x) = {
                let mut write = pin!(f.write_owned(0, data_of(b"big ", BIG_BYTES)));
                let st0 = runtime::stats().io;
                let at_once = start(&mut write).await;
                let finished_at_once = at_once.is_some();
                let in_flight = runtime::stats().io.in_flight;
                let t = now_ms();
                let x = compute(90);
                let took = now_ms().wrapping_sub(t);
                let st1 = runtime::stats().io;
                // Finished already (its call completed inside its trap): polled
                // again it would panic.
                let (w, _buf) = match at_once { Some(r) => r, None => write.await };
                let ok = matches!(w, Ok(n) if n == BIG_BYTES);
                (ok, in_flight, finished_at_once, took, st1.completions - st0.completions, st1.last_done_tick, x)
            };
            let _ = f.close().await;
            // Where the system queues the call (a floppy), it completes at
            // interrupt level during the computation; where it completes
            // inside its trap (QEMU, SCSI before SCSI Manager 4.3) there is
            // nothing in flight to make progress.
            o.check(ok && (in_flight == 0 || done_in_compute > 0), "progress-while-computing")
                .s("in flight ").n(in_flight).s(" at once ").n(finished_at_once as u32)
                .s(", completions during ").n(took).s(" ms of computing: ").n(done_in_compute)
                .s(" (last done tick ").n(done_tick_in).s("), x ").n(x & 1).end();
        }
        Err(_) => { o.check(false, "progress-while-computing").s("create failed").end(); }
    }

    o.s("countdown after computing: latest tick ").n(v.tick_worst.get()).s(" ms late (the computing holds the loop 1.5 s), now ").n(now_ms()).end();

    let st = runtime::stats();
    o.s("stats passes ").n(st.passes).s(" polls ").n(st.polls).s(" issued ").n(st.io.issued).s(" completed ").n(st.io.completed)
        .s(" inline ").n(st.io.inline).s(" orphaned ").n(st.io.orphaned).s(" reaped ").n(st.io.reaped).s(" in flight ").n(st.io.in_flight)
        .s(" max wake ").n(st.io.max_wake_ticks).s("t max trap ").n(st.io.max_trap_ticks).s("t free ").n(mac_toolbox::mem::free_mem() as u32).end();
    let (p, c) = (o.passed, o.checks);
    o.s("ASYNC-PLUS ").n(p).s("/").n(c).s(if p == c { " PASS" } else { " FAIL" }).end();
    let written = fs::write(RESULT, &o.text).await.is_ok();
    let _ = fs::flush_volume("").await;
    v.status.set(if written { p_rsrc!("Done") } else { p_rsrc!("No result file") });
    v.out.set(o);
}

struct Plus {
    note: Str<40>,
    v: View,
    saver: Task<io::Result<u32>>,
    loader: Task<io::Result<(u32, bool)>>,
    sender: Task<Words>,
    runs: (Task<()>, Task<()>, Task<()>),
    clicks: [u16; 3],
}

#[window(id = 128, title = "Async Plus", at = (8, 44))]
impl Plus {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        if let Some(r) = self.saver.take_result() {
            self.v.saved.set(*r.as_ref().unwrap_or(&0) as u16);
            self.v.status.set(if r.is_ok() { p_rsrc!("Saved") } else { p_rsrc!("Save failed") });
        }
        if let Some(r) = self.loader.take_result() {
            self.v.loaded.set(r.as_ref().map_or(0, |x| x.0) as u16);
            self.v.status.set(if r.is_ok() { p_rsrc!("Loaded") } else { p_rsrc!("Load failed") });
        }
        if let Some(w) = self.sender.take_result() {
            self.v.serial.set(w);
        }
        ui.horizontal(|ui| {
            ui.label("Note:");
            ui.text_edit_singleline(&mut self.note);
        });
        ui.horizontal(|ui| {
            ui.label("Countdown:");
            ui.label(self.v.left.get());
            ui.label("Laps:");
            ui.label(self.v.laps.get());
        });
        ui.horizontal(|ui| {
            ui.label("Saved:");
            ui.label(self.v.saved.get());
            ui.label("Loaded:");
            ui.label(self.v.loaded.get());
        });
        ui.horizontal(|ui| {
            ui.label("Serial:");
            ui.add_sized([100, 16], Label::new(self.v.serial.get()));
            ui.label("Gap:");
            ui.label(self.v.gap.get());
        });
        ui.horizontal(|ui| {
            ui.label("Status:");
            ui.add_sized([140, 16], Label::new(self.v.status.get()));
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.saver.running(), Button::new("Save").default()).clicked() {
                self.clicks[0] += 1;
                self.v.status.set(p_rsrc!("Saving"));
                self.saver = ui.spawn(save(NOTE, data_of(self.note.as_bytes(), 2048)));
            }
            if ui.add_enabled(!self.loader.running(), Button::new("Load")).clicked() {
                self.clicks[1] += 1;
                self.v.status.set(p_rsrc!("Loading"));
                self.loader = ui.spawn(load(NOTE, &[]));
            }
            if ui.add_enabled(!self.sender.running(), Button::new("Send")).clicked() {
                self.clicks[2] += 1;
                self.v.serial.set(p_rsrc!("Sending"));
                self.sender = ui.spawn(send());
            }
        });
    }
}

impl App for Plus {
    fn new() -> Self {
        Plus {
            note: Str::from_str("Hello from a Macintosh"),
            v: View::default(),
            saver: Task::none(),
            loader: Task::none(),
            sender: Task::none(),
            runs: (Task::none(), Task::none(), Task::none()),
            clicks: [0; 3],
        }
    }

    fn start(&mut self, cx: &mut Start<'_>) {
        self.v.status.set(p_rsrc!("Starting"));
        self.v.serial.set(p_rsrc!("Idle"));
        self.runs = (
            cx.spawn(countdown(self.v.clone())),
            cx.spawn(pulse(self.v.clone())),
            self_test(cx, &self.v, &self.note),
        );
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

/// After Quit: the tasks are gone (the event loop dropped them and waited
/// for their calls). What is left, appended to the result file with the
/// synchronous File Manager (no new asynchronous call starts after the end).
impl Drop for Plus {
    fn drop(&mut self) {
        let st = runtime::stats();
        let mut o = Out::default();
        o.s("quit: in flight ").n(st.io.in_flight).s(", timer task ").n(st.time_manager_task as u32).s(", tasks ")
            .n(mac_toolbox::aio::tasks() as u32).s(", clicks save ").n(self.clicks[0] as u32).s(" load ").n(self.clicks[1] as u32)
            .s(" send ").n(self.clicks[2] as u32).s(", saved ").n(self.v.saved.get() as u32).s(" loaded ").n(self.v.loaded.get() as u32)
            .s(" serial ").n(self.v.serial.get().id() as u32).s(" orphaned ").n(st.io.orphaned).s(" reaped ").n(st.io.reaped).end();
        use mac_toolbox::files;
        if let Ok(mut f) = files::File::open(mac_toolbox::p!("std-result.txt"), 0) {
            let _ = f.seek(files::SeekFrom::End(0));
            let _ = f.write(&o.text);
            let _ = f.close();
        }
        let _ = files::flush_volume(0);
    }
}

run_app!(Plus, with_alloc);
