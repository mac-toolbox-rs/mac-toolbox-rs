// expect: E0597
// A slice from a guard cannot outlive the handle.
use mac_toolbox::handle::RawHandle;
fn main() { let s: &[u8] = { let mut h = RawHandle::new_clear(8); let g = h.lock(); &g[..] }; let _ = s[0]; }
