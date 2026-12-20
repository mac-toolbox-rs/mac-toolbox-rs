// expect: E0505
// A typed Handle cannot be dropped while its guard lives.
use mac_toolbox::handle::Handle;
fn main() {
    let mut h = Handle::new(5u16);
    let locked = h.lock();
    drop(h); // E0505
    let _ = *locked;
}
