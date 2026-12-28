//! Volumes (disks), for programs without std.
//!
//! With the feature `std` none of this is public: the application's folder
//! is `std::env::current_dir()`, a relative path given to `std::fs` starts
//! there, and `std::fs` works from any thread.
//!
//! ```rust,ignore
//! use mac_toolbox_core::files;
//!
//! match files::default_volume() {
//!     Ok(volume) => println!("{} has {} K free", volume.name, volume.free_bytes / 1024),
//!     Err(err) => println!("no volume: {}", err),
//! }
//! ```

// With std these items are deprecated (see `__std_replaces!`); they use each other.
#![allow(deprecated)]

use crate::error::{OsError, OsResult};
use crate::strings::{Pstr255, Pstr27};
use crate::sys;

crate::__std_replaces! { "with the feature `std` use std::env::current_dir() and std::fs";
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
}

crate::__std_replaces! { "with the feature `std` the application's folder is std::env::current_dir(), and a relative std::fs path starts there";
/// The default volume: the one the application was started from, unless the
/// program has chosen another.
pub fn default_volume() -> OsResult<VolumeInfo> {
    crate::main_thread::assert_main("files::default_volume");
    volume_on_drive(0)
}
}

crate::__std_replaces! { "with the feature `std` use std::env::current_dir() and std::fs";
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
}

// ============================================================================
// Volume space (with and without std)
// ============================================================================

// Which volume a path names (pure, host-tested; for `volume_stats_of`).
#[cfg(feature = "std")]
mod volume_path;

/// A volume's name and size, from the File Manager (`PBXGetVolInfo`, or
/// `PBHGetVInfo` on a system without it). Plain
/// data (`Send`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VolumeStats {
    /// The volume's name (HFS: at most 27 characters, Mac OS Roman;
    /// `String::from(&*stats.name)` with std).
    pub name: Pstr27,
    /// Its volume reference number, which [`volume_stats`] and other File
    /// Manager calls take.
    pub ref_num: i16,
    /// Free space in bytes.
    pub free_bytes: u64,
    /// The volume's size in bytes (its allocation blocks).
    pub total_bytes: u64,
    /// The size of an allocation block in bytes: a file takes a whole
    /// number of them.
    pub block_size: u32,
    /// Locked, by hardware (a locked floppy, a CD) or by software.
    pub locked: bool,
}

/// The volume with reference number `ref_num` (0: the default volume, the
/// current folder's; a drive number works too).
///
/// The sizes are the volume's whole ones where the system has
/// `PBXGetVolInfo` (System 7.5.2 and later; found at run time, so a program
/// still starts where it is missing). Before that the File Manager's
/// `PBHGetVInfo` answers, which counts at most 65,535 allocation blocks and
/// reports at most 2 GB.
///
/// Any thread, on the same basis as `std::fs`: with std the query is made
/// on the main thread, at once when the main thread asks, and for another
/// thread where the C library makes that thread's file calls (a preemptive
/// thread of Mac OS 8.6 and 9 waits until the main thread waits: an event
/// loop, a join, a lock). Without std there is one thread.
#[inline]
pub fn volume_stats(ref_num: i16) -> OsResult<VolumeStats> {
    query_volume(ref_num, None)
}

/// The volume that `path` is on: a full path names it (`/Macintosh
/// HD/Folder/file` or `Macintosh HD:Folder:file`), a relative path is on
/// the current folder's volume (`std::env::current_dir()`), as in
/// `std::fs`. The path itself need not exist; its volume must
/// (`ErrorKind::NotFound` otherwise). Any thread, as `std::fs` (see
/// [`volume_stats`] for that and for the sizes).
///
/// std has no call for a volume's free space or size; this is it.
#[cfg(feature = "std")]
#[inline]
pub fn volume_stats_of<P: AsRef<std::path::Path>>(path: P) -> std::io::Result<VolumeStats> {
    use std::io::{Error, ErrorKind};
    use volume_path::VolumePart;
    let bytes = path.as_ref().as_os_str().as_encoded_bytes();
    let found = match volume_path::volume_part(bytes) {
        VolumePart::Current => query_volume(0, None),
        part @ VolumePart::Named(..) => {
            let mut name = Pstr255::new();
            let raw = name.as_raw_buffer_mut();
            let Some(len) = part.write_name(&mut raw[1..]) else {
                return Err(Error::new(ErrorKind::InvalidInput, "volume name too long"));
            };
            raw[0] = len as u8;
            query_volume(0, Some(name))
        }
        VolumePart::None => return Err(Error::new(ErrorKind::InvalidInput, "the path names no volume")),
    };
    found.map_err(|err| {
        let kind = match err.code() {
            -35 /* nsvErr */ | -43 /* fnfErr */ | -120 /* dirNFErr */ => ErrorKind::NotFound,
            -37 /* bdNamErr */ | -50 /* paramErr */ => ErrorKind::InvalidInput,
            _ => ErrorKind::Other,
        };
        Error::new(kind, err)
    })
}

/// The query on the thread that may make it: with std on classic Mac OS it
/// runs on the main thread, as the C library's own file calls do (see
/// `on_main`); elsewhere on the calling thread.
#[inline]
fn query_volume(ref_num: i16, name: Option<Pstr255>) -> OsResult<VolumeStats> {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    {
        on_main::query(ref_num, name)
    }
    #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
    {
        query_volume_here(ref_num, name)
    }
}

/// The File Manager's answer, by reference number, or by the volume name in
/// `name` ("Name:") when there is one: `PBXGetVolInfo` where the system has
/// it, else `PBHGetVInfo`.
#[inline]
fn query_volume_here(ref_num: i16, name: Option<Pstr255>) -> OsResult<VolumeStats> {
    // The File Manager writes the volume's name into the buffer, whatever it
    // was given: room for the longest string.
    let mut buffer = name.unwrap_or_default();
    // -1: by the name (then the reference number), 0: by the reference number.
    let index: i16 = if name.is_some() { -1 } else { 0 };
    let mut short = Pstr27::new();
    if let Some(call) = extended::find() {
        let mut pb = sys::XVolumeParam::default();
        pb.ioNamePtr = buffer.as_mut_ptr();
        pb.ioVRefNum = ref_num;
        pb.ioVolIndex = index;
        let err = unsafe { extended::call(call, &mut pb) };
        // paramErr: a file system that does not know the call; ask the old way.
        if err != -50 {
            OsError::check(err)?;
            let (ref_num, free, total, block, attributes) =
                (pb.ioVRefNum, pb.ioVFreeBytes, pb.ioVTotalBytes, pb.ioVAlBlkSiz, pb.ioVAtrb);
            short.copy_from_pstr(&buffer);
            return Ok(VolumeStats {
                name: short,
                ref_num,
                free_bytes: free,
                total_bytes: total,
                block_size: block,
                locked: attributes as u16 & 0x8080 != 0,
            });
        }
        buffer = name.unwrap_or_default();
    }
    let mut pb = sys::HParamBlockRec::default();
    let err = unsafe {
        let v = &mut pb.volumeParam;
        v.ioNamePtr = buffer.as_mut_ptr();
        v.ioVRefNum = ref_num;
        v.ioVolIndex = index;
        sys::PBHGetVInfoSync(&mut pb)
    };
    OsError::check(err)?;
    let v = unsafe { pb.volumeParam };
    let (ref_num, free, total, block, attributes) = (v.ioVRefNum, v.ioVFrBlk, v.ioVNmAlBlks, v.ioVAlBlkSiz, v.ioVAtrb);
    short.copy_from_pstr(&buffer);
    let total_bytes = total as u64 * block as u32 as u64;
    Ok(VolumeStats {
        name: short,
        ref_num,
        // For a volume over 2 GB this call pins the two counts apart, and
        // the free one can come out the larger (seen on Mac OS 9.2.1: 44,620
        // free of 43,600 blocks on a 3 GB volume): never more than the size.
        free_bytes: (free as u64 * block as u32 as u64).min(total_bytes),
        total_bytes,
        block_size: block as u32,
        // Bit 7: locked by software; bit 15: by hardware.
        locked: attributes as u16 & 0x8080 != 0,
    })
}

/// `PBXGetVolInfo`, the call that gives a volume's whole size (System 7.5.2
/// and later), found at run time: a program that names it outright would not
/// start on a PowerPC system whose InterfaceLib lacks it, and on 68k the
/// File Manager's dispatch trap would not know its selector.
mod extended {
    use crate::sys;

    /// What `find` gives: on PowerPC the routine in InterfaceLib.
    #[cfg(target_arch = "powerpc")]
    pub(super) type Call = unsafe extern "C" fn(sys::XVolumeParamPtr) -> u32;
    #[cfg(not(target_arch = "powerpc"))]
    pub(super) type Call = ();

    /// PowerPC: the routine's address, looked up once in InterfaceLib (the
    /// Code Fragment Manager; 1 when it is not there, 0 before the lookup).
    #[cfg(target_arch = "powerpc")]
    #[inline]
    pub(super) fn find() -> Option<Call> {
        use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};
        static FOUND: AtomicUsize = AtomicUsize::new(0);
        let mut address = FOUND.load(Relaxed);
        if address == 0 {
            address = 1;
            let mut connection: sys::ConnectionID = core::ptr::null_mut();
            let mut entry: sys::Ptr = core::ptr::null_mut();
            let mut symbol: sys::Ptr = core::ptr::null_mut();
            let mut class: sys::SymClass = 0;
            let mut message = [0u8; 256];
            unsafe {
                // kPowerPCCFragArch, kReferenceCFrag (the library is loaded already).
                if sys::GetSharedLibrary(b"\x0CInterfaceLib".as_ptr(), u32::from_be_bytes(*b"pwpc"), 1,
                    &mut connection, &mut entry, message.as_mut_ptr()) == 0
                    && sys::FindSymbol(connection, b"\x11PBXGetVolInfoSync".as_ptr(), &mut symbol, &mut class) == 0
                    && !symbol.is_null()
                {
                    address = symbol as usize;
                }
            }
            FOUND.store(address, Relaxed);
        }
        if address == 1 {
            None
        } else {
            // A routine's address is its transition vector, as a function pointer is.
            Some(unsafe { core::mem::transmute::<usize, Call>(address) })
        }
    }

    /// 68k: Gestalt's `'fs  '` attribute says so (`gestaltFSSupports2TBVols`);
    /// no Gestalt (before System 6.0.4), no call.
    #[cfg(target_arch = "m68k")]
    #[inline]
    pub(super) fn find() -> Option<Call> {
        const GESTALT: u16 = 0xA1AD;
        const UNIMPLEMENTED: u16 = 0xA89F;
        /// Low-memory global `ROM85`: bit 15 set on the 64K ROM.
        const ROM85: *const u16 = 0x28E as *const u16;
        unsafe {
            if *ROM85 & 0x8000 != 0 {
                return None;
            }
            let gestalt = core::mem::transmute::<sys::ProcPtr, usize>(sys::GetOSTrapAddress(GESTALT));
            let unimplemented = core::mem::transmute::<sys::ProcPtr, usize>(sys::GetToolTrapAddress(UNIMPLEMENTED));
            if gestalt == unimplemented {
                return None;
            }
            let mut response: i32 = 0;
            if sys::Gestalt(u32::from_be_bytes(*b"fs  "), &mut response) == 0 && response & (1 << 5) != 0 {
                Some(())
            } else {
                None
            }
        }
    }

    /// The host (documentation and checks): no such call.
    #[cfg(not(any(target_arch = "powerpc", target_arch = "m68k")))]
    #[inline]
    pub(super) fn find() -> Option<Call> {
        None
    }

    #[cfg(target_arch = "powerpc")]
    #[inline]
    pub(super) unsafe fn call(routine: Call, pb: sys::XVolumeParamPtr) -> i16 {
        routine(pb) as i16
    }

    #[cfg(not(target_arch = "powerpc"))]
    #[inline]
    pub(super) unsafe fn call(_: Call, pb: sys::XVolumeParamPtr) -> i16 {
        sys::PBXGetVolInfoSync(pb)
    }
}

/// With std on classic Mac OS the query is made on the main thread, whichever
/// thread asks: the C library's `__mac_blue_call` runs a function there, at
/// once for the main thread itself, and for a preemptive thread (a
/// Multiprocessing Services task on Mac OS 8.6 and 9) at the main thread's
/// next wait, which is how that C library makes a thread's `std::fs` calls
/// (a task's own File Manager calls ended some of its test programs with an
/// access fault; `runtime/libc/mp.h` in clang-retro-mac-sdk). So the thread
/// waits until the main thread waits (an event loop, a join, a lock), as it
/// does for `std::fs` and `println!`.
#[cfg(all(feature = "std", not(target_os = "aux")))]
mod on_main {
    use super::{query_volume_here, OsResult, Pstr255, VolumeStats};
    use core::ffi::c_void;

    struct Request {
        ref_num: i16,
        name: Option<Pstr255>,
        answer: Option<OsResult<VolumeStats>>,
    }

    extern "C" fn run(request: *mut c_void) {
        let request = unsafe { &mut *(request as *mut Request) };
        request.answer = Some(query_volume_here(request.ref_num, request.name));
    }

    #[inline]
    pub(super) fn query(ref_num: i16, name: Option<Pstr255>) -> OsResult<VolumeStats> {
        let mut request = Request { ref_num, name, answer: None };
        unsafe { __mac_blue_call(run, &mut request as *mut Request as *mut c_void) };
        match request.answer {
            Some(answer) => answer,
            // The call always runs; without an answer, say so (paramErr).
            None => Err(super::OsError::check(-50).unwrap_err()),
        }
    }

    /// The C library's "run this on the main thread" (clang-retro-mac-sdk,
    /// `runtime/libc/mp.c`). This weak definition, which calls at once, is
    /// what a program gets with a C library whose threads are all
    /// cooperative (every 68k one, and a PowerPC one without preemptive
    /// threads): there any thread may make the call itself. The C library's
    /// own definition replaces it when it has one (as
    /// `main_thread::__mac_threads_running`).
    #[doc(hidden)]
    #[no_mangle]
    #[linkage = "weak"]
    pub unsafe extern "C" fn __mac_blue_call(function: extern "C" fn(*mut c_void), argument: *mut c_void) {
        function(argument)
    }
}

// ============================================================================
// Files themselves (without std): create, open, read, write, list, Standard
// File. With std, std::fs does all of it and this is not compiled.
// ============================================================================

#[cfg(not(feature = "std"))]
mod io;
#[cfg(not(feature = "std"))]
pub use io::*;

// ============================================================================
// Places on the disks, and the dialog for one (with and without std)
// ============================================================================

mod places;
mod save;
pub use places::{find_files, volumes, FileSpec, Folder};
pub use save::{ask_where_to_save, ask_which_to_open, SavePlace};
