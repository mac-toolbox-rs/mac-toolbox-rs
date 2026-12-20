// expect: E0277
// An Hrc guard cannot go to another thread.
use mac_toolbox::handle::Hrc;
fn main() { let rc = Hrc::new(1u32); let g = rc.lock(); let s: &'static _ = Box::leak(Box::new(g)); std::thread::spawn(move || { let _ = **s; }); }
