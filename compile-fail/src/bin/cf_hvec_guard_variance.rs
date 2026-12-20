// expect: E0597
// A writing HVec guard is invariant: no short-lived reference stored into a 'static vector.
use mac_toolbox::collections::HVec;
fn main() { let mut v: HVec<&'static str> = HVec::new(); v.push("x"); { let s = String::from("y"); let mut g = v.lock_mut(); g[0] = &s; } let _ = v.len(); }
