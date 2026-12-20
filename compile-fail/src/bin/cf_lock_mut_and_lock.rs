// expect: E0499
// A reading guard beside a writing one.
use mac_toolbox::handle::RawHandle;
fn main() { let mut h = RawHandle::new_clear(8); let a = h.lock_mut(); let b = h.lock(); drop((a, b)); }
