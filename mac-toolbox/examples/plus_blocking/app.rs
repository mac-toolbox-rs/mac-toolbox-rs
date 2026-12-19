// The Mac program of `main.rs`, included there.

use mac_toolbox::files::{self, File, SeekFrom};
use mac_toolbox::gui::*;
use mac_toolbox::os::tick_count;
use mac_toolbox::p;
use mac_toolbox::serial::{Config, Port, SerialPort};

const BYTES: usize = 2048;

/// The note, repeated to fill `buf`.
fn fill(buf: &mut [u8], note: &[u8]) {
    let note: &[u8] = if note.is_empty() { b"plus blocking " } else { note };
    for (i, b) in buf.iter_mut().enumerate() {
        *b = note[i % note.len()];
    }
}

fn save(note: &[u8]) -> u16 {
    let mut data = [0u8; BYTES];
    fill(&mut data, note);
    let _ = files::create(p!("Plus Note"), 0, *b"ttxt", *b"TEXT");
    let Ok(mut f) = File::open(p!("Plus Note"), 0) else { return 0 };
    let n = f.write(&data).unwrap_or(0);
    let _ = f.set_len(n as u32);
    let _ = f.close();
    let _ = files::flush_volume(0);
    n as u16
}

fn load() -> u16 {
    let mut data = [0u8; BYTES];
    let Ok(mut f) = File::open(p!("Plus Note"), 0) else { return 0 };
    let n = f.read(&mut data).unwrap_or(0);
    let _ = f.close();
    n as u16
}

fn send() -> Words {
    let Ok(mut port) = SerialPort::open(Port::Modem) else { return p_rsrc!("No port") };
    if port.configure(Config::new(9600)).is_err() || port.set_local_loopback(true).is_err() {
        return p_rsrc!("No loop-back");
    }
    let _ = port.set_input_buffer(512);
    let mut msg = [0u8; 64];
    msg.iter_mut().enumerate().for_each(|(i, b)| *b = (i * 7 + 3) as u8);
    if port.write(&msg).is_err() {
        return p_rsrc!("Write failed");
    }
    let mut back = [0u8; 64];
    let mut n = 0;
    let end = tick_count().wrapping_add(120);
    while n < back.len() && (tick_count().wrapping_sub(end) as i32) < 0 {
        n += port.read_timeout(&mut back[n..], 10).unwrap_or(0);
    }
    let _ = port.set_local_loopback(false);
    if n < back.len() { p_rsrc!("No reply") } else if back == msg { p_rsrc!("Echoed") } else { p_rsrc!("Garbled") }
}

/// A line of the result file: `what ticks gap`, without `core::fmt`.
fn log(what: &[u8], ticks: u32, gap: u32) {
    let mut line = [0u8; 48];
    let mut n = 0;
    let mut put = |bytes: &[u8]| {
        for b in bytes {
            if n < line.len() {
                line[n] = *b;
                n += 1;
            }
        }
    };
    let num = |v: u32, out: &mut dyn FnMut(&[u8])| {
        let (mut d, mut i, mut v) = ([0u8; 10], 10, v);
        loop {
            i -= 1;
            d[i] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        out(&d[i..]);
    };
    put(what);
    put(b" ticks ");
    num(ticks, &mut put);
    put(b" longest gap ");
    num(gap, &mut put);
    put(b"\r");
    let _ = files::create(p!("std-result.txt"), 0, *b"ttxt", *b"TEXT");
    if let Ok(mut f) = File::open(p!("std-result.txt"), 0) {
        let _ = f.seek(SeekFrom::End(0));
        let _ = f.write(&line[..n]);
        let _ = f.close();
    }
    let _ = files::flush_volume(0);
}

struct Plus {
    note: Str<40>,
    left: u16,
    laps: u16,
    saved: u16,
    loaded: u16,
    serial: Words,
    status: Words,
    /// The longest gap (ticks) between two timer runs since the last click.
    gap: u16,
    last: u32,
    next_count: u32,
}

#[window(id = 128, title = "Plus Blocking", at = (8, 44))]
impl Plus {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        if ui.every(1) {
            let now = tick_count();
            if self.last != 0 {
                self.gap = self.gap.max(now.wrapping_sub(self.last).min(65535) as u16);
            }
            self.last = now;
            if (now.wrapping_sub(self.next_count) as i32) >= 0 {
                self.next_count = now.wrapping_add(60);
                if self.left == 0 {
                    self.left = 10;
                    self.laps += 1;
                } else {
                    self.left -= 1;
                }
            }
        }
        ui.horizontal(|ui| {
            ui.label("Note:");
            ui.text_edit_singleline(&mut self.note);
        });
        ui.horizontal(|ui| {
            ui.label("Countdown:");
            ui.label(self.left);
            ui.label("Laps:");
            ui.label(self.laps);
        });
        ui.horizontal(|ui| {
            ui.label("Saved:");
            ui.label(self.saved);
            ui.label("Loaded:");
            ui.label(self.loaded);
        });
        ui.horizontal(|ui| {
            ui.label("Serial:");
            ui.add_sized([100, 16], Label::new(self.serial));
            ui.label("Gap:");
            ui.label(self.gap);
        });
        ui.horizontal(|ui| {
            ui.label("Status:");
            ui.add_sized([140, 16], Label::new(self.status));
        });
        ui.horizontal(|ui| {
            if ui.add(Button::new("Save").default()).clicked() {
                let t = tick_count();
                self.saved = save(self.note.as_bytes());
                self.status = p_rsrc!("Saved");
                log(b"save", tick_count().wrapping_sub(t), self.gap as u32);
                self.gap = 0;
            }
            if ui.button("Load").clicked() {
                let t = tick_count();
                self.loaded = load();
                self.status = p_rsrc!("Loaded");
                log(b"load", tick_count().wrapping_sub(t), self.gap as u32);
                self.gap = 0;
            }
            if ui.button("Send").clicked() {
                let t = tick_count();
                self.serial = send();
                log(b"send", tick_count().wrapping_sub(t), self.gap as u32);
                self.gap = 0;
            }
        });
    }
}

impl App for Plus {
    fn new() -> Self {
        Plus {
            note: Str::from_str("Hello from a Macintosh"),
            left: 10,
            laps: 0,
            saved: 0,
            loaded: 0,
            serial: p_rsrc!("Idle"),
            status: p_rsrc!("Ready"),
            gap: 0,
            last: 0,
            next_count: 0,
        }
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

run_app!(Plus);
