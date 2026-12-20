// expect: E0505
// A TextEditId borrows its TextEditHandle, whose drop disposes of the record
// (lock review, finding 3).
use mac_toolbox::textedit::TextEditHandle;
fn f(te: TextEditHandle) -> usize { let id = te.id(); drop(te); id.len() }
fn main() {}
