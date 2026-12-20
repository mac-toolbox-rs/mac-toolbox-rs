// expect: E0502
// HVec lock_mut inside with of the same vector.
use mac_toolbox::collections::HVec;
fn main() { let mut v: HVec<u8> = HVec::new(); v.push(1); v.with(|s| { v.lock_mut()[0] = 2; s[0] }); }
