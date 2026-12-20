// expect: E0502
// Nor inside a `with_bytes` closure, which holds `&self`.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(64);
    h.with_bytes(|_| h.make_purgeable()); // E0502
}
