// expect: E0277
// Pinned<T> for T: !Send cannot even be named.
use std::rc::Rc;
use mac_toolbox::handle::Pinned;
fn take(_: Pinned<Rc<u8>>) {} // E0277
fn main() {}
