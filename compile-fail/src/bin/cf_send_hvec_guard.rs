// expect: E0277
// A collection's guard is not Send either.
use mac_toolbox::collections::HVec;
fn main() {
    let mut v: HVec<u8> = HVec::new();
    v.push(1);
    let locked = v.lock_high_mut();
    std::thread::scope(|s| {
        s.spawn(move || locked.len()); // E0277
    });
}
