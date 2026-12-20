//! Not an example: tasks in a window (feature `async`): one started by
//! `App::start`, one by a button, a cancel, and `Shared` values the window
//! shows as the tasks change them; a task that changes a `Shared` the
//! window does not show runs no `ui` (the "Runs:" count stays).
#![forbid(unsafe_code)]

use core::time::Duration;
use mac_toolbox_gui::aio::time::sleep;
use mac_toolbox_gui::*;

async fn count(left: Shared<u16>, from: u16) -> u16 {
    for n in (0..from).rev() {
        sleep(Duration::from_millis(100)).await;
        left.set(n);
    }
    from
}

async fn quiet(hidden: Shared<u32>) {
    for n in 0..20 {
        sleep(Duration::from_millis(10)).await;
        hidden.set(n);
    }
}

struct Tasks {
    left: Shared<u16>,
    done: u16,
    job: Task<u16>,
    hidden: Shared<u32>,
    quiet: Task<()>,
    runs: u32,
}

#[window(id = 128, title = "Tasks", at = (40, 40))]
impl Tasks {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        self.runs += 1;
        if let Some(n) = self.job.take_result() {
            self.done += n;
        }
        ui.horizontal(|ui| {
            ui.label("Left:");
            ui.label(self.left.get());
        });
        ui.horizontal(|ui| {
            ui.label("Done:");
            ui.label(self.done);
        });
        if ui.add_enabled(!self.job.running(), Button::new("Start")).clicked() {
            self.left.set(5);
            self.job = ui.spawn(count(self.left.clone(), 5));
        }
        if ui.add_enabled(self.job.running(), Button::new("Cancel")).clicked() {
            self.job.cancel();
        }
        ui.horizontal(|ui| {
            ui.label("Runs:");
            ui.label(self.runs);
        });
        if ui.add_enabled(!self.quiet.running(), Button::new("Quiet")).clicked() {
            self.quiet = ui.spawn(quiet(self.hidden.clone()));
        }
    }
}

impl App for Tasks {
    fn new() -> Self {
        Tasks { left: Shared::default(), done: 0, job: Task::none(), hidden: Shared::default(), quiet: Task::none(), runs: 0 }
    }
    fn start(&mut self, cx: &mut Start<'_>) {
        self.left.set(3);
        self.job = cx.spawn(count(self.left.clone(), 3));
    }
    #[menu_bar]
    fn menus(&mut self, ui: &mut Menus<Self>) {
        ui.menu_button("File", |ui| {
            if ui.add(Button::new("Quit").shortcut('Q')).clicked() {
                ui.quit();
            }
        });
    }
}

run_app!(Tasks);
