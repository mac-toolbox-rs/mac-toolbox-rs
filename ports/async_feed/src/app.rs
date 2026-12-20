use std::time::{Duration, Instant};

use mac_toolbox::aio::io::{self, AsyncReadExt, ErrorKind};
use mac_toolbox::aio::net::TcpStream;
use mac_toolbox::aio::time::{interval, timeout};
use mac_toolbox::aio::{fs, spawn_blocking};
use mac_toolbox::gui::*;

const SERVER: &str = "10.0.2.2:47652";
const FEED_FILE: &str = "std-test:Feed";
const PINGS: u16 = 20;

/// What the window shows; the fetch task fills it in as it goes.
#[derive(Clone, Default)]
struct View {
    greeting: Shared<Str<60>>,
    echo: Shared<Str<60>>,
    words: Shared<u16>,
    pings: Shared<u16>,
    avg_ms: Shared<u16>,
    status: Shared<Words>,
    log: Shared<String>,
}

impl View {
    fn note(&self, line: String) {
        self.log.update(|l| {
            l.push_str(&line);
            l.push('\r');
        });
    }
}

async fn read_line(s: &mut TcpStream) -> io::Result<String> {
    let mut v = Vec::new();
    s.read_until(b'\n', &mut v).await?;
    Ok(String::from_utf8_lossy(&v).trim_end().to_string())
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

async fn fetch(view: View, note: String) -> io::Result<()> {
    let started = Instant::now();
    view.status.set(p_rsrc!("Connecting"));
    let mut s = timeout(secs(5), TcpStream::connect(SERVER)).await??;
    let greeting = timeout(secs(10), read_line(&mut s)).await??;
    view.greeting.set(Str::from_str(&greeting));

    // Ping: the note, echoed, every 100 ms; each round trip timed.
    view.status.set(p_rsrc!("Pinging"));
    let mut every = interval(Duration::from_millis(100));
    let mut rtts = Vec::new();
    let mut echo = String::new();
    for n in 1..=PINGS {
        every.tick().await;
        let t = Instant::now();
        s.write_all(format!("{note}\r\n").as_bytes()).await?;
        echo = timeout(secs(10), read_line(&mut s)).await??;
        rtts.push(t.elapsed());
        view.echo.set(Str::from_str(&echo));
        view.pings.set(n);
        let total: Duration = rtts.iter().sum();
        view.avg_ms.set((total / rtts.len() as u32).as_millis() as u16);
    }
    s.shutdown().await?;

    // CPU work off the main thread.
    let text = format!("{greeting}\r{echo}\r");
    let (words, on_main, text) = spawn_blocking(move || {
        let worst = rtts.iter().max().copied().unwrap_or_default();
        let text = format!("{text}{} pings, the slowest {} ms\r", rtts.len(), worst.as_millis());
        (text.split_whitespace().count(), mac_toolbox::main_thread::is_current(), text)
    })
    .await
    .map_err(|_| io::Error::new(ErrorKind::Interrupted))?;
    view.words.set(words as u16);

    view.status.set(p_rsrc!("Saving"));
    fs::write(FEED_FILE, text.as_bytes()).await?;
    view.status.set(p_rsrc!("Saved"));
    view.note(format!(
        "fetched {greeting:?} / {echo:?}, {PINGS} pings averaging {} ms, {words} words (counted on the main thread: {on_main}), saved in {} ms",
        view.avg_ms.get(),
        started.elapsed().as_millis()
    ));
    Ok(())
}

struct Feed {
    view: View,
    note: Str<40>,
    job: Task<io::Result<()>>,
    runs: u32,
}

#[window(id = 128, title = "Async Feed", at = (40, 60))]
impl Feed {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        if let Some(r) = self.job.take_result() {
            if let Err(e) = r {
                self.view.status.set(p_rsrc!("Failed"));
                self.view.note(format!("run {} failed: {e:?}", self.runs));
            }
            self.save_log();
        }
        ui.horizontal(|ui| {
            ui.label("Note:");
            ui.text_edit_singleline(&mut self.note);
        });
        ui.horizontal(|ui| {
            ui.label("Greeting:");
            ui.add_sized([220, 16], Label::new(&self.view.greeting.get()));
        });
        ui.horizontal(|ui| {
            ui.label("Echo:");
            ui.add_sized([220, 16], Label::new(&self.view.echo.get()));
        });
        ui.horizontal(|ui| {
            ui.label("Pings:");
            ui.label(self.view.pings.get());
            ui.label("avg ms:");
            ui.label(self.view.avg_ms.get());
        });
        ui.horizontal(|ui| {
            ui.label("Words:");
            ui.label(self.view.words.get());
            ui.add_sized([120, 16], Label::new(self.view.status.get()));
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.job.running(), Button::new("Fetch").default()).clicked() {
                self.begin(ui);
            }
            if ui.add_enabled(self.job.running(), Button::new("Cancel")).clicked() {
                self.cancel();
            }
        });

    }
}

impl Feed {
    fn begin(&mut self, ui: &mut impl Shell) {
        self.runs += 1;
        let note = String::from_utf8_lossy(self.note.as_bytes()).into_owned();
        // Replacing the task cancels the one before.
        self.job = ui.spawn(fetch(self.view.clone(), note));
    }

    fn cancel(&mut self) {
        if self.job.running() {
            self.job.cancel();
            self.view.status.set(p_rsrc!("Cancelled"));
            self.view.note(format!("run {} cancelled", self.runs));
            self.save_log();
        }
    }

    /// The log, for whoever checks this app (the test runner reads it).
    fn save_log(&self) {
        let text = self.view.log.get();
        let _ = std::fs::write("/std-test/feed-log.txt", text);
    }
}

impl App for Feed {
    fn new() -> Self {
        Feed { view: View::default(), note: Str::from_str("hello from Mac OS 9"), job: Task::none(), runs: 0 }
    }

    fn start(&mut self, cx: &mut Start<'_>) {
        self.begin(cx);
    }

    #[menu_bar]
    fn menus(&mut self, ui: &mut Menus<Self>) {
        ui.apple_menu(|_| {});
        ui.menu_button("File", |ui| {
            if ui.add_enabled(self.job.running(), Button::new("Stop").shortcut('.')).clicked() {
                self.cancel();
            }
            if ui.add(Button::new("Quit").shortcut('Q')).clicked() {
                ui.quit();
            }
        });
    }
}

run_app!(Feed);
