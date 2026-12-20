// expect: E0277
// A handle is not Send.
use mac_toolbox::handle::RawHandle;
fn main() {
    let h = RawHandle::new_clear(64);
    std::thread::spawn(move || h.size()); // E0277: RawHandle is not Send
}
