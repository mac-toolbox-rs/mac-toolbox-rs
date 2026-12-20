// expect: E0599
// HVec<T>::pin needs T: Send + 'static.
use std::cell::Cell;
use mac_toolbox::collections::HVec;
fn main() {
    let mut v: HVec<*const u8> = HVec::new();
    v.push(core::ptr::null());
    let _p = v.pin(); // E0599: bounds (*const u8 is not Send)
    let _ = Cell::new(0);
}
