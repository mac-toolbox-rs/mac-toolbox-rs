// expect: lifetime may not live long enough
// with_bytes cannot return the lent slice.
use mac_toolbox::handle::RawHandle;
fn main() { let h = RawHandle::new_clear(8); let s: &[u8] = h.with_bytes(|b| b); let _ = s.len(); }
