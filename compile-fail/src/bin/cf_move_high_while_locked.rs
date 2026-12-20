// expect: E0499
// move_high takes &mut: not while a guard lives.
use mac_toolbox::collections::HVec;
fn main() {
    let mut v: HVec<u8> = HVec::new();
    let locked = v.lock();
    v.move_high(); // E0499
    drop(locked);
}
