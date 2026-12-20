// expect: E0502
// `with` lends `&T` with `&self`; `with_mut` needs `&mut`, so it cannot run inside (no `&T` and `&mut T` at once).
use mac_toolbox::handle::Handle;
fn main() {
    let mut h = Handle::new(1u32);
    h.with(|a| {
        h.with_mut(|b| *b += *a); // E0502
    });
}
