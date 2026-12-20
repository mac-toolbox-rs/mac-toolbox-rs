// expect: E0502
// A MacString cannot grow inside its own with closure.
use mac_toolbox::collections::MacString;
fn main() { let mut m = MacString::new(); let _ = m.with(|s| { m.push(b'a'); s.len() }); }
