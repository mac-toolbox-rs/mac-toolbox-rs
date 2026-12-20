// expect: E0597
// Hrc<T> is invariant: lock_mut(&self) writes a T, so &Hrc<&'static str> cannot
// become &Hrc<&'short str> (lock review, finding 1).
use mac_toolbox::handle::Hrc;
fn main() {
    let rc: Hrc<&'static str> = Hrc::new("static");
    { let s = String::from("short"); let short: &Hrc<&str> = &rc; *short.lock_mut() = &s; }
    let dangling: &'static str = *rc.lock();
    let _ = dangling.len();
}
