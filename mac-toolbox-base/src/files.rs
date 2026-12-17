//! Volumes (disks).
//!
//! ```rust,ignore
//! use mac_toolbox_core::files;
//!
//! match files::default_volume() {
//!     Ok(volume) => println!("{} has {} K free", volume.name, volume.free_bytes / 1024),
//!     Err(err) => println!("no volume: {}", err),
//! }
//! ```

use crate::error::{OsError, OsResult};
use crate::strings::{Pstr255, Pstr27};
use crate::sys;

/// What `GetVInfo` says about a volume.
#[derive(Clone, Copy, Debug)]
pub struct VolumeInfo {
    /// The volume's name.
    pub name: Pstr27,
    /// Its volume reference number, which other File Manager calls take.
    pub ref_num: i16,
    /// Free space in bytes.
    ///
    /// On a 68k Mac the call behind this counts at most 31,744 allocation
    /// blocks, so a large volume shows less than it has.
    pub free_bytes: u32,
}

/// The default volume: the one the application was started from, unless the
/// program has chosen another.
pub fn default_volume() -> OsResult<VolumeInfo> {
    crate::main_thread::assert_main("files::default_volume");
    volume_on_drive(0)
}

/// The volume in a drive, by drive number (1 is the first floppy drive; 0
/// means the default volume).
pub fn volume_on_drive(drive: i16) -> OsResult<VolumeInfo> {
    crate::main_thread::assert_main("files::volume_on_drive");
    // The Toolbox is given room for the longest string, whatever it writes.
    let mut name = Pstr255::new();
    let mut ref_num = 0i16;
    let mut free = 0i32;
    let err = unsafe { sys::GetVInfo(drive, name.as_mut_ptr(), &mut ref_num, &mut free) };
    OsError::check(err)?;
    let mut short = Pstr27::new();
    short.copy_from_pstr(&name);
    Ok(VolumeInfo { name: short, ref_num, free_bytes: free as u32 })
}
