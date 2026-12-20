// expect: E0597
// An Hrc guard cannot outlive the clone it came from.
use mac_toolbox::handle::Hrc;
fn main() { let rc = Hrc::new(1u32); let g = { let c = rc.clone(); c.lock() }; let _ = *g; }
