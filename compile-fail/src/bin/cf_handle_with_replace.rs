// expect: E0502
// Handle::with cannot replace the value it lends.
use mac_toolbox::handle::Handle;
fn main() { let mut h = Handle::new(1u32); let _ = h.with(|x| { h.replace(2); *x }); }
