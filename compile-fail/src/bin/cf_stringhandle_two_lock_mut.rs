// expect: E0499
// Two writing guards of one StringHandle.
use mac_toolbox::collections::StringHandle;
fn main() { let mut s = StringHandle::new(); let a = s.lock_mut(); let b = s.lock_mut(); drop((a, b)); }
