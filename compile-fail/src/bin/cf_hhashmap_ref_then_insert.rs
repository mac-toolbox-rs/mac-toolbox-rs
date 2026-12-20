// expect: E0499
// An HHashMap cannot grow under a reading guard.
use mac_toolbox::collections::HHashMap;
fn main() { let mut m: HHashMap<u16, u16> = HHashMap::new(); let g = m.lock(); m.insert(1, 2); let _ = g.len(); }
