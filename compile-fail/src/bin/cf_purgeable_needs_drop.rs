// expect: cannot be kept in a purgeable handle
// mode: build
// A purge skips the value's destructor, so a value that needs drop (here a
// Vec, whose buffer would leak) cannot be made purgeable.
use mac_toolbox::handle::Handle;
fn main() { let mut h = Handle::new(vec![1u8, 2, 3]); h.make_purgeable(); let _ = h.try_with(|v| v.len()); }
