// expect: E0277
// `&HVec` is not iterable any more (it locked through `&self`): iterate `v.lock()`.
use mac_toolbox::collections::HVec;
fn main() {
    let v: HVec<u8> = HVec::new();
    for _ in &v {} // E0277: `&HVec<u8>` is not an iterator
}
