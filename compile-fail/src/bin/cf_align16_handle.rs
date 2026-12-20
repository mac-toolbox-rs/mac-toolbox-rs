// expect: needs more alignment than a Memory Manager block has
// mode: build
// A value aligned to more than a Memory Manager block cannot live in a
// handle: it could be misaligned there (lock review, finding 9).
use mac_toolbox::handle::Handle;
#[repr(align(16))]
struct A16(u8);
fn main() { let h = Handle::new(A16(1)); let _ = h.with(|a| a.0); }
