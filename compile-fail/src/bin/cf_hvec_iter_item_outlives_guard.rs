// expect: E0716
// An item of a locked HVec's iterator cannot outlive the guard (and its lock):
// the guards are iterated by reference (lock review, finding 2).
use mac_toolbox::collections::HVec;
use mac_toolbox::handle::RawHandle;
fn main() { let mut v: HVec<u32> = HVec::new(); v.push(1); let x: &u32 = v.lock().into_iter().next().unwrap(); let _big = RawHandle::new_clear(100_000); let _ = *x; }
