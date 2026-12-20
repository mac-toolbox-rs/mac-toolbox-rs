// expect: E0505
// The handle cannot be dropped (disposed) while locked.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(64);
    let locked = h.lock();
    drop(h); // E0505: move out of `h` while borrowed
    drop(locked);
}
