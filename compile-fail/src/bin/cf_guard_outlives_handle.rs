// expect: E0597
// A guard cannot outlive its handle.
use mac_toolbox::handle::RawHandle;
fn main() {
    let guard;
    {
        let mut h = RawHandle::new_clear(16);
        guard = h.lock(); // E0597: `h` does not live long enough
    }
    let _ = guard.len();
}
