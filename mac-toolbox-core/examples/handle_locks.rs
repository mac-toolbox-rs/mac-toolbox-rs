//! handle_locks: the lock rules of the handles and collections, checked on a
//! Mac (no std, no `unsafe`; runs on the Macintosh 128K).
//!
//! What is checked: a guard locks the block and puts back the state it found
//! (an unlocked block is unlocked again, a purgeable one purgeable, and one
//! locked by an outer `with_bytes` stays locked); `lock` leaves the block where
//! it is and `lock_high` does not move it lower; a locked block survives
//! `CompactMem` and `PurgeMem` in place; the typed handle's `with`,
//! `with_mut`, `replace` and `swap`; `Hrc`'s counted guards (readers of two
//! clones at once, no writer beside them, the state put back by the last
//! one); the collections' guards growing their block while they live
//! (`HVec`, `StringHandle`, `MacString`, `HHashMap`); and elements that free
//! handles of their own being dropped while the vector is locked. The checks
//! go to the window and to the file "Locks Result" ("RESULT n/n PASS").

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::collections::{HHashMap, HVec, MacString, StringHandle};
use mac_toolbox_core::handle::{Handle, Hrc, RawHandle};
use mac_toolbox_core::{mem, p};
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Handle Locks"), p!("Locks Result"));

    // --- RawHandle: the state put back, nesting, purgeable ---
    match RawHandle::try_new_clear(2000) {
        Ok(mut h) => {
            {
                let mut bytes = h.lock_mut();
                bytes.iter_mut().enumerate().for_each(|(i, b)| *b = i as u8);
            }
            let unlocked = !h.is_locked();
            let nested = h.with_bytes(|_| {
                h.with_bytes(|_| ());
                h.is_locked()
            });
            report.check(unlocked && nested && !h.is_locked(), "state put back",
                format_args!("unlocked after {} nested kept {} unlocked at end {}", unlocked, nested, !h.is_locked()));

            // A purgeable block, locked: not purged meanwhile, purgeable after.
            h.make_purgeable();
            let kept = {
                let bytes = h.lock();
                mem::purge_mem(usize::MAX / 2);
                bytes[1999] == (1999 % 256) as u8
            };
            let purgeable = h.is_purgeable() && !h.is_locked() && !h.is_purged();
            h.make_non_purgeable();
            report.check(kept && purgeable, "purgeable locked",
                format_args!("kept {} purgeable again {}", kept, purgeable));

            // `lock` leaves the block where it is; CompactMem moves nothing locked.
            let at = h.with_bytes(|b| b.as_ptr() as usize);
            let (where_locked, after_compact) = {
                let bytes = h.lock();
                let here = bytes.as_ptr() as *const u8 as usize;
                mem::compact_mem(usize::MAX / 2);
                (here, bytes.as_ptr() as *const u8 as usize)
            };
            let high_at = h.lock_high().as_ptr() as *const u8 as usize;
            report.check(where_locked == at && after_compact == at && high_at >= at, "lock in place",
                format_args!("lock at {:x}, high at {:x}", where_locked, high_at));
        }
        Err(e) => report.check(false, "state put back", format_args!("{:?}", e)),
    }
    report.mark();

    // --- Handle<T> ---
    let mut a = Handle::new([1u16; 8]);
    let mut b = Handle::new([2u16; 8]);
    a.with_mut(|v| v[7] = 9);
    let old = b.replace([3u16; 8]);
    a.swap(&mut b);
    let sums = (a.with(|v| v.iter().sum::<u16>()), b.with(|v| a.with(|w| v[7] + w[0])));
    let lock_ok = a.try_lock().map(|v| v[0] == 3).unwrap_or(false);
    report.check(old[0] == 2 && sums == (24, 12) && lock_ok, "typed handle",
        format_args!("sums {:?}, old {}", sums, old[0]));
    drop((a, b));

    // --- Hrc: counted guards ---
    let rc = Hrc::new(10u32);
    let rc2 = rc.clone();
    let (two_readers, no_writer) = {
        let r1 = rc.lock();
        let r2 = rc2.lock();
        (*r1 + *r2 == 20, rc.try_lock_mut().is_none() && rc2.try_lock_mut().is_none())
    };
    let wrote = match rc2.try_lock_mut() {
        Some(mut w) => {
            *w += 5;
            rc.try_lock().is_none() && rc.try_lock_mut().is_none()
        }
        None => false,
    };
    let after = *rc.lock();
    let with = rc.with(|v| rc2.with(|w| v + w));
    report.check(two_readers && no_writer && wrote && after == 15 && with == 30 && rc.strong_count() == 2, "Hrc guards",
        format_args!("readers {} no writer {} wrote {} value {}", two_readers, no_writer, wrote, after));
    drop(rc2);
    report.check(rc.try_unwrap().ok() == Some(15), "Hrc unwrap", format_args!("last reference"));
    report.mark();

    // --- Collections growing under their guards ---
    let mut v: HVec<u32> = HVec::new();
    {
        let mut g = v.lock_high_mut();
        for i in 0..600u32 {
            g.push(i);
        }
    }
    let total: u32 = v.with(|s| s.iter().sum());
    let mut it_sum = 0u32;
    for x in &v.lock() {
        it_sum += *x;
    }
    report.check(v.len() == 600 && total == 599 * 600 / 2 && it_sum == total, "HVec guard grows",
        format_args!("600 pushed under one guard, sum {}", total));
    drop(v);

    let mut s = StringHandle::from_pstr(p!("ab"));
    let pushed = {
        let mut g = s.lock_mut();
        (0..100).all(|_| g.push(b'c'))
    };
    let mut m = MacString::from_macroman(b"x");
    {
        let mut g = m.lock_high_mut();
        for _ in 0..500 {
            g.push(b'y');
        }
    }
    let mut map: HHashMap<u16, u16> = HHashMap::new();
    {
        let mut g = map.lock_mut();
        for k in 0..100u16 {
            g.insert(k, k + 1);
        }
    }
    let found = (0..100u16).all(|k| map.get(&k) == Some(k + 1));
    report.check(pushed && s.len() == 102 && m.len() == 501 && found && map.len() == 100, "collections grow",
        format_args!("string {} macstring {} map {}", s.len(), m.len(), map.len()));
    drop((s, m, map));

    // --- Elements that free handles, dropped while the vector is locked ---
    let mut owners: HVec<RawHandle> = HVec::new();
    for _ in 0..20 {
        if let Ok(h) = RawHandle::try_new_clear(300) {
            owners.push(h);
        }
    }
    let made = owners.len();
    let before = mem::free_mem();
    owners.clear();
    let freed = mem::free_mem() >= before + made * 300;
    report.check(made == 20 && freed, "drop while locked", format_args!("{} handles freed {}", made, freed));
    drop(owners);
    report.mark();

    let _ = report.finish();
}
