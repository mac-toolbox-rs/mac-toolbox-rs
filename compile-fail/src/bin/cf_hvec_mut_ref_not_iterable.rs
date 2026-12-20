// expect: E0277
// &mut HVec is not iterable: the guard it would lock would live inside the
// iterator, and the items would outlive it (lock review, finding 2). Iterate
// `&mut v.lock_mut()` instead.
use mac_toolbox::collections::HVec;
fn main() { let mut v: HVec<u32> = HVec::new(); v.push(1); for x in &mut v { *x = 7; } }
