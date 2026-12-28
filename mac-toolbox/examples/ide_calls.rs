//! ide_calls: calls that a development environment needs, with plain std.
//!
//! Escape and Command-period press the cancel button of a dialog in
//! `main_thread::with_cancel_item`, also while no thread runs; large vectors
//! grow and shrink; and on PowerPC a terminal, a file's Finder type, and the
//! path of a file that the Finder names. Press Escape now and then until the
//! dialog goes away; the program prints `ide_calls: N/N PASS`.
//!
//! Build: as `dialog_threads`.
#![forbid(unsafe_code)]

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
fn main() {
    program::main()
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod program {
    use mac_toolbox::collections::HVec;
    use mac_toolbox::dialogs::DialogBox;
    use mac_toolbox::main_thread::with_cancel_item;
    use mac_toolbox::prelude::*;

    const CANCEL: i16 = 2;
    const NAME: i16 = 4;

    #[modal_dialog_rsrc(
        id = 302,
        bounds = [60, 100, 170, 400],
        title = "",
        items = [
            static_text(bounds = [10, 10, 26, 290], "Press Escape, twice."),
            edit_text(bounds = [36, 12, 52, 288], "initial"),
        ]
    )]
    enum CancelDialog {
        #[button(bounds = [76, 210, 96, 286], text = "OK")]
        Ok,
        #[button(bounds = [76, 120, 96, 196], text = "Cancel")]
        Cancel,
    }

    struct Checks(u32, u32);

    impl Checks {
        fn check(&mut self, ok: bool, what: &str) {
            self.0 += ok as u32;
            self.1 += 1;
            println!("{} {what}", if ok { "ok  " } else { "FAIL" });
        }
    }

    pub fn main() {
        mac_toolbox::init::init_all();
        let mut checks = Checks(0, 0);
        large(&mut checks);
        #[cfg(target_arch = "powerpc")]
        parent(&mut checks).expect("the calls for programs");

        let dialog = DialogBox::from_resource(ResourceId::new(302)).expect("the dialog");
        let hits = [(); 2].map(|()| with_cancel_item(CANCEL, || dialog.wait_for_item()));
        let text = dialog.item_text(NAME);
        drop(dialog);
        checks.check(hits == [CANCEL; 2], &format!("cancel key without threads: items {hits:?}"));
        checks.check(text.as_bytes() == b"initial", "nothing typed into the field");
        println!("ide_calls: {}/{} {}", checks.0, checks.1, if checks.0 == checks.1 { "PASS" } else { "FAIL" });
        mac_toolbox::console::mark_seen();
    }

    fn large(checks: &mut Checks) {
        let mut data = HVec::try_large(100_000, 7u16).expect("a large vector");
        let grown = data.try_resize(300_000, 9).is_ok() && data.len() == 300_000;
        let kept = data.with(|all| all[..100_000].iter().all(|&v| v == 7) && all[100_000..].iter().all(|&v| v == 9));
        let shrunk = data.try_resize(10, 0).is_ok() && data.with(|all| all == [7; 10]);
        checks.check(grown && kept && shrunk, "a large vector grows and shrinks");
    }

    #[cfg(target_arch = "powerpc")]
    fn parent(checks: &mut Checks) -> std::io::Result<()> {
        use mac_toolbox::files::FileSpec;
        use mac_toolbox::unix::{self, FinderInfo, Terminal};
        use std::io::{ErrorKind, Read, Write};
        use std::path::Path;

        unix::prepare();
        let (mut terminal, side) = Terminal::open(80, 24)?;
        terminal.resize(100, 30)?;
        let empty = terminal.read(&mut [0; 8]).err().map(|e| e.kind());
        let mut program = std::fs::File::from(side);
        program.write_all(b"hello")?;
        let mut bytes = [0; 8];
        let count = terminal.read(&mut bytes)?;
        checks.check(empty == Some(ErrorKind::WouldBlock) && &bytes[..count] == b"hello", "a terminal never waits");

        let mut buffer = [0; 1024];
        let own = FileSpec::of_this_program().expect("this program's file");
        let path = unix::path_from_mac(own.path(&mut buffer).expect("its path"));
        let info = FinderInfo::of(&path)?;
        checks.check(path.is_file() && &info.file_type() == b"APPL", &format!("this program is {}", path.display()));
        let folder = unix::folder(path.parent().expect("its folder")).expect("its folder's number");
        checks.check(folder.file(&own.name()).is_ok_and(|file| file.exists()), "the folder of a path");

        // On the first disk that takes a file: the program's own may be a CD.
        let mut places = std::fs::read_dir("/")?.flatten().map(|disk| disk.path().join("ide_calls test"));
        if let Some(file) = places.find(|file| std::fs::write(file, "x").is_ok()) {
            let wanted = FinderInfo::new(*b"TEXT", *b"IDE!");
            wanted.set(&file)?;
            checks.check(FinderInfo::of(&file)? == wanted, &format!("type and creator of {}", file.display()));
            std::fs::remove_file(&file)?;
        }

        let accents = unix::path_from_mac(b"Caf\x8E:a/b:\xDB.c");
        checks.check(accents == Path::new("/Café/a:b/€.c"), "a path from the Finder in UTF-8");
        println!("home {:?}, root {:?}, idle {}", unix::home(), unix::root(), unix::idle_ticks());
        Ok(())
    }
}
