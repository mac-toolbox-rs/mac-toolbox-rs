// expect: E0505
// A borrow of a Pinned's contents cannot outlive unpin (the block unlocks).
use mac_toolbox::handle::RawHandle;
fn main() { let p = RawHandle::new_clear(16).pin(); let s: &[u8] = &p; let h = p.unpin_raw(); let _ = s[0]; drop(h); }
