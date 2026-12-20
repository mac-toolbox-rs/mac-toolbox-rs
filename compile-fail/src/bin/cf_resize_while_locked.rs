// expect: E0499
// The handle cannot be resized while locked.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(64);
    let locked = h.lock();
    let _ = h.resize(128); // E0499: `h` is borrowed mutably by the guard
    drop(locked);
}
