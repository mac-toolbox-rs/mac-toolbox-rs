// expect: E0505
// A ResFile cannot be dropped inside its own with_resource closure.
use mac_toolbox::resources::{ResFile, ResType};
use mac_toolbox::p;
fn main() { let f = ResFile::open(p!("Prefs")).unwrap(); let _ = f.with_resource(ResType::new(b"STR "), 1, |b| { drop(f); b.len() }); }
