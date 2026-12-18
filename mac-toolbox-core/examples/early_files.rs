//! early_files: files on every Mac from the Macintosh 128K on (MFS on the
//! 64K ROM, HFS later), with the framework's flat File Manager calls (no
//! std, no allocator, no `unsafe`).
//!
//! Standard File's Open and Save dialogs first, if someone clicks or types
//! within 10 seconds (the test runner then cancels both), then: free space; create (and create again: an error value);
//! write, read back and verify; append; seek; truncate; type and creator;
//! rename; list the volume; a resource fork; a file larger than the
//! program's free memory written and read back in 1 KB pieces; delete; free
//! space back. The checks go to the window and to the file "Files Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::{room, Report};
use mac_toolbox_core::files::{self, File, SeekFrom};
use mac_toolbox_core::{compat, p};
use mac_toolbox_macros::mac_main;

const NAME: &mac_toolbox_core::pstr = p!("EF Test");
const RENAMED: &mac_toolbox_core::pstr = p!("EF Renamed");
const BIG: &mac_toolbox_core::pstr = p!("EF Big");

fn pattern(i: usize) -> u8 {
    (i.wrapping_mul(7) ^ (i >> 8)) as u8
}

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Early Files"), p!("Files Result"));

    // --- Standard File (the runner clicks Cancel in each) ---
    let present = report.user_present(10);
    if present {
        let open = files::ask_open(&[*b"TEXT"]);
        let save = files::ask_save(p!("Save as:"), p!("Untitled"));
        report.check(open.is_none() && save.is_none(), "Standard File", format_args!("Open and Save shown, both cancelled"));
    } else {
        report.skip("Standard File", "the dialogs need someone to cancel them");
    }

    let stats = files::volume_stats(0);
    // (u32: dividing a u64, as its formatting does, links __udivdi3, which
    // the toolchain's compiler_builtins built for unwinding ties to
    // rust_eh_personality: a link error without std.)
    let free0 = stats.map(|s| s.free_bytes as u32).unwrap_or(0);
    match &stats {
        Ok(s) => report.check(s.free_bytes > 0, "volume", format_args!("{} free {} of {}, block {} HFS {}",
            core::str::from_utf8(s.name.as_bytes()).unwrap_or("?"), s.free_bytes as u32, s.total_bytes as u32, s.block_size,
            compat::has_hfs() as u8)),
        Err(e) => report.check(false, "volume", format_args!("{:?}", e)),
    }

    // Left over from an earlier run.
    for name in [NAME, RENAMED, BIG] {
        let _ = files::delete(name, 0);
    }

    // --- Create ---
    let created = files::create(NAME, 0, *b"ttxt", *b"TEXT");
    let again = files::create(NAME, 0, *b"ttxt", *b"TEXT");
    report.check(created.is_ok() && again.map_err(|e| e.code()) == Err(-48), "create",
        format_args!("{:?}, again {:?}", created, again));

    // --- Write 1000 bytes, read them back ---
    let mut data = [0u8; 1000];
    data.iter_mut().enumerate().for_each(|(i, b)| *b = pattern(i));
    let written = File::open(NAME, 0).and_then(|mut f| {
        let n = f.write(&data)?;
        f.close()?;
        Ok(n)
    });
    report.check(written == Ok(1000), "write", format_args!("{:?}", written));
    let mut back = [0u8; 1200];
    let read = File::open(NAME, 0).and_then(|mut f| {
        let n = f.read(&mut back)?; // asks for 1200: a short read at the end
        let len = f.len()?;
        let at_end = f.read(&mut back[n..])?;
        Ok((n, len, at_end))
    });
    report.check(read == Ok((1000, 1000, 0)) && back[..1000] == data[..], "read back",
        format_args!("{:?}, bytes equal {}", read, back[..1000] == data[..]));

    // --- Append, seek, truncate ---
    let appended = File::open(NAME, 0).and_then(|mut f| {
        let at = f.seek(SeekFrom::End(0))?;
        f.write(&data[..500])?;
        let len = f.len()?;
        f.seek(SeekFrom::Start(990))?;
        let mut piece = [0u8; 20];
        let n = f.read(&mut piece)?;
        let crossing = n == 20 && piece[..10] == data[990..] && piece[10..] == data[..10];
        f.set_len(1200)?;
        let cut = f.len()?;
        let pos = f.seek(SeekFrom::Current(-200))?;
        Ok((at, len, crossing, cut, pos))
    });
    report.check(appended == Ok((1000, 1500, true, 1200, 810)), "append seek truncate",
        format_args!("{:?}", appended));

    // --- Type and creator ---
    let info = files::file_info(NAME, 0);
    let set = info.and_then(|mut i| {
        i.file_type = *b"DATA";
        i.creator = *b"EARL";
        files::set_file_info(NAME, 0, &i)?;
        files::file_info(NAME, 0)
    });
    report.check(
        info.map(|i| (i.file_type, i.creator)) == Ok((*b"TEXT", *b"ttxt"))
            && set.map(|i| (i.file_type, i.creator)) == Ok((*b"DATA", *b"EARL")),
        "type and creator", format_args!("TEXT/ttxt -> DATA/EARL"));

    // --- Rename ---
    let renamed = files::rename(NAME, RENAMED, 0);
    let old_gone = File::open(NAME, 0).map(|_| ()).map_err(|e| e.code());
    let new_there = File::open(RENAMED, 0).and_then(|f| f.len());
    report.check(renamed.is_ok() && old_gone == Err(-43) && new_there == Ok(1200), "rename",
        format_args!("{:?}, old {:?}, new {:?}", renamed, old_gone, new_there));

    // --- List the volume ---
    let mut count = 0;
    let mut seen = None;
    for entry in files::entries(0) {
        count += 1;
        if entry.name.as_bytes() == RENAMED.as_bytes() {
            seen = Some((entry.data_len, entry.info.file_type));
        }
    }
    report.check(seen == Some((1200, *b"DATA")), "list", format_args!("{} files, ours {:?}", count, seen));

    // --- The resource fork, as bytes ---
    let rsrc = File::open_resource_fork(RENAMED, 0).and_then(|mut f| {
        f.write(b"fork")?;
        f.len()
    });
    report.check(rsrc == Ok(4), "resource fork", format_args!("{:?}", rsrc));

    // --- A file larger than free memory, in 1 KB pieces ---
    let memory = room();
    let disk = files::volume_stats(0).map(|s| s.free_bytes).unwrap_or(0) as usize;
    // (At most 1 MB: on a big Mac the point is made by the small ones.)
    let size = ((memory + 8 * 1024).min(disk.saturating_sub(6 * 1024)).min(1024 * 1024) / 1024) * 1024;
    let mut piece = [0u8; 1024];
    let big = files::create(BIG, 0, *b"EARL", *b"DATA").and_then(|_| {
        let mut f = File::open(BIG, 0)?;
        let mut at = 0;
        while at < size {
            piece.iter_mut().enumerate().for_each(|(i, b)| *b = pattern(at + i));
            f.write(&piece)?;
            at += piece.len();
        }
        f.seek(SeekFrom::Start(0))?;
        let (mut total, mut wrong) = (0usize, 0usize);
        loop {
            let n = f.read(&mut piece)?;
            if n == 0 {
                break;
            }
            wrong += piece[..n].iter().enumerate().filter(|&(i, &b)| b != pattern(total + i)).count();
            total += n;
        }
        f.close()?;
        Ok((total, wrong))
    });
    report.check(big == Ok((size, 0)) && size > 0, "big file",
        format_args!("{} bytes ({} memory free: larger {}), {:?}", size, memory, (size > memory) as u8, big));

    // --- Delete, and the space comes back ---
    let deleted = files::delete(BIG, 0).and(files::delete(RENAMED, 0));
    let gone = File::open(BIG, 0).map(|_| ()).map_err(|e| e.code());
    let _ = files::flush_volume(0);
    let free1 = files::volume_stats(0).map(|s| s.free_bytes as u32).unwrap_or(0);
    report.check(deleted.is_ok() && gone == Err(-43), "delete", format_args!("{:?}, open after {:?}", deleted, gone));
    report.check(free1 == free0, "space back", format_args!("{} free before, {} after", free0, free1));

    let _ = report.finish();
    // Unattended, the window stays 20 s (see early_hello).
    early_report::pause(if present { 60 } else { 20 * 60 });
}
