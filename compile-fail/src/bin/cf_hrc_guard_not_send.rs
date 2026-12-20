// expect: E0277
// An Hrc guard is not Send.
use mac_toolbox::handle::Hrc;
fn main() {
    let rc = Hrc::new(3u8);
    let g = rc.lock_mut();
    std::thread::scope(|s| {
        s.spawn(move || *g); // E0277
    });
}
