// expect: E0502
// A reference into the guard cannot live across a push that may move the block.
use mac_toolbox::collections::HVec;
fn main() { let mut v: HVec<u32> = HVec::new(); v.push(1); let mut g = v.lock_mut(); let s = &g[0]; g.push(2); let _ = *s; }
