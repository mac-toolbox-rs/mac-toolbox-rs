// expect: E0502
// The handle cannot be unlocked through another path while locked, not even
// with the unsafe raw unlock: the guard holds `&mut`.
use mac_toolbox::handle::RawHandle;
fn main() {
    let mut h = RawHandle::new_clear(64);
    let locked = h.lock_mut();
    unsafe { h.unlock_raw() }; // E0502: `h` is mutably borrowed
    drop(locked);
}
