//! Files: create, open, read, write, position, rename, delete, list, Finder
//! information and Standard File, for programs without std (with std,
//! `std::fs` does all of this and this module is not compiled).
//!
//! Everything here is the File Manager's flat interface: a file is named by
//! its name and a volume reference number (`vol`; 0 is the default volume,
//! the one the application was started from), as the Macintosh 128K's MFS
//! names it. So the same calls work on every Mac: on an MFS floppy under the
//! 64K ROM, and on HFS, where `vol` may also be a working directory (what
//! Standard File gives) and a name is looked for in that folder.
//!
//! ```rust,ignore
//! use mac_toolbox_core::files::{self, File, SeekFrom};
//! files::create(p!("Notes"), 0, *b"ttxt", *b"TEXT")?;
//! let mut file = File::open(p!("Notes"), 0)?;
//! file.write(b"hello\r")?;
//! file.seek(SeekFrom::Start(0))?;
//! let mut buf = [0u8; 16];
//! let n = file.read(&mut buf)?;             // 6: a short read at the end of the file
//! file.close()?;
//! for entry in files::entries(0) { /* entry.name, entry.info.file_type, entry.data_len */ }
//! ```

use crate::error::{OsError, OsResult};
use crate::main_thread::MainThreadOnly;
use crate::strings::{pstr, Pstr63};
use crate::sys;

/// A four-character code (`OSType`) from its bytes: `four(*b"TEXT")`.
#[inline]
pub const fn four(code: [u8; 4]) -> u32 {
    u32::from_be_bytes(code)
}

/// `eofErr`: a read reached the end of the file.
const EOF_ERR: i16 = -39;
/// `fnfErr`: no such file (and the end of a listing).
const FNF_ERR: i16 = -43;

/// Where [`File::seek`] counts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeekFrom {
    /// From the start of the file.
    Start(u32),
    /// From the end of the file (0 or negative).
    End(i32),
    /// From the current position.
    Current(i32),
}

/// An open fork of a file (`FSOpen`, `OpenRF`): the data fork or the
/// resource fork. Closed when dropped (`FSClose`; call [`File::close`] to
/// see its error). Main thread only.
#[derive(Debug)]
pub struct File {
    ref_num: i16,
    _main_only: MainThreadOnly,
}

impl File {
    /// Opens the data fork of the file `name` on volume `vol` (0: the
    /// default volume) for reading and writing (`FSOpen`; read only when
    /// the file or the disk is locked).
    #[inline]
    pub fn open(name: &pstr, vol: i16) -> OsResult<File> {
        crate::main_thread::assert_main("files::File::open");
        let mut ref_num = 0i16;
        OsError::check(unsafe { sys::FSOpen(name.as_ptr(), vol, &mut ref_num) })?;
        Ok(File { ref_num, _main_only: MainThreadOnly })
    }

    /// Opens the resource fork of the file as plain bytes (`OpenRF`).
    ///
    /// On an HFS volume the File Manager itself writes into bytes 16 to 127
    /// of a resource fork when the fork is closed (the part of a resource
    /// file's header kept for the system; seen in Snow: a copy of the
    /// file's directory entry at bytes 48 to 125). Bytes written there come
    /// back changed after a close; MFS leaves them alone. Keep plain data
    /// out of the first 128 bytes, or store it as resources with
    /// `resources::ResFile`.
    #[inline]
    pub fn open_resource_fork(name: &pstr, vol: i16) -> OsResult<File> {
        crate::main_thread::assert_main("files::File::open_resource_fork");
        let mut ref_num = 0i16;
        OsError::check(unsafe { sys::OpenRF(name.as_ptr(), vol, &mut ref_num) })?;
        Ok(File { ref_num, _main_only: MainThreadOnly })
    }

    /// The File Manager's reference number of the open fork.
    #[inline]
    pub fn ref_num(&self) -> i16 {
        self.ref_num
    }

    /// Reads up to `buf.len()` bytes at the current position and moves past
    /// them. Fewer at the end of the file (`eofErr` is not an error here),
    /// and 0 at the end.
    #[inline]
    pub fn read(&mut self, buf: &mut [u8]) -> OsResult<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let mut count = buf.len().min(i32::MAX as usize) as i32;
        let err = unsafe { sys::FSRead(self.ref_num, &mut count, buf.as_mut_ptr() as *mut _) };
        if err == 0 || err == EOF_ERR {
            Ok(count.max(0) as usize)
        } else {
            Err(OsError(err))
        }
    }

    /// Writes all of `buf` at the current position (the file grows as
    /// needed; `dskFulErr`, -34, when the disk is full) and moves past it.
    #[inline]
    pub fn write(&mut self, buf: &[u8]) -> OsResult<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let mut count = buf.len().min(i32::MAX as usize) as i32;
        OsError::check(unsafe { sys::FSWrite(self.ref_num, &mut count, buf.as_ptr() as *const _) })?;
        Ok(count.max(0) as usize)
    }

    /// Moves the position (`SetFPos`) and gives the new one.
    #[inline]
    pub fn seek(&mut self, from: SeekFrom) -> OsResult<u32> {
        // fsFromStart 1, fsFromLEOF 2, fsFromMark 3
        let (mode, offset) = match from {
            SeekFrom::Start(at) => (1, at as i32),
            SeekFrom::End(at) => (2, at),
            SeekFrom::Current(at) => (3, at),
        };
        OsError::check(unsafe { sys::SetFPos(self.ref_num, mode, offset) })?;
        self.position()
    }

    /// The current position (`GetFPos`).
    #[inline]
    pub fn position(&self) -> OsResult<u32> {
        let mut at = 0i32;
        OsError::check(unsafe { sys::GetFPos(self.ref_num, &mut at) })?;
        Ok(at as u32)
    }

    /// The length of the fork in bytes (`GetEOF`).
    #[inline]
    pub fn len(&self) -> OsResult<u32> {
        let mut eof = 0i32;
        OsError::check(unsafe { sys::GetEOF(self.ref_num, &mut eof) })?;
        Ok(eof as u32)
    }

    /// True when the fork is empty.
    #[inline]
    pub fn is_empty(&self) -> OsResult<bool> {
        Ok(self.len()? == 0)
    }

    /// Makes the fork `len` bytes long (`SetEOF`): shorter, or longer with
    /// whatever was on the disk.
    #[inline]
    pub fn set_len(&mut self, len: u32) -> OsResult<()> {
        OsError::check(unsafe { sys::SetEOF(self.ref_num, len as i32) })
    }

    /// Closes the fork (`FSClose`), with its error.
    #[inline]
    pub fn close(self) -> OsResult<()> {
        let this = core::mem::ManuallyDrop::new(self);
        OsError::check(unsafe { sys::FSClose(this.ref_num) })
    }
}

impl Drop for File {
    #[inline]
    fn drop(&mut self) {
        unsafe { sys::FSClose(self.ref_num) };
    }
}

/// Creates an empty file `name` on volume `vol` with the Finder's type and
/// creator (`Create`; `dupFNErr`, -48, when it exists).
#[inline]
pub fn create(name: &pstr, vol: i16, creator: [u8; 4], file_type: [u8; 4]) -> OsResult<()> {
    crate::main_thread::assert_main("files::create");
    OsError::check(unsafe { sys::Create(name.as_ptr(), vol, four(creator), four(file_type)) })
}

/// Deletes the file `name` (`FSDelete`; `fnfErr`, -43, when there is none,
/// `fBsyErr`, -47, while it is open).
#[inline]
pub fn delete(name: &pstr, vol: i16) -> OsResult<()> {
    crate::main_thread::assert_main("files::delete");
    OsError::check(unsafe { sys::FSDelete(name.as_ptr(), vol) })
}

/// Renames the file `old` to `new` on the same volume (`Rename`).
#[inline]
pub fn rename(old: &pstr, new: &pstr, vol: i16) -> OsResult<()> {
    crate::main_thread::assert_main("files::rename");
    OsError::check(unsafe { sys::Rename(old.as_ptr(), vol, new.as_ptr()) })
}

/// What the Finder knows of a file (`FInfo`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FileInfo {
    /// The file's type, such as `*b"TEXT"`.
    pub file_type: [u8; 4],
    /// Its creator, the application that owns it.
    pub creator: [u8; 4],
    /// The Finder's flags.
    pub flags: u16,
    /// Where its icon is in its window: (vertical, horizontal).
    pub location: (i16, i16),
    /// The folder of the Finder's window (MFS) it is shown in.
    pub folder: i16,
}

impl FileInfo {
    #[inline]
    fn from_sys(info: &sys::FInfo) -> FileInfo {
        let location = info.fdLocation;
        FileInfo {
            file_type: info.fdType.to_be_bytes(),
            creator: info.fdCreator.to_be_bytes(),
            flags: info.fdFlags,
            location: ((location >> 16) as i16, location as i16),
            folder: info.fdFldr as i16,
        }
    }

    #[inline]
    fn to_sys(self) -> sys::FInfo {
        sys::FInfo {
            fdType: four(self.file_type),
            fdCreator: four(self.creator),
            fdFlags: self.flags,
            fdLocation: ((self.location.0 as u16 as u32) << 16) | self.location.1 as u16 as u32,
            fdFldr: self.folder as u16,
        }
    }
}

/// The Finder information of the file `name` (`GetFInfo`).
#[inline]
pub fn file_info(name: &pstr, vol: i16) -> OsResult<FileInfo> {
    crate::main_thread::assert_main("files::file_info");
    let mut info = sys::FInfo::default();
    OsError::check(unsafe { sys::GetFInfo(name.as_ptr(), vol, &mut info) })?;
    Ok(FileInfo::from_sys(&info))
}

/// Sets the Finder information of the file `name` (`SetFInfo`): its type
/// and creator, flags and place. Read it with [`file_info`] first and
/// change what is to change.
#[inline]
pub fn set_file_info(name: &pstr, vol: i16, info: &FileInfo) -> OsResult<()> {
    crate::main_thread::assert_main("files::set_file_info");
    let mut raw = info.to_sys();
    OsError::check(unsafe { sys::SetFInfo(name.as_ptr(), vol, &mut raw) })
}

/// Writes what the File Manager still holds for volume `vol` to the disk
/// (`FlushVol`): the directory and the volume information. Call it after
/// writing, before the disk may be ejected or the Mac switched off.
#[inline]
pub fn flush_volume(vol: i16) -> OsResult<()> {
    crate::main_thread::assert_main("files::flush_volume");
    OsError::check(unsafe { sys::FlushVol(core::ptr::null(), vol) })
}

/// The reference number of the default volume (`GetVol`): what `vol` 0
/// means now (on HFS, possibly a working directory).
#[inline]
pub fn default_volume_ref() -> OsResult<i16> {
    crate::main_thread::assert_main("files::default_volume_ref");
    let mut vol = 0i16;
    OsError::check(unsafe { sys::GetVol(core::ptr::null_mut(), &mut vol) })?;
    Ok(vol)
}

/// One file of a listing ([`entries`]).
#[derive(Clone, Copy, Debug)]
pub struct DirEntry {
    /// The file's name.
    pub name: Pstr63,
    /// Its Finder information.
    pub info: FileInfo,
    /// The data fork's length in bytes.
    pub data_len: u32,
    /// The resource fork's length in bytes.
    pub rsrc_len: u32,
    /// Locked (bit 0 of the attributes).
    pub locked: bool,
}

/// The files of volume `vol` (0: the default volume), one at a time: on
/// MFS every file of the volume, on HFS the files (not folders) of the
/// folder that `vol` names, its root for a volume. Indexed `PBGetFInfo`,
/// which every File Manager has.
#[inline]
pub fn entries(vol: i16) -> Entries {
    crate::main_thread::assert_main("files::entries");
    Entries { vol, index: 1, done: false, _main_only: MainThreadOnly }
}

/// Iterator over the files of a volume; see [`entries`]. A file the File
/// Manager cannot describe ends the listing.
#[derive(Debug)]
pub struct Entries {
    vol: i16,
    index: i16,
    done: bool,
    _main_only: MainThreadOnly,
}

impl Iterator for Entries {
    type Item = DirEntry;

    fn next(&mut self) -> Option<DirEntry> {
        if self.done {
            return None;
        }
        let mut name = [0u8; 256];
        let mut pb = sys::ParamBlockRec::default();
        let err = unsafe {
            pb.fileParam.ioNamePtr = name.as_mut_ptr();
            pb.fileParam.ioVRefNum = self.vol;
            pb.fileParam.ioFVersNum = 0;
            pb.fileParam.ioFDirIndex = self.index;
            sys::PBGetFInfoSync(&mut pb)
        };
        if err != 0 {
            // fnfErr past the last file; any other error ends it too.
            let _ = FNF_ERR;
            self.done = true;
            return None;
        }
        self.index += 1;
        let f = unsafe { pb.fileParam };
        let mut short = Pstr63::new();
        let len = (name[0] as usize).min(63);
        short.set_from_bytes(&name[1..1 + len]);
        Some(DirEntry {
            name: short,
            info: FileInfo::from_sys(&f.ioFlFndrInfo),
            data_len: f.ioFlLgLen as u32,
            rsrc_len: f.ioFlRLgLen as u32,
            locked: f.ioFlAttrib & 1 != 0,
        })
    }
}

/// A file chosen in a Standard File dialog.
#[derive(Clone, Copy, Debug)]
pub struct Chosen {
    /// The file's name.
    pub name: Pstr63,
    /// The volume (or, on HFS, the working directory) to give the calls
    /// of this module with the name.
    pub vol: i16,
    /// The file's type (Open only; zero for Save).
    pub file_type: [u8; 4],
}

/// Where the Standard File dialogs open: their top left corner. Fits the
/// 512 by 342 screen of the compact Macs.
const SF_WHERE: u32 = (50 << 16) | 82;

/// The number of files Standard File may list: those of the volume it shows
/// first (`SFSaveDisk`, $214, the negated volume reference number it used
/// last; the default volume when that is 0 or gone). On HFS the root
/// folder's count, as `PBGetVInfo` gives it; a folder may hold more.
#[inline]
fn standard_file_count() -> usize {
    let mut pb = sys::ParamBlockRec::default();
    let mut count = |vol: i16| unsafe {
        pb.volumeParam.ioVRefNum = vol;
        pb.volumeParam.ioVolIndex = 0;
        if sys::PBGetVInfoSync(&mut pb) == 0 { Some(pb.volumeParam.ioVNmFls as usize) } else { None }
    };
    let last = unsafe { sys::LMGetSFSaveDisk() };
    (if last != 0 { count(-last) } else { None }).or_else(|| count(0)).unwrap_or(64)
}

/// `None` (as for Cancel) when there is no room for the dialog (see
/// `mem::has_room_for_standard_file`), or in the low-space state.
#[inline]
fn standard_file_room(save: bool) -> bool {
    crate::mem::has_room_for_standard_file(save, standard_file_count())
}

/// The Standard File "Open" dialog (`SFGetFile`; Standard File is in
/// every System, back to System 1): the files of the given types, every
/// file with no type. `None` when the user cancels, and when the heap has no
/// room for the dialog (`mem::has_room_for_standard_file`: the Standard File
/// package does not check its allocations, and with the heap full it ends
/// in a system error) or in the low-space state (`mem::low_space`).
#[inline]
pub fn ask_open(types: &[[u8; 4]]) -> Option<Chosen> {
    crate::main_thread::assert_main("files::ask_open");
    if !standard_file_room(false) {
        return None;
    }
    let mut list = [0u32; 4];
    let count = types.len().min(4);
    for (slot, code) in list.iter_mut().zip(types.iter()) {
        *slot = four(*code);
    }
    let mut reply = sys::SFReply::default();
    unsafe {
        sys::SFGetFile(
            SF_WHERE,
            core::ptr::null(),
            core::ptr::null_mut(),
            if count == 0 { -1 } else { count as i16 },
            list.as_mut_ptr(),
            core::ptr::null_mut(),
            &mut reply,
        )
    };
    chosen(&reply)
}

/// The Standard File "Save" dialog (`SFPutFile`) with a prompt and a
/// suggested name. `None` when the user cancels, and as for [`ask_open`]
/// when there is no room for the dialog. The file is not created:
/// [`create`] it with the name and `vol` given back (`dupFNErr` when it
/// exists and the user agreed to replace it).
#[inline]
pub fn ask_save(prompt: &pstr, name: &pstr) -> Option<Chosen> {
    crate::main_thread::assert_main("files::ask_save");
    if !standard_file_room(true) {
        return None;
    }
    let mut reply = sys::SFReply::default();
    unsafe { sys::SFPutFile(SF_WHERE, prompt.as_ptr(), name.as_ptr(), core::ptr::null_mut(), &mut reply) };
    chosen(&reply)
}

#[inline]
fn chosen(reply: &sys::SFReply) -> Option<Chosen> {
    if reply.good == 0 {
        return None;
    }
    let raw = reply.fName;
    let mut name = Pstr63::new();
    let len = (raw[0] as usize).min(63);
    name.set_from_bytes(&raw[1..1 + len]);
    Some(Chosen { name, vol: reply.vRefNum, file_type: reply.fType.to_be_bytes() })
}
