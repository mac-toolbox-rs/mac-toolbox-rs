// expect: E0499
// The same for a RawHandle, the second one locked high.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(16);
    let a = h.lock_mut();
    let b = h.lock_high_mut(); // E0499
    drop((a, b));
}
