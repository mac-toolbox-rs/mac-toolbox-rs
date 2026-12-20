// expect: lifetime may not live long enough
// HHashMap::with cannot return its guard.
use mac_toolbox::collections::HHashMap;
fn main() { let m: HHashMap<u16, u16> = HHashMap::new(); let n = m.with(|g| g); let _ = n.len(); }
