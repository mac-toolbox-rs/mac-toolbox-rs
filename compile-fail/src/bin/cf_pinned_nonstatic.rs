// expect: E0597
// A Pinned cannot hold a borrow (it is 'static, to go to spawned threads).
use mac_toolbox::handle::Handle;
fn main() { let local = 5u32; let p = Handle::new(&local).pin(); std::thread::spawn(move || { let _ = **p; }); }
