// expect: E0597
// A plain (non-scoped) thread may not borrow a locked slice: it could outlive the lock.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(64);
    let locked = h.lock_high();
    let part: &[u8] = &locked;
    std::thread::spawn(move || part.len()); // E0597: `locked` does not live long enough
}
