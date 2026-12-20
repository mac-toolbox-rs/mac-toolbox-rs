// expect: needs more alignment than a Memory Manager block has
// mode: build
// The same for an Hrc's value (lock review, finding 9).
use mac_toolbox::handle::Hrc;
#[repr(align(16))]
struct A16(u8);
fn main() { let rc = Hrc::new(A16(1)); let _ = rc.with(|a| a.0); }
