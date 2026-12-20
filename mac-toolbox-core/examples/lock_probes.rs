//! lock_probes: run-time checks, from safe code (no `unsafe`), of the holes
//! the handle-lock soundness review of 2026-12-19 found in safe code, each
//! now shut. The ones that are shut at compile time are in the compile-fail
//! suite (`compile-fail/`, `just compile-fail`): an `HVec` iterator item
//! that outlives its guard, `Hrc`'s variance, a `TextEditId` that outlives
//! its record, and over-aligned values in handles. This program checks the
//! rest on a Mac:
//!
//! - a `ControlHandle` and a `WindowId` kept after their window closed do
//!   nothing (they check the window list);
//! - a `StringHandle` of capacity 0 has its length byte;
//! - values in handles are aligned for every primitive type
//!   (`handle::BLOCK_ALIGN`);
//! - a `Resource` that the Toolbox released (the 64K and 128K ROMs'
//!   `GetNewWindow` releases its `WIND`) reads as gone, not as the block
//!   that took its master pointer;
//! - `Resource::with_data` leaves the Menu Manager's `HNoPurge` of a menu
//!   read inside it (only the lock is put back);
//! - `HHashMap::try_with_capacity` with a size that overflows gives `Err`;
//! - and three that held already: iterating a locked `HVec` keeps it in
//!   place across a compaction, `lock_high` of a purgeable block when memory
//!   is short, and `with_data`'s bytes across `GetNewWindow`.
//!
//! The results go to the window and to the file "Lock Probes Result" ("RESULT
//! n/n PASS"). It runs on every Mac, from the 128K with System 1.1.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::collections::{HHashMap, HVec, StringHandle};
use mac_toolbox_core::controls::{proc_id, ControlHandle};
use mac_toolbox_core::dialogs::DialogBox;
use mac_toolbox_core::handle::{Handle, Hrc, RawHandle};
use mac_toolbox_core::menus::Menu;
use mac_toolbox_core::quickdraw::Rect;
use mac_toolbox_core::resources::{ResType, Resource};
use mac_toolbox_core::windows::{close_window, new_color_window, WindowTemplate};
use mac_toolbox_core::{mem, p};
use mac_toolbox_macros::mac_main;
use mac_toolbox_rsrc::*;

#[window_rsrc(base_id = 300)]
enum ProbeWindows {
    #[wind(bounds = [60, 300, 120, 480], title = "Probe A", proc = NoGrowDoc, visible = false)]
    A,
    #[wind(bounds = [60, 300, 120, 480], title = "Probe B", proc = NoGrowDoc, visible = false)]
    B,
}

#[modal_dialog_rsrc(
    id = 320,
    bounds = [60, 300, 160, 500],
    title = "",
    items = [static_text(bounds = [10, 10, 26, 190], "Probe dialog")]
)]
enum ProbeDialog {
    #[button(bounds = [66, 120, 86, 186], text = "OK")]
    Ok,
}

#[resource(MENU, id = 140, purgeable = true)]
const PURGEABLE_MENU: MenuResource = menu_def! {
    title: "Probe",
    items: [item!("One"), item!("Two"), item!("Three")]
};

#[resource(MENU, id = 141, purgeable = true)]
const CONTROL_MENU: MenuResource = menu_def! {
    title: "Control",
    items: [item!("One"), item!("Two"), item!("Three")]
};

/// `n` blocks of `size` bytes filled with `byte`: they take the memory that
/// was freed, so a stale reference would read them.
fn fillers(n: usize, size: usize, byte: u8) -> HVec<RawHandle> {
    let mut v: HVec<RawHandle> = HVec::with_capacity(n);
    for _ in 0..n {
        if let Ok(mut h) = RawHandle::try_new_clear(size) {
            h.lock_mut().fill(byte);
            v.push(h);
        }
    }
    v
}

#[cfg(target_arch = "powerpc")]
const RESULT_NAME: &'static mac_toolbox_core::strings::pstr = p!("std-test:Lock Probes Result");
#[cfg(not(target_arch = "powerpc"))]
const RESULT_NAME: &'static mac_toolbox_core::strings::pstr = p!("Lock Probes Result");

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Lock Probes"), RESULT_NAME);

    // --- 1. Iterating a locked HVec: the block stays while the guard lives ---
    {
        let gap = RawHandle::new_clear(1200);
        let mut v: HVec<u32> = HVec::with_capacity(16);
        for i in 0..16u32 {
            v.push(0x1111_0000 + i);
        }
        let mut at = 0usize;
        let mut same = true;
        let mut f = None;
        for (i, x) in (&v.lock()).into_iter().enumerate() {
            if i == 0 {
                at = x as *const u32 as usize;
                drop(core::mem::replace(&mut f, None::<HVec<RawHandle>>));
                mem::compact_mem(usize::MAX / 2);
                f = Some(fillers(4, 600, 0xEE));
            }
            same &= *x == 0x1111_0000 + i as u32;
        }
        drop(gap);
        report.check(same, "HVec guard iteration", format_args!("16 items read across a compaction, first at {:x}", at));
        drop(f);
    }
    report.mark();

    // --- 2. ControlHandle kept after its window closed ---
    {
        match new_color_window(&Rect::new(60, 300, 120, 480), p!("Ctl"), false) {
            Some(w) => {
                match ControlHandle::create(&w, &Rect::new(10, 10, 26, 150), p!("B"), false, 7, 0, 10, proc_id::SCROLL_BAR) {
                    Some(c) => {
                        let (before, live_before) = (c.value(), c.is_live());
                        close_window(w); // DisposeWindow disposes of its controls
                        let f = fillers(6, 64, 0x5A);
                        c.set_value(3); // nothing, now
                        let (after, live_after) = (c.value(), c.is_live());
                        report.check(before == 7 && live_before && !live_after && after == 0, "ControlHandle after window closed",
                            format_args!("value {} live {} before, value {} live {} after (0x5A5A = 23130 would be a filler)",
                                before, live_before as u8, after, live_after as u8));
                        drop(f);
                    }
                    None => report.check(false, "ControlHandle after window closed", format_args!("NewControl gave nothing")),
                }
            }
            None => report.check(false, "ControlHandle after window closed", format_args!("no window")),
        }
    }
    report.mark();

    // --- 3. WindowId kept after its window closed ---
    {
        match new_color_window(&Rect::new(60, 300, 120, 480), p!("Id"), false) {
            Some(w) => {
                let id = w.id();
                id.set_ref_con(0x1234);
                let (before, open_before) = (id.get_ref_con(), id.is_open());
                close_window(w);
                let f = fillers(6, 160, 0x5B);
                id.set_ref_con(0x5678); // nothing, now
                let (after, open_after) = (id.get_ref_con(), id.is_open());
                report.check(before == 0x1234 && open_before && !open_after && after == 0, "WindowId after window closed",
                    format_args!("refCon {:x} open {} before, {:x} open {} after", before, open_before as u8, after, open_after as u8));
                drop(f);
            }
            None => report.check(false, "WindowId after window closed", format_args!("no window")),
        }
    }
    report.mark();

    // --- 4. StringHandle of capacity 0 still has its length byte ---
    {
        let mut tries = 0;
        let mut bad = 0;
        for i in 0..96u32 {
            let _f = fillers(2, 4 + (i as usize & 7), 0xC8);
            if let Ok(mut s) = StringHandle::try_with_capacity(0) {
                tries += 1;
                let seen = s.with(|text| text.as_raw_bytes().len());
                let (empty, lent) = (s.len(), seen);
                s.lock_mut().push(b'x');
                if empty != 0 || lent != 1 || s.len() != 1 {
                    bad += 1;
                }
            }
        }
        report.check(tries > 0 && bad == 0, "StringHandle capacity 0", format_args!("{} made, {} without their length byte", tries, bad));
    }
    report.mark();

    // --- 5. Values in handles are aligned (handle::BLOCK_ALIGN) ---
    {
        let need = core::mem::align_of::<u64>();
        let mut worst = 0usize;
        for pad in 0..12usize {
            let _p = RawHandle::new_clear(1 + pad);
            let mut h = Handle::new(1u64);
            let a = h.lock().as_ptr() as usize;
            let mut v: HVec<u64> = HVec::with_capacity(2);
            v.push(2);
            let b = v.lock().as_ptr() as usize;
            let rc = Hrc::new(3u64);
            let c = &*rc.lock() as *const u64 as usize;
            for x in [a, b, c] {
                worst = worst.max(x % need);
            }
        }
        report.check(worst == 0, "u64 aligned in handles",
            format_args!("align {} (BLOCK_ALIGN {}), largest misalignment {}", need, mac_toolbox_core::handle::BLOCK_ALIGN, worst));
    }
    report.mark();

    // --- 6. A Resource whose handle the Toolbox released (GetNewWindow) ---
    {
        let id = ProbeWindows::A.resource_id();
        match Resource::get(ResType::new(b"WIND"), id) {
            Some(r) => {
                let before = (r.info().res_type, r.size());
                let w = ProbeWindows::A.create();
                let made = w.is_some();
                let f = fillers(4, 40, 0x3C);
                let after = (r.info().res_type, r.size());
                let first = r.with_data(|b| b.first().copied());
                // Still the WIND (the ROM kept it), or gone: never another block.
                let kept = after == before && first != Some(0x3C);
                let gone = after.0 == ResType(0) && after.1 == 0 && first.is_none();
                report.check(kept || gone, "Resource after GetNewWindow",
                    format_args!("window {} type {} size {} -> type {} size {} ({}), first byte {:02x?}",
                        made as u8, before.0, before.1, after.0, after.1, if kept { "kept" } else if gone { "gone" } else { "OTHER BLOCK" }, first));
                drop(f);
            }
            None => report.check(false, "Resource after GetNewWindow", format_args!("no WIND {}", id)),
        }
    }
    report.mark();

    // --- 7. Resources of a dialog (GetNewDialog, DisposeDialog) ---
    {
        let _ = ProbeDialog::Ok;
        let dlog = Resource::get(ResType::new(b"DLOG"), 320);
        let ditl = Resource::get(ResType::new(b"DITL"), 320);
        let before = (dlog.map(|r| r.info().res_type), ditl.map(|r| r.info().res_type));
        let d = DialogBox::from_resource(ResourceId::new(320));
        let made = d.is_some();
        drop(d);
        let f = fillers(4, 40, 0x3D);
        let after = (dlog.map(|r| r.info().res_type), ditl.map(|r| r.info().res_type));
        let gone = |r: Option<ResType>| r.is_none() || r == Some(ResType(0));
        report.check(before == after || (gone(after.0) && gone(after.1)), "Resources after dialog",
            format_args!("dialog {} DLOG {:?} DITL {:?} -> DLOG {:?} DITL {:?}", made as u8, before.0, before.1, after.0, after.1));
        drop(f);
    }
    report.mark();

    // --- 8. with_data leaves the Menu Manager's HNoPurge of a menu read in it ---
    {
        let lent = Resource::get(ResType::new(b"MENU"), 140);
        let mut menu = None;
        if let Some(r) = lent {
            r.with_data(|_| menu = Menu::from_resource(PURGEABLE_MENU));
        }
        let control = Menu::from_resource(CONTROL_MENU);
        let before = (menu.map(|m| m.item_count()), control.map(|m| m.item_count()));
        mem::purge_mem(usize::MAX / 2);
        let after = (menu.map(|m| m.item_count()), control.map(|m| m.item_count()));
        report.check(before == after && before.0 == Some(3), "menu kept after with_data",
            format_args!("items (lent, control) {:?} -> after PurgeMem {:?}", before, after));
    }
    report.mark();

    // --- 9. lock_high of a purgeable block when memory is short ---
    {
        let mut h = RawHandle::new_clear(3000);
        h.lock_mut().fill(0x5A);
        let mut hog: HVec<RawHandle> = HVec::with_capacity(300);
        while hog.len() < 300 {
            match RawHandle::try_new(1000) {
                Ok(x) => hog.push(x),
                Err(_) => break,
            }
        }
        let held = hog.len();
        hog.pop();
        h.make_purgeable();
        let (ptr, first, purged) = match h.try_lock_high() {
            Ok(g) => (g.as_ptr() as *const u8 as usize, g.first().copied().unwrap_or(0), false),
            Err(_) => (0, 0, true),
        };
        report.check(purged || (ptr != 0 && first == 0x5A), "lock_high purgeable, memory short",
            format_args!("hog {} -> {} at {:x} first {:02x}", held, if purged { "purged before (Err)" } else { "locked" }, ptr, first));
        drop(hog);
    }
    report.mark();

    // --- 10. with_data's bytes across GetNewWindow ---
    {
        let id = ProbeWindows::B.resource_id();
        match Resource::get(ResType::new(b"WIND"), id) {
            Some(r) => {
                let (before, after, len, made) = r.with_data(|b| {
                    let before = [b[0], b[1], b[2], b[3], b[8], b[9]];
                    let w = ProbeWindows::B.create();
                    mem::compact_mem(usize::MAX / 2);
                    let f = fillers(6, b.len().max(8), 0x3E);
                    let after = [b[0], b[1], b[2], b[3], b[8], b[9]];
                    drop(f);
                    (before, after, b.len(), w.is_some())
                });
                report.check(before == after, "with_data bytes across GetNewWindow",
                    format_args!("window {} {} bytes {:02x?} -> {:02x?}", made as u8, len, before, after));
            }
            None => report.check(false, "with_data bytes across GetNewWindow", format_args!("no WIND {}", id)),
        }
    }
    report.mark();

    // --- 11. HHashMap with a size that overflows ---
    {
        let made = HHashMap::<u32, u32>::try_with_capacity(1usize << 31);
        let big = HHashMap::<u32, u32>::try_with_capacity(usize::MAX);
        report.check(made.is_err() && big.is_err(), "HHashMap capacity overflow",
            format_args!("1<<31: {}, usize::MAX: {}", if made.is_err() { "Err" } else { "Ok" }, if big.is_err() { "Err" } else { "Ok" }));
    }
    report.mark();

    let _ = report.finish();
    // The runner's marker, built at run time.
    report.line(format_args!("LOCK-PRO{}{}", "BES-FIN", if mem::free_mem() > 0 { "ISHED" } else { "ISHEX" }));
    early_report::pause(120);
}
