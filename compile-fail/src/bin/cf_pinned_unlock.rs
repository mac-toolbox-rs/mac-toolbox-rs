// expect: E0599
// Pinned has no unlock either (not even the unsafe raw one).
use mac_toolbox::handle::RawHandle;
fn main() {
    let p = RawHandle::new_clear(64).pin();
    unsafe { p.unlock_raw() }; // E0599
}
