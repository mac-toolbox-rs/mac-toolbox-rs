//! dialog_tasks: async tasks go on while a dialog with keys for its buttons
//! waits, without std.
//!
//! A task counts tenths of a second and draws the count in a window of its
//! own while `DialogBox::wait_for_item_or_key` waits: Return and Escape press
//! the dialog's two buttons, and nothing is typed into its text field. Then a
//! task waits for a second dialog in front of the first, with other buttons
//! for the keys; when it is gone, Return presses the first dialog's button
//! again. Press Return and Escape now and then until the dialogs go away.
//!
//! The result goes to the file "Dialog Tasks Result".
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
extern crate alloc;

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
#[path = "../../mac-toolbox-core/examples/common/early_report.rs"]
mod early_report;

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod program {
    use alloc::format;
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use core::time::Duration;

    use super::early_report::{self, Report};
    use mac_toolbox_app::aio::spawn_local;
    use mac_toolbox_app::aio::time::{sleep, Instant};
    use mac_toolbox_core::dialogs::DialogBox;
    use mac_toolbox_core::p;
    use mac_toolbox_core::quickdraw::{set_port, Rect};
    use mac_toolbox_core::strings::Pstr255;
    use mac_toolbox_core::windows::{new_color_window, WindowHandle};
    use mac_toolbox_macros::mac_main;
    use mac_toolbox_rsrc::{modal_dialog_rsrc, ResourceId};

    const OK: i16 = 1;
    const CANCEL: i16 = 2;
    const NAME: i16 = 4;
    const TENTH: Duration = Duration::from_millis(100);

    /// The tenths the task has counted.
    static TENTHS: AtomicU32 = AtomicU32::new(0);
    /// The item that ended the second dialog's wait.
    static INNER: AtomicU32 = AtomicU32::new(0);

    #[modal_dialog_rsrc(
        id = 301,
        bounds = [120, 100, 230, 400],
        title = "",
        items = [
            static_text(bounds = [10, 10, 26, 290], "Press Return, then Escape."),
            edit_text(bounds = [36, 12, 52, 288], "initial"),
        ]
    )]
    enum KeysDialog {
        #[button(bounds = [76, 210, 96, 286], text = "OK")]
        Ok,
        #[button(bounds = [76, 120, 96, 196], text = "Cancel")]
        Cancel,
    }

    async fn clock(window: WindowHandle) {
        loop {
            sleep(TENTH).await;
            let tenths = TENTHS.load(Relaxed) + 1;
            TENTHS.store(tenths, Relaxed);
            // The port stays this window's: the dialog must not mind.
            let pen = set_port(&window);
            pen.erase_rect(&Rect::new(0, 0, 30, 80));
            pen.move_to(8, 20);
            pen.draw_string(&Pstr255::from_str_lossy(&format!("{tenths}")));
        }
    }

    #[mac_main(with_alloc)]
    fn main() {
        mac_toolbox_core::init::init_all();
        let mut report = Report::new(p!("Dialog Tasks"), p!("Dialog Tasks Result"));
        // Opened here: a window the task opened would be in front of the dialog.
        let window = new_color_window(&Rect::new(60, 420, 90, 500), p!("Clock"), false).expect("the clock's window");
        window.show();
        spawn_local(clock(window));

        let dialog = DialogBox::from_resource(ResourceId::new(301)).expect("the dialog");
        dialog.select_item_text(NAME);
        let (before, start) = (TENTHS.load(Relaxed), Instant::now());
        let (mut ok, mut cancel, mut others) = (0, 0, 0);
        while ok == 0 || cancel == 0 {
            match dialog.wait_for_item_or_key(OK, Some(CANCEL)) {
                OK => ok += 1,
                CANCEL => cancel += 1,
                _ => others += 1,
            }
        }
        let counted = TENTHS.load(Relaxed) - before;
        let due = start.elapsed().as_millis() as u32 / 100;
        let text = dialog.item_text(NAME);
        set_port(report.window());
        report.check(others == 0, "keys", format_args!("Return {} Escape {} other items {}", ok, cancel, others));
        report.check(text.as_bytes() == b"initial", "field", format_args!("{} characters", text.as_bytes().len()));
        report.check(counted >= due / 2, "tasks", format_args!("counted {} of {} tenths", counted, due));

        // The second dialog's keys both press item 2. This one has no cancel
        // button, so only Return ends its wait, with item 1.
        spawn_local(async {
            sleep(TENTH).await;
            let inner = DialogBox::from_resource(ResourceId::new(301)).expect("the second dialog");
            INNER.store(inner.wait_for_item_or_key(CANCEL, Some(CANCEL)) as u32, Relaxed);
        });
        let outer = dialog.wait_for_item_or_key(OK, None);
        let inner = INNER.load(Relaxed);
        set_port(report.window());
        report.check(inner == 2 && outer == OK, "dialog in a task", format_args!("inner item {} outer item {}", inner, outer));
        drop(dialog);

        let _ = report.finish();
        early_report::pause(60);
    }
}
