// expect: E0599
// Handle<T>::pin needs T: Send + 'static.
use std::rc::Rc;
use mac_toolbox::handle::Handle;
fn main() {
    let h: Handle<Rc<u8>> = Handle::new(Rc::new(1));
    let _p = h.pin(); // E0599: bounds (Rc<u8> is not Send)
}
