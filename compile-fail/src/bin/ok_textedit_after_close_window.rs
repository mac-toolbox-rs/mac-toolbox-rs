// expect: ok
// A TextEditHandle may outlive close_window (which leaves the record): its
// methods check that the record's window is open; once it is closed they
// change nothing, and the text can still be read.
use mac_toolbox::textedit::TextEditHandle;
use mac_toolbox::windows::{close_window, WindowHandle};
fn f(w: WindowHandle, te: TextEditHandle) -> usize { close_window(w); te.key(b'a'); te.len() }
fn main() {}
