// expect: E0499
// The same for a typed Handle.
use mac_toolbox::handle::Handle;
fn main() {
    let mut h = Handle::new([0u8; 32]);
    let locked = h.lock_high();
    h.make_purgeable(); // E0499
    drop(locked);
}
