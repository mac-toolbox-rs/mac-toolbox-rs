// expect: E0277
// A guard cannot reach another thread inside an Arc.
use mac_toolbox::handle::RawHandle;
fn main() { let h: &'static mut RawHandle = Box::leak(Box::new(RawHandle::new_clear(8))); let g = std::sync::Arc::new(h.lock()); std::thread::spawn(move || g.len()); }
