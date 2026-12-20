// expect: E0277
// A lock guard is neither Send nor Sync: it puts the state back on drop, on the main thread.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(64);
    let locked = h.lock_high();
    std::thread::scope(|s| {
        s.spawn(move || locked.len()); // E0277: Locked is not Send
    });
}
