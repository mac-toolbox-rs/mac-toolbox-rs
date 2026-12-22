//! dialog_threads: a modal dialog with keys for its buttons while a thread
//! works, with plain std.
//!
//! A `std::thread` counts while `DialogBox::wait_for_item_or_key` waits.
//! Return and Escape press the dialog's two buttons, the count goes on, and
//! nothing is typed into the dialog's text field. Behind the dialog the
//! program goes on (`main_thread::with_behind`): it draws its window, which
//! is uncovered every now and then, and is called between events. Press Return and Escape now
//! and then until the dialog goes away; the program prints
//! `dialog_threads: 4/4 PASS`. On a Mac without threads (a Macintosh Plus)
//! the count is not checked.
//!
//! Build (PowerPC): cargo build -p mac-toolbox --features std --example dialog_threads --release
//!        --target powerpc-apple-macos9 -Zbuild-std=std,panic_abort
//!        (68k: --target m68k-apple-macos, CARGO_PROFILE_RELEASE_LTO=fat)
#![forbid(unsafe_code)]

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
fn main() {
    program::main()
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod program {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    use mac_toolbox::dialogs::DialogBox;
    use mac_toolbox::events::Event;
    use mac_toolbox::main_thread::with_behind;
    use mac_toolbox::quickdraw::{set_port, Rect};
    use mac_toolbox::windows::{close_window, new_color_window};
    use mac_toolbox::prelude::*;

    const OK: i16 = 1;
    const CANCEL: i16 = 2;
    const NAME: i16 = 4;

    #[modal_dialog_rsrc(
        id = 301,
        bounds = [60, 100, 170, 400],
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

    pub fn main() {
        mac_toolbox::init::init_all();
        let count = Arc::new(AtomicU32::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let worker = {
            let (count, stop) = (count.clone(), stop.clone());
            thread::Builder::new().spawn(move || {
                while !stop.load(Relaxed) {
                    count.store(count.load(Relaxed) + 1, Relaxed);
                    thread::sleep(Duration::from_millis(20));
                }
            })
        };
        let threads = worker.is_ok();

        let window = new_color_window(&Rect::new(200, 100, 260, 400), p!("Behind"), false).expect("a window");
        window.show();
        let (mut turns, mut updates) = (0, 0);
        let mut behind = |event| match event {
            Event::Null => {
                turns += 1;
                if turns % 50 == 0 {
                    window.inval_rect(&Rect::from_size(300, 60));
                }
            }
            Event::Update(id) if window == id => {
                updates += 1;
                window.begin_update();
                set_port(&window).paint_rect(&Rect::from_size(10 * (updates % 30) as i16, 60));
                window.end_update();
            }
            _ => {}
        };

        let dialog = DialogBox::from_resource(ResourceId::new(301)).expect("the dialog");
        dialog.select_item_text(NAME);
        let before = count.load(Relaxed);
        let (mut ok, mut cancel, mut others) = (0, 0, 0);
        while ok == 0 || cancel == 0 {
            match with_behind(&mut behind, || dialog.wait_for_item_or_key(OK, Some(CANCEL))) {
                OK => ok += 1,
                CANCEL => cancel += 1,
                _ => others += 1,
            }
        }
        let counted = count.load(Relaxed) - before;
        let text = dialog.item_text(NAME);
        drop(dialog);
        close_window(window);
        stop.store(true, Relaxed);
        if let Ok(worker) = worker {
            worker.join().expect("the counting thread");
        }

        println!("Return {ok}, Escape {cancel}, other items {others}; the thread counted {counted}; behind {turns} turns, {updates} updates; field \"{text}\"");
        let checks = [others == 0, !threads || counted > 5, text.as_bytes() == b"initial", turns > 50 && updates > 1];
        let passed = checks.iter().filter(|&&ok| ok).count();
        println!("dialog_threads: {passed}/{} {}", checks.len(), if passed == checks.len() { "PASS" } else { "FAIL" });
        mac_toolbox::console::mark_seen();
    }
}
