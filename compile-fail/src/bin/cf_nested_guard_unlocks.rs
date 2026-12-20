// expect: E0499
// The old nested-guard bug: an inner guard's drop unlocked the block under the
// outer one. Two guards of one handle cannot be alive at once.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(16);
    let outer = h.lock();
    {
        let _inner = h.lock(); // E0499
    }
    let _ = outer[0];
}
