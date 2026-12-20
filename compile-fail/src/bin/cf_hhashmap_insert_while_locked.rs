// expect: E0499
// An HHashMap cannot be changed (and grow into another handle) while locked.
use mac_toolbox::collections::HHashMap;
fn main() {
    let mut m: HHashMap<u16, u16> = HHashMap::new();
    let locked = m.lock();
    m.insert(1, 2); // E0499
    drop(locked);
}
