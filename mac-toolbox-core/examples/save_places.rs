//! save_places: the disks, the System's folders, a folder and files by their
//! place, a copy of this program with both of its forks, and the dialog that
//! asks where to save a file, which this program answers itself with the
//! Return key (no std, no `unsafe`).
//!
//! Runs from the Macintosh 128K on; before System 7 only the disks can be
//! listed, and the rest must say so. The checks go to the window and to the
//! file "Places Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::error::OsError;
use mac_toolbox_core::files::{self, FileSpec, Folder};
use mac_toolbox_core::{events, os, p};
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Save Places"), p!("Places Result"));
    let here = files::volume_stats(0).map(|disk| disk.ref_num).unwrap_or(0);
    let count = files::volumes().count();
    let found = files::volumes().find(|disk| disk.ref_num == here);
    report.check(
        found.is_some_and(|disk| disk.total_bytes >= disk.free_bytes),
        "volumes",
        format_args!("{} disks", count),
    );
    // gestaltHasFSSpecCalls
    if os::gestalt(*b"fs  ").is_some_and(|has| has & 2 != 0) {
        // The program may have come from a CD.
        let here = files::volumes().find(|disk| !disk.locked).map_or(here, |disk| disk.ref_num);
        if let Err(error) = places(here, &mut report) {
            report.check(false, "an error", format_args!("{}", error));
        }
        // Standard File, which asks before Mac OS 8.5 and in 68k programs of
        // System 7, drops the keys that came before its dialog.
        let answers = os::gestalt(*b"sysv").is_some_and(|version| version >= 0x0850);
        if !answers && !report.user_present(5) {
            report.skip("the dialog", "nobody to answer it");
        } else if let Err(error) = dialog(here, &mut report) {
            report.check(false, "the dialog", format_args!("{}", error));
        }
    } else {
        let none = FileSpec::of_this_program().is_none() && Folder::system().is_none() && Folder::root(here).name().is_err();
        let refused = files::ask_where_to_save(p!("Save as:"), p!("Text"), None, *b"TEXT", *b"ttxt").is_err();
        report.check(none && refused, "before System 7", format_args!("no places"));
    }
    let _ = report.finish();
    early_report::pause(60);
}

fn places(here: i16, report: &mut Report) -> Result<(), OsError> {
    let system = Folder::system();
    let name = system.map(|folder| folder.name()).transpose()?;
    report.check(name.is_some_and(|name| name.len() > 0), "system folder", format_args!("{:?}", name.as_deref()));
    let disk = files::volume_stats(here)?;
    let root = Folder::root(here);
    report.check(root.name()?.as_bytes() == disk.name.as_bytes(), "root", format_args!("{:?}", &*root.name()?));

    let folder = root.create_folder(p!("Places Test"))?;
    let again = root.create_folder(p!("Places Test"))? == folder;
    let name = folder.name()?;
    report.check(again && name.as_bytes() == b"Places Test", "create_folder", format_args!("{:?}", &*name));

    let file = folder.file(p!("Letter"))?;
    file.delete()?;
    let before = file.exists();
    file.write_text(b"The first", None)?;
    file.write_text(b"Dear reader", Some(&[0, 0]))?;
    let mut text = [0; 64];
    let len = file.read(&mut text)?;
    let taken = root.create_folder(p!("Places Result")).is_err() || !root.file(p!("Places Result"))?.exists();
    report.check(
        !before && file.exists() && &text[..len] == b"Dear reader" && file.kind()? == (*b"TEXT", *b"ttxt") && taken,
        "write_text",
        format_args!("{} bytes", len),
    );

    // A folder is not a file to replace or delete.
    let inner = folder.create_folder(p!("Inner"))?;
    let named = folder.file(p!("Inner"))?;
    let refused = named.write_text(b"text", None).is_err() && named.delete().is_err();
    report.check(refused && folder.create_folder(p!("Inner"))? == inner, "a folder stays", format_args!("refused {}", refused));

    let program = FileSpec::of_this_program().ok_or(OsError(-43))?;
    let copy = folder.file(p!("Copy"))?;
    let mut copied = 0;
    program.copy_to(&copy, &mut |bytes| copied = bytes)?;
    let mut twice = 0;
    copy.copy_to(&folder.file(p!("Copy 2"))?, &mut |bytes| twice = bytes)?;
    report.check(
        copied > 0 && copied == twice && copy.kind()? == program.kind()? && copy.folder() == folder,
        "copy_to",
        format_args!("{:?}, {} bytes", &*program.name(), copied),
    );

    // In a folder of a folder, by a name in other letters.
    let deep = inner.file(p!("Places Deep"))?;
    deep.write_text(b"here", None)?;
    let (mut count, mut same) = (0, false);
    files::find_files(here, p!("PLACES deep"), |found| {
        count += 1;
        same = found.folder() == inner && found.name().as_bytes() == b"Places Deep";
        true
    })?;
    let mut others = 0;
    files::find_files(here, p!("Places Test"), |_| {
        others += 1;
        true
    })?;
    report.check(count == 1 && same && others == 0, "find_files", format_args!("{} found, {} folders", count, others));
    let mut path = [0; 256];
    let path = deep.path(&mut path)?;
    let right = path.strip_prefix(disk.name.as_bytes()) == Some(b":Places Test:Inner:Places Deep");
    report.check(right && deep.path(&mut [0; 20]).is_err(), "path", format_args!("{} characters", path.len()));
    deep.delete()?;
    for name in [p!("Letter"), p!("Copy"), p!("Copy 2")] {
        folder.file(name)?.delete()?;
    }
    let none = !file.exists() && !copy.exists();
    report.check(none, "delete", format_args!("nothing left"));
    Ok(())
}

/// The dialog is answered with a key that waits for it (or by the user: Cancel,
/// then Save).
fn dialog(here: i16, report: &mut Report) -> Result<(), OsError> {
    let folder = Some(Folder::root(here).create_folder(p!("Places Test"))?);
    events::post_key(0x1B);
    let canceled = files::ask_where_to_save(p!("Not this one:"), p!("Nothing"), folder, *b"TEXT", *b"ttxt")?.is_none();
    report.check(canceled, "cancel", format_args!("no place"));
    events::post_key(b'\r');
    let Some(place) = files::ask_where_to_save(p!("Save the text as:"), p!("Places Text"), folder, *b"TEXT", *b"ttxt")? else {
        report.check(false, "save", format_args!("canceled"));
        return Ok(());
    };
    let file = *place.file();
    let replacing = place.is_replacing();
    file.write_text(b"Saved", None)?;
    place.complete()?;
    let there = file.exists();
    file.delete()?;
    report.check(
        there && !replacing && Some(file.folder()) == folder && file.name().as_bytes() == b"Places Text",
        "save",
        format_args!("in {:?}, asked for {:?}", file.folder(), folder),
    );
    Ok(())
}
