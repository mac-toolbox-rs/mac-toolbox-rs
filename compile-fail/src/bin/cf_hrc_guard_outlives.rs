// expect: E0505
// An Hrc cannot be dropped while its guard lives (the last guard puts the state back).
use mac_toolbox::handle::Hrc;
fn main() {
    let rc = Hrc::new(3u8);
    let g = rc.lock();
    drop(rc); // E0505
    let _ = *g;
}
