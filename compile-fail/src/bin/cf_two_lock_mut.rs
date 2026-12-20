// expect: E0499
// Two mutable guards of one handle at once (the old Handle::lock_mut(&self) gave two &mut T).
use mac_toolbox::handle::Handle;
fn main() {
    let mut h = Handle::new(1u32);
    let a = h.lock_mut();
    let b = h.lock_mut(); // E0499
    drop((a, b));
}
