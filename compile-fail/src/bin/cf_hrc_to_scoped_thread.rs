// expect: E0277
// A scoped thread cannot use a shared Hrc (it would lock and count from another thread).
use mac_toolbox::handle::Hrc;
fn main() { let rc = Hrc::new(1u32); std::thread::scope(|s| { s.spawn(|| { let _ = *rc.lock(); }); }); }
