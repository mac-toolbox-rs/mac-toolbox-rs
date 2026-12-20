// expect: E0716
// An item of a writing guard's iterator cannot outlive the guard (and its
// lock): a &mut into a block that is unlocked again, which any allocation
// may move (lock review 2026-12-19, finding 2).
use mac_toolbox::collections::HVec;
use mac_toolbox::handle::RawHandle;
fn main() { let mut v: HVec<u32> = HVec::new(); v.push(1); let x: &mut u32 = (&mut v.lock_mut()).into_iter().next().unwrap(); let _big = RawHandle::new_clear(100_000); *x = 7; }
