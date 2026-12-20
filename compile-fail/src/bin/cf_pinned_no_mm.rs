// expect: E0599
// Pinned has no Memory Manager methods: no resize, no lock, no size change.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut p = RawHandle::new_clear(64).pin();
    let _ = p.resize(128); // E0599: no method `resize` on Pinned<[u8]>
}
