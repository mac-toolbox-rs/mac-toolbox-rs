// expect: E0597
// A chunk of a lent block cannot go to an unscoped thread (it would outlive the guard).
use mac_toolbox::handle::RawHandle;
fn main() { let mut h = RawHandle::new_clear(64); let mut g = h.lock_high_mut(); let c = g.chunks_mut(32).next().unwrap(); std::thread::spawn(move || c.fill(1)); }
