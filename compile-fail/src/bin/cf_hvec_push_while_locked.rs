// expect: E0499
// An HVec cannot grow while locked (a collection mutated under its guard).
use mac_toolbox::collections::HVec;
fn main() {
    let mut v: HVec<u32> = HVec::new();
    v.push(1);
    let locked = v.lock();
    v.push(2); // E0499: `v` is borrowed mutably by the guard
    drop(locked);
}
