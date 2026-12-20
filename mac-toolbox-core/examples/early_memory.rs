//! early_memory: memory by hand on every Mac from the Macintosh 128K on
//! (no std, no `unsafe`; the Rust allocator only where this program opts in
//! with `#[mac_main(with_alloc)]`).
//!
//! Handles (allocate, write, resize, lock and unlock with the state flags,
//! lock high, purge), a typed `Handle`, `HVec` growth, a `HHashMap`,
//! pointers through the opted-in allocator (`Vec`, `Box`), and running out
//! of memory: handles are taken 4 KB at a time until the Memory Manager says
//! no, which must come back as an error value, then everything is given
//! back. The checks go to the window and to the file "Memory Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

#[path = "common/early_report.rs"]
mod early_report;

use alloc::boxed::Box;
use alloc::vec::Vec;
use early_report::{room, Report};
use mac_toolbox_core::collections::{HHashMap, HVec};
use mac_toolbox_core::handle::{Handle, HandleError, RawHandle};
use mac_toolbox_core::{compat, mem, p};
use mac_toolbox_macros::mac_main;

/// Blocks taken in the out-of-memory test, at most.
const BLOCKS: usize = 160;
const BLOCK: usize = 4096;

#[mac_main(with_alloc)]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Early Memory"), p!("Memory Result"));
    report.line(format_args!("64K ROM {}; free {} + growth {}", compat::is_64k_rom() as u8, mem::free_mem(),
        mem::heap_growth_room()));

    // --- A raw handle: allocate, write, resize, read back ---
    let mut raw = RawHandle::try_new(1000);
    let ok = raw.is_ok();
    report.check(ok, "handle new", format_args!("1000 bytes"));
    if let Ok(h) = raw.as_mut() {
        h.with_bytes_mut(|b| b.iter_mut().enumerate().for_each(|(i, x)| *x = i as u8));
        let resized = h.resize(3000).is_ok();
        let kept = h.with_bytes(|b| b.len() == 3000 && b[..1000].iter().enumerate().all(|(i, &x)| x == i as u8));
        report.check(resized && kept, "handle resize", format_args!("1000 -> {} bytes, data kept {}", h.size(), kept));

        // Lock state: a lock (here `with_bytes`'s) sets the flag, and puts
        // back the state it found: nested, the inner one leaves the outer
        // one's lock; after both, the block is unlocked again.
        let locked = h.with_bytes(|_| {
            h.with_bytes(|_| ());
            h.is_locked()
        });
        let unlocked = !h.is_locked();
        report.check(locked && unlocked, "lock flags", format_args!("locked {} then unlocked {}", locked, unlocked));

        // Lock high (MoveHHi where the ROM has it), and the state restored.
        let before = h.get_flags();
        let at = h.with_bytes(|b| b.as_ptr() as usize);
        let high_at = h.lock_high().as_ptr() as *const u8 as usize;
        let not_lower = high_at >= at;
        report.check(not_lower && h.get_flags() == before, "lock high", format_args!("not lower {}, flags restored", not_lower));

        // Purgeable flag.
        h.make_purgeable();
        let purgeable = h.is_purgeable();
        h.make_non_purgeable();
        report.check(purgeable && !h.is_purgeable(), "purgeable flag", format_args!("set and cleared"));
    }
    drop(raw);

    // --- Purging: a purgeable handle is emptied by PurgeMem ---
    match RawHandle::try_new(8000) {
        Ok(mut h) => {
            h.make_purgeable();
            mem::purge_mem(usize::MAX / 2);
            report.check(h.is_purged(), "purge", format_args!("purgeable 8000-byte block purged {}", h.is_purged()));
        }
        Err(e) => report.check(false, "purge", format_args!("{:?}", e)),
    }

    // --- A typed handle ---
    let mut typed = Handle::new([7u32; 16]);
    typed.with_mut(|v| v[15] = 99);
    let sum: u32 = typed.with(|v| v.iter().sum());
    let high = typed.lock_high()[15];
    report.check(sum == 7 * 15 + 99 && high == 99, "typed handle", format_args!("sum {}", sum));
    drop(typed);

    // --- HVec growth ---
    let mut numbers: HVec<u32> = HVec::new();
    let mut grew = 0;
    let mut last_cap = numbers.capacity();
    let mut pushed = true;
    for i in 0..3000u32 {
        if numbers.try_push(i).is_err() {
            pushed = false;
            break;
        }
        if numbers.capacity() != last_cap {
            grew += 1;
            last_cap = numbers.capacity();
        }
    }
    let total: u32 = numbers.with(|v| v.iter().sum());
    report.check(pushed && numbers.len() == 3000 && total == 2999 * 3000 / 2, "HVec grow",
        format_args!("3000 u32, {} regrowths, cap {}", grew, numbers.capacity()));
    report.mark();
    drop(numbers);

    // --- HHashMap ---
    let mut map: HHashMap<u16, u16> = HHashMap::new();
    for k in 0..200u16 {
        map.insert(k, k * 3);
    }
    let found = (0..200u16).all(|k| map.get(&k) == Some(k * 3));
    report.check(found && map.len() == 200, "HHashMap", format_args!("200 entries, all found {}", found));
    report.mark();
    drop(map);

    // --- Pointers through the opted-in allocator (NewPtr) ---
    let mut v: Vec<u16> = Vec::new();
    for i in 0..1000u16 {
        v.push(i);
    }
    let boxed = Box::new([3u8; 500]);
    report.check(v.len() == 1000 && v[999] == 999 && boxed[499] == 3, "Vec and Box",
        format_args!("1000 u16 and 500 bytes in non-relocatable blocks"));
    report.mark();
    let mut huge: Vec<u8> = Vec::new();
    let refused = huge.try_reserve(8 * 1024 * 1024).is_err();
    report.check(refused, "Vec 8 MB", format_args!("try_reserve refused {}", refused));
    drop(v);
    drop(boxed);

    // --- Out of memory: an error value, not a crash ---
    let before = room();
    // Blocks of a hundredth of the room (4 KB at least), so that the heap
    // runs out before the table does on any Mac.
    let block = (before / 100).max(BLOCK).next_multiple_of(1024);
    let mut blocks: [Option<RawHandle>; BLOCKS] = [const { None }; BLOCKS];
    let mut taken = 0;
    let mut error = None;
    for slot in blocks.iter_mut() {
        match RawHandle::try_new(block) {
            Ok(h) => {
                *slot = Some(h);
                taken += 1;
            }
            Err(e) => {
                error = Some(e);
                break;
            }
        }
    }
    let low = room();
    for slot in blocks.iter_mut() {
        *slot = None;
    }
    let after = room();
    let full = matches!(error, Some(HandleError::OutOfMemory));
    report.check(full, "out of memory", format_args!("{} x {} then {:?}; room {} -> {}", taken, block, error, before, low));
    // (Master pointer blocks the handles needed stay: 2 KB of slack.)
    report.check(after + 2048 >= before, "memory back", format_args!("room {} after freeing", after));
    let too_big = RawHandle::try_new(16 * 1024 * 1024);
    report.check(too_big.is_err(), "16 MB handle", format_args!("{:?}", too_big.err()));
    let temp = RawHandle::try_new_temp(1024);
    report.line(format_args!("temp memory: {}", if temp.is_ok() { "yes" } else { "none (no MultiFinder)" }));
    drop(temp);

    let _ = report.finish();
    early_report::pause(60);
}
