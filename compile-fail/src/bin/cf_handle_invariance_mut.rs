// expect: E0597
// &mut Handle<&'static T> cannot be shortened (Handle is only covariant behind &).
use mac_toolbox::handle::Handle;
fn main() { let mut h: Handle<&'static str> = Handle::new("x"); { let s = String::from("y"); let h2: &mut Handle<&str> = &mut h; h2.with_mut(|v| *v = &s); } let _ = h.with(|v| v.len()); }
