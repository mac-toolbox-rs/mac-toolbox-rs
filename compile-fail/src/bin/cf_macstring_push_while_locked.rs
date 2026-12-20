// expect: E0499
// A MacString cannot grow while locked.
use mac_toolbox::collections::MacString;
fn main() {
    let mut s = MacString::from_macroman(b"text");
    let locked = s.lock();
    s.push(b'!'); // E0499
    drop(locked);
}
