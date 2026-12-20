// expect: E0505
// A Pinned's slice cannot outlive the Pinned's drop.
use mac_toolbox::handle::RawHandle;
fn main() { let p = RawHandle::new_clear(16).pin(); let s: &[u8] = &p; drop(p); let _ = s[0]; }
