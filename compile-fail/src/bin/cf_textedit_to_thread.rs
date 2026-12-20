// expect: E0277
// A TextEdit record cannot go to another thread.
use mac_toolbox::textedit::TextEditHandle;
fn f(te: TextEditHandle) { std::thread::spawn(move || drop(te)); }
fn main() {}
