// expect: E0277
// Sharing the guard itself (not the slice) with a scoped thread is refused too.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(64);
    let locked = h.lock_high();
    let r = &locked;
    std::thread::scope(|s| {
        s.spawn(move || r.len()); // E0277: Locked is not Sync
    });
}
