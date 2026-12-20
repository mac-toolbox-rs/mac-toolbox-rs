// expect: E0499
// A reading guard beside a writing one.
use mac_toolbox::handle::Handle;
fn main() {
    let mut h = Handle::new(1u32);
    let w = h.lock_mut();
    let r = h.lock(); // E0499
    drop((w, r));
}
