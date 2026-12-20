// expect: E0502
// An HVec cannot grow inside its own with closure.
use mac_toolbox::collections::HVec;
fn main() { let mut v: HVec<u32> = HVec::new(); v.push(1); let _ = v.with(|s| { v.push(2); s[0] }); }
