// expect: E0599
// A Pinned cannot carry a !Send value to another thread.
use mac_toolbox::handle::Handle;
fn main() { let p = Handle::new(std::rc::Rc::new(1u32)).pin(); std::thread::spawn(move || { let _ = p.clone(); }); }
