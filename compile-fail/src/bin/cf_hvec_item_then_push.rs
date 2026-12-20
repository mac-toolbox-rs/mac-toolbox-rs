// expect: E0499
// An iterator item cannot escape the guard (E0716), and it keeps the vector borrowed (E0499).
use mac_toolbox::collections::HVec;
fn main() { let mut v: HVec<u32> = HVec::new(); v.push(1); let x = v.lock().into_iter().next().unwrap(); v.push(2); let _ = *x; }
