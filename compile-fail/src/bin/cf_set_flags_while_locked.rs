// expect: E0499
// set_flags (which could unlock the block) takes &mut: not while a guard lives.
use mac_toolbox::handle::{HandleFlags, RawHandle};
fn main() {
    let mut h = RawHandle::new_clear(64);
    let locked = h.lock_mut();
    h.set_flags(HandleFlags::empty()); // E0499
    drop(locked);
}
