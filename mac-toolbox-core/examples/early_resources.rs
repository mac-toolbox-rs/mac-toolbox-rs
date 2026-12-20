//! early_resources: resources on every Mac from the Macintosh 128K on (no
//! std, no allocator, no `unsafe`).
//!
//! The program's own resources (a `STR#` list made by the resource macros,
//! its CODE), the current-file calls (which the 64K ROM lacks: the framework
//! falls back to the whole chain and keeps only the current file's), a
//! System resource seen through the chain but not in the program's file,
//! and a preferences file of resources: created, written, read back,
//! replaced, read again, deleted. The checks go to the window and to the
//! file "Resources Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::files;
use mac_toolbox_core::resources::{self, ResFile, ResType, Resource};
use mac_toolbox_core::strings::Pstr255;
use mac_toolbox_core::{compat, p};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::string_list_rsrc;

#[string_list_rsrc(id = 128)]
pub enum Words {
    #[string("first")]
    First,
    #[string("second string")]
    Second,
    #[string("third, the last")]
    Third,
}

const PREFS: &mac_toolbox_core::pstr = p!("Early Prefs");

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Early Resources"), p!("Resources Result"));
    report.line(format_args!("64K ROM {}", compat::is_64k_rom() as u8));

    // --- The program's own STR# ---
    let mut buf = Pstr255::new();
    let second = Words::Second.load_into(&mut buf).as_bytes() == b"second string";
    let third = resources::string_from_list(128, 3);
    let list = Resource::get(ResType::new(b"STR#"), 128);
    let count = list.map(|r| r.with_data(|b| if b.len() >= 2 { u16::from_be_bytes([b[0], b[1]]) } else { 0 }));
    report.check(second && third.as_bytes() == b"third, the last" && count == Some(3), "own STR#",
        format_args!("3 strings, {} bytes", list.map(|r| r.size()).unwrap_or(0)));

    // --- Current-file calls ---
    let code0 = Resource::get_in_current_file(ResType::new(b"CODE"), 0);
    let system_pack = Resource::get(ResType::new(b"PACK"), 3);
    let pack_here = Resource::get_in_current_file(ResType::new(b"PACK"), 3);
    report.check(code0.is_some() && system_pack.is_some() && pack_here.is_none(), "current file",
        format_args!("CODE 0 here {}, PACK 3 in chain {}, here {}", code0.is_some(), system_pack.is_some(),
            pack_here.is_some()));
    let mut types = 0;
    let (mut has_code, mut has_strn, mut has_pack) = (false, false, false);
    for kind in resources::types() {
        types += 1;
        has_code |= kind == ResType::new(b"CODE");
        has_strn |= kind == ResType::new(b"STR#");
        has_pack |= kind == ResType::new(b"PACK");
    }
    let codes = resources::of_type(ResType::new(b"CODE")).count();
    report.check(has_code && has_strn && !has_pack && codes == 2, "list own types",
        format_args!("{} types, CODE x{}, STR# {}, no PACK {}", types, codes, has_strn, !has_pack));

    // --- A preferences file of resources ---
    let _ = files::delete(PREFS, 0);
    let created = ResFile::create(PREFS);
    let typed = files::file_info(PREFS, 0).and_then(|mut info| {
        info.file_type = *b"PREF";
        info.creator = *b"EARL";
        files::set_file_info(PREFS, 0, &info)
    });
    let kind = ResType::new(b"EPRF");
    let first = ResFile::open(PREFS).and_then(|file| {
        file.add(kind, 128, p!("settings"), b"volume=3;speed=9600")?;
        file.add(ResType::new(b"STR "), 128, p!(""), b"\x05hello")?;
        file.close()
    });
    report.check(created.is_ok() && typed.is_ok() && first.is_ok(), "prefs written",
        format_args!("create {:?}, type {:?}, add+close {:?}", created, typed, first));
    let read = ResFile::open(PREFS).map(|file| {
        let a = file.with_resource(kind, 128, |b| b == b"volume=3;speed=9600");
        let b = file.with_resource(ResType::new(b"STR "), 128, |b| b == b"\x05hello");
        let none = file.with_resource(kind, 999, |_| ()).is_none();
        (a, b, none)
    });
    report.check(read == Ok((Some(true), Some(true), true)), "prefs read back", format_args!("{:?}", read));
    let replaced = ResFile::open(PREFS).and_then(|file| {
        file.add(kind, 128, p!("settings"), b"volume=7")?;
        file.update()?;
        Ok(file.with_resource(kind, 128, |b| b == b"volume=7"))
    });
    let again = ResFile::open(PREFS).map(|file| file.with_resource(kind, 128, |b| b == b"volume=7"));
    report.check(replaced == Ok(Some(true)) && again == Ok(Some(true)), "prefs replaced",
        format_args!("{:?}, after reopening {:?}", replaced, again));
    let info = files::file_info(PREFS, 0);
    report.check(info.map(|i| i.file_type) == Ok(*b"PREF"), "prefs type", format_args!("{:?}",
        info.map(|i| core::str::from_utf8(&i.file_type).map(|_| ()).is_ok())));
    let deleted = files::delete(PREFS, 0);
    report.check(deleted.is_ok(), "prefs deleted", format_args!("{:?}", deleted));

    let _ = report.finish();
    early_report::pause(60);
}
