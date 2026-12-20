// expect: E0502
// A with_bytes closure cannot resize the block it lends.
use mac_toolbox::handle::RawHandle;
fn main() { let mut h = RawHandle::new_clear(8); let _ = h.with_bytes(|b| { let _ = h.resize(4000); b[0] }); }
