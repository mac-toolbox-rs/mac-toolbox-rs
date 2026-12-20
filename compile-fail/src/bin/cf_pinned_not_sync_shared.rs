// expect: E0277
// Pinned<T> is Sync only when T is: sharing a Pinned<Cell<u8>> across threads is refused.
use std::cell::Cell;
use mac_toolbox::handle::Handle;
fn main() {
    let p = Handle::new(Cell::new(1u8)).pin();
    let r = &p;
    std::thread::scope(|s| {
        s.spawn(move || r.get()); // E0277: Cell<u8> is not Sync
    });
}
