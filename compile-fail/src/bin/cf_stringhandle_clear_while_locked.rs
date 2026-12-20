// expect: E0499
// A StringHandle cannot be changed while locked.
use mac_toolbox::collections::StringHandle;
use mac_toolbox::p;
fn main() {
    let mut s = StringHandle::from_pstr(p!("text"));
    let locked = s.lock();
    s.clear(); // E0499
    drop(locked);
}
