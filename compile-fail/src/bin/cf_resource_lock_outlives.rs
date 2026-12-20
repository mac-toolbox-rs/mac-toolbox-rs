// expect: E0597
// A locked copy of a resource cannot go to a plain thread.
use mac_toolbox::resources::{ResType, Resource};
fn main() {
    let Some(r) = Resource::get(ResType::new(b"STR#"), 200) else { return };
    let Some(mut copy) = r.to_handle() else { return };
    let locked = copy.lock_high();
    let bytes: &[u8] = &locked;
    std::thread::spawn(move || bytes.len()); // E0597
}
