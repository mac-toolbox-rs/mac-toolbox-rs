// expect: needs more alignment than a Memory Manager block has
// mode: build
// The same for an HVec's elements (lock review, finding 9).
use mac_toolbox::collections::HVec;
#[repr(align(16))]
struct A16(u8);
fn main() { let mut v: HVec<A16> = HVec::new(); v.push(A16(1)); let _ = v.len(); }
