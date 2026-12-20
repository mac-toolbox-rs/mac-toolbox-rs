// expect: ok
// Iterating locked HVecs by reference to their guards, and the ids that
// stay sound at run time.
use mac_toolbox::collections::HVec;
use mac_toolbox::handle::Hrc;
fn main() {
    let mut v: HVec<u32> = HVec::new();
    v.push(1);
    let mut sum = 0;
    for x in &v.lock() {
        sum += *x;
    }
    for x in &mut v.lock_mut() {
        *x += 1;
    }
    let g = v.lock();
    let n = g.iter().count();
    drop(g);
    let rc: Hrc<&'static str> = Hrc::new("x");
    *rc.lock_mut() = "y";
    let _ = (sum, n, rc.with(|s| s.len()));
}
