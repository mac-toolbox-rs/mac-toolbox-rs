//! The cooperative budget: on many Macs a File Manager call completes
//! inside its trap (QEMU's disks, SCSI before SCSI Manager 4.3), so a task
//! copying a file would never give the event loop a turn (measured: 16 ×
//! 8 KB writes with 0 passes of the loop). Every I/O future that finds its
//! call already complete takes one unit; after 8 units or one tick since the
//! budget was last renewed, it wakes itself and returns `Pending` once.
//!
//! The executor renews the budget before each task's poll; a future polled
//! by another executor still yields, because running out renews it too.

use super::cell::MainCell;
use super::irq;

const UNITS: u8 = 8;

struct Budget {
    left: u8,
    since: u32,
}

static BUDGET: MainCell<Budget> = MainCell::new(Budget { left: UNITS, since: 0 });

/// Renews the budget (the executor, before polling a task).
pub fn reset() {
    BUDGET.with(|b| {
        b.left = UNITS;
        b.since = irq::ticks_now();
    });
}

/// Takes one unit: `true` when the future may go on, `false` when it must
/// yield (wake itself and return `Pending` once). Running out renews the
/// budget for the next poll.
pub fn consume() -> bool {
    BUDGET.with(|b| {
        let now = irq::ticks_now();
        if b.left == 0 || now.wrapping_sub(b.since) >= 1 {
            b.left = UNITS;
            b.since = now;
            false
        } else {
            b.left -= 1;
            true
        }
    })
}

/// For calls that cost little, such as an Open Transport read of data that
/// is already there (one byte per call for `read_until`): only the tick
/// limit applies. Counting units there made a byte-by-byte reader yield
/// every 8 bytes (2000 lines took 4.1 s on Mac OS 9 instead of 0.7 s).
pub fn consume_cheap() -> bool {
    BUDGET.with(|b| {
        let now = irq::ticks_now();
        if now.wrapping_sub(b.since) >= 1 {
            b.left = UNITS;
            b.since = now;
            false
        } else {
            true
        }
    })
}
