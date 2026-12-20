// expect: E0499
// make_purgeable takes &mut: not while a guard lives.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(64);
    let locked = h.lock();
    h.make_purgeable(); // E0499
    drop(locked);
}
