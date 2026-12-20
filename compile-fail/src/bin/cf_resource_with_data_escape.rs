// expect: lifetime may not live long enough
// Resource::with_data cannot return the lent bytes.
use mac_toolbox::resources::{ResType, Resource};
fn main() { let r = Resource::get(ResType::new(b"STR "), 128).unwrap(); let s: &[u8] = r.with_data(|b| b); let _ = s.len(); }
