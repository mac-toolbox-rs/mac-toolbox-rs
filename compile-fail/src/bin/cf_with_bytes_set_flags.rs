// expect: E0502
// A with_bytes closure cannot change the handle's state (unlock it).
use mac_toolbox::handle::{HandleFlags, RawHandle};
fn main() { let mut h = RawHandle::new_clear(8); h.with_bytes(|_| h.set_flags(HandleFlags::empty())); }
