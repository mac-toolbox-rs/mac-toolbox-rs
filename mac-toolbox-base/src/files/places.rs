//! Folders and files by where they are, with and without std: the disks there
//! are, the System's own folders, a program with both of its forks, and a
//! place that the user chose (see [`ask_where_to_save`](super::ask_where_to_save)).
//! `std::fs` has no words for these. For System 7 and later; before it, the
//! calls that say so give an error or `None`.

use super::{volume_stats, VolumeStats};
use crate::error::{OsError, OsResult};
use crate::handle::RawHandle;
use crate::main_thread::assert_main;
use crate::strings::{pstr, Pstr63};
use crate::sys;
use core::ptr;

const NOT_FOUND: OsError = OsError(-43);
const EXISTS: OsError = OsError(-48);
/// `notAFileErr`.
const NOT_A_FILE: OsError = OsError(-1302);
/// `unimpErr`.
const NO_SUCH_CALL: OsError = OsError(-4);

const fn four(code: [u8; 4]) -> u32 {
    u32::from_be_bytes(code)
}

/// Whether Gestalt's answer to `selector` has this bit.
#[inline]
fn has(selector: [u8; 4], bit: u32) -> bool {
    crate::os::gestalt(selector).is_some_and(|has| has & (1 << bit) != 0)
}

/// Whether the File Manager has the calls for an `FSSpec` (System 7).
#[inline]
pub(super) fn check_system() -> OsResult<()> {
    if has(*b"fs  ", 1) { Ok(()) } else { Err(NO_SUCH_CALL) }
}

/// The disks that the Mac has now, in the order they came.
#[inline]
pub fn volumes() -> impl Iterator<Item = VolumeStats> {
    assert_main("files::volumes");
    (1..i16::MAX)
        .map_while(|index| {
            let mut block = sys::ParamBlockRec::default();
            block.volumeParam.ioVolIndex = index;
            // SAFETY: a cleared block, without a place for the name.
            let error = unsafe { sys::PBGetVInfoSync(&mut block) };
            if error == 0 { Some(unsafe { block.volumeParam.ioVRefNum }) } else { None }
        })
        .filter_map(|volume| volume_stats(volume).ok())
}

/// The end of the block for `PBCatSearch`, after the part that all have
/// (`CSParam`).
#[repr(C, packed(2))]
struct Search {
    header: [u8; 24],
    matches: *mut sys::FSSpec,
    most: i32,
    count: i32,
    bits: i32,
    first: *mut sys::CInfoPBRec,
    second: *mut sys::CInfoPBRec,
    time: i32,
    position: [u8; 16],
    buffer: *mut u8,
    buffer_size: i32,
}

/// Finds every file with this name on a disk, in whatever folder it is, and
/// without regard to capitals: a search of the disk's catalog
/// (`PBCatSearch`), which is far faster than to open every folder. `each`
/// gives `false` when it needs no more. Files in the Trash are found too.
///
/// An error when the disk cannot be searched so (`paramErr`, -50, for one of
/// another Mac), and before System 7.
#[inline]
pub fn find_files(volume: i16, name: &pstr, mut each: impl FnMut(FileSpec) -> bool) -> OsResult<()> {
    const FULL_NAME: i32 = 2;
    const ATTRIBUTES: i32 = 4;
    const FOLDER: i8 = 0x10;
    const NO_MORE: OsError = OsError(-39);
    assert_main("files::find_files");
    check_system()?;
    let mut found = [sys::FSSpec::default(); 8];
    let (mut first, mut second) = (sys::CInfoPBRec::default(), sys::CInfoPBRec::default());
    // A file: this bit is not set.
    second.hFileInfo.ioFlAttrib = FOLDER as _;
    first.hFileInfo.ioNamePtr = name.as_ptr().cast_mut();
    let mut block = sys::ParamBlockRec::default();
    const { assert!(size_of::<usize>() != 4 || size_of::<Search>() <= size_of::<sys::ParamBlockRec>()) };
    block.volumeParam.ioVRefNum = volume;
    let search = (&raw mut block).cast::<Search>();
    // SAFETY: the block has room for a `Search`, and all that it points to
    // stays where it is until the last call.
    unsafe {
        (*search).matches = found.as_mut_ptr();
        (*search).most = found.len() as i32;
        (*search).bits = FULL_NAME | ATTRIBUTES;
        (*search).first = &raw mut first;
        (*search).second = &raw mut second;
    }
    loop {
        // SAFETY: as above; the place in the catalog is that of the call before.
        let result = OsError::check(unsafe { sys::PBCatSearchSync(&mut block) });
        if !matches!(result, Ok(()) | Err(NO_MORE)) {
            return result;
        }
        let count = unsafe { (*search).count }.clamp(0, found.len() as i32) as usize;
        for spec in &found[..count] {
            if !each(FileSpec(*spec)) {
                return Ok(());
            }
        }
        if result.is_err() {
            return Ok(());
        }
    }
}

/// One of the System's folders on a disk, by its kind (`FindFolder`).
#[inline]
fn find_folder(volume: i16, kind: [u8; 4]) -> Option<Folder> {
    // gestaltFindFolderPresent
    if !has(*b"fold", 0) {
        return None;
    }
    let (mut found, mut folder) = (0, 0);
    // SAFETY: places for the results.
    let error = unsafe { sys::FindFolder(volume, four(kind), 0, &mut found, &mut folder) };
    if error == 0 { Some(Folder { volume: found, id: folder }) } else { None }
}

/// A folder on a disk (HFS). Plain data: it says where, and holds nothing open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Folder {
    volume: i16,
    id: i32,
}

impl Folder {
    #[cfg(all(feature = "std", target_arch = "powerpc"))]
    pub(crate) const fn at(volume: i16, id: i32) -> Folder {
        Folder { volume, id }
    }

    /// The folder that is the disk's window.
    pub const fn root(volume: i16) -> Folder {
        Folder { volume, id: 2 }
    }

    /// The System Folder that the Mac was started from. `None` before
    /// System 7.
    #[inline]
    pub fn system() -> Option<Folder> {
        assert_main("files::Folder::system");
        const STARTUP_DISK: i16 = -32768;
        find_folder(STARTUP_DISK, *b"macs")
    }

    /// The disk's folder for applications (Mac OS 8 and later). `None` when
    /// it has none.
    #[inline]
    pub fn applications(volume: i16) -> Option<Folder> {
        assert_main("files::Folder::applications");
        find_folder(volume, *b"apps").filter(|folder| folder.volume == volume)
    }

    /// The disk, for [`volume_stats`](super::volume_stats).
    pub const fn volume(&self) -> i16 {
        self.volume
    }

    /// The File Manager's number for it on its disk.
    pub const fn id(&self) -> i32 {
        self.id
    }

    /// Its own place, in the folder that it is in.
    #[inline]
    pub(super) fn spec(&self) -> Option<sys::FSSpec> {
        let mut spec = sys::FSSpec::default();
        // SAFETY: a place for the result; no name is the folder itself.
        let error = unsafe { sys::FSMakeFSSpec(self.volume, self.id, ptr::null(), &mut spec) };
        if error == 0 { Some(spec) } else { None }
    }

    /// Its name; that of [`root`](Self::root) is the disk's.
    #[inline]
    pub fn name(&self) -> OsResult<Pstr63> {
        assert_main("files::Folder::name");
        check_system()?;
        let mut name = [0; 256];
        // -1: about the folder itself.
        self.about(&mut name, self.id, -1)?;
        Ok(name_of(&name))
    }

    /// The place of a file in this folder, which need not be there.
    #[inline]
    pub fn file(&self, name: &pstr) -> OsResult<FileSpec> {
        assert_main("files::Folder::file");
        check_system()?;
        let mut spec = sys::FSSpec::default();
        // SAFETY: a Pascal string and a place for the result.
        match OsError::check(unsafe { sys::FSMakeFSSpec(self.volume, self.id, name.as_ptr(), &mut spec) }) {
            Ok(()) | Err(NOT_FOUND) => Ok(FileSpec(spec)),
            Err(error) => Err(error),
        }
    }

    /// The folder with this name in this one, made if it is not there.
    /// `dupFNErr` (-48) when a file has the name.
    #[inline]
    pub fn create_folder(&self, name: &pstr) -> OsResult<Folder> {
        let mut place = self.file(name)?;
        let mut id = 0;
        // SAFETY: a place in this folder, and one for the result.
        match OsError::check(unsafe { sys::FSpDirCreate(&mut place.0, 0, &mut id) }) {
            Ok(()) => Ok(Folder { volume: self.volume, id }),
            Err(EXISTS) => {
                let mut name = [0; 256];
                name[..64].copy_from_slice(&place.0.name);
                Ok(Folder { volume: self.volume, id: self.about(&mut name, self.id, 0)? })
            }
            Err(error) => Err(error),
        }
    }

    /// The number of the folder that is asked for (`PBGetCatInfo`).
    #[inline]
    fn about(&self, name: &mut [u8; 256], id: i32, index: i16) -> OsResult<i32> {
        const FOLDER: u8 = 0x10;
        let mut block = sys::CInfoPBRec::default();
        // SAFETY: both kinds of the block have these at the same places, and
        // `name` has room for the longest name.
        unsafe {
            block.dirInfo.ioVRefNum = self.volume;
            block.dirInfo.ioDrDirID = id;
            block.dirInfo.ioFDirIndex = index;
            block.dirInfo.ioNamePtr = name.as_mut_ptr();
            OsError::check(sys::PBGetCatInfoSync(&mut block))?;
            if block.dirInfo.ioFlAttrib as u8 & FOLDER != 0 { Ok(block.dirInfo.ioDrDirID) } else { Err(EXISTS) }
        }
    }
}

#[inline]
fn name_of(raw: &[u8]) -> Pstr63 {
    let mut name = Pstr63::new();
    name.set_from_bytes(&raw[1..1 + (raw[0] as usize).min(63)]);
    name
}

/// An open fork, closed when it is dropped.
struct Fork(i16);

impl Drop for Fork {
    fn drop(&mut self) {
        // SAFETY: opened here.
        unsafe { sys::FSClose(self.0) };
    }
}

const READ: i8 = 1;
const READ_WRITE: i8 = 3;

impl Fork {
    #[inline]
    fn open(spec: &FileSpec, resources: bool, access: i8) -> OsResult<Self> {
        let (mut spec, mut number) = (spec.0, 0);
        // SAFETY: a file's place, and one for the result.
        OsError::check(unsafe {
            if resources {
                sys::FSpOpenRF(&mut spec, access as _, &mut number)
            } else {
                sys::FSpOpenDF(&mut spec, access as _, &mut number)
            }
        })?;
        Ok(Self(number))
    }

    #[inline]
    fn read(&self, buffer: &mut [u8]) -> OsResult<usize> {
        const END: i16 = -39;
        let mut count = buffer.len() as i32;
        // SAFETY: as many bytes as the buffer has.
        match unsafe { sys::FSRead(self.0, &mut count, buffer.as_mut_ptr().cast()) } {
            0 | END => Ok(count.max(0) as usize),
            error => Err(OsError(error)),
        }
    }

    #[inline]
    fn write(&self, bytes: &[u8]) -> OsResult<()> {
        let mut count = bytes.len() as i32;
        // SAFETY: as many bytes as there are.
        OsError::check(unsafe { sys::FSWrite(self.0, &mut count, bytes.as_ptr().cast()) })
    }
}

/// The place of a file: its disk, its folder and its name (`FSSpec`). The file
/// need not be there. System 7 and later.
#[derive(Clone, Copy)]
pub struct FileSpec(pub(super) sys::FSSpec);

impl core::fmt::Debug for FileSpec {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "FileSpec({} in {:?})", self.name(), self.folder())
    }
}

impl FileSpec {
    /// One that the system gave.
    #[inline]
    pub(crate) const fn from_sys(spec: sys::FSSpec) -> Self {
        FileSpec(spec)
    }

    /// The file that this program was opened from. `None` without the Process
    /// Manager.
    #[inline]
    pub fn of_this_program() -> Option<FileSpec> {
        assert_main("files::FileSpec::of_this_program");
        // gestaltLaunchControl
        if !has(*b"os  ", 3) {
            return None;
        }
        let mut spec = sys::FSSpec::default();
        let mut process = sys::ProcessSerialNumber::default();
        let mut info = sys::ProcessInfoRec::default();
        info.processInfoLength = size_of::<sys::ProcessInfoRec>() as u32;
        info.processAppSpec = &mut spec;
        // SAFETY: places for the results.
        let found = unsafe {
            sys::GetCurrentProcess(&mut process) == 0 && sys::GetProcessInformation(&mut process, &mut info) == 0
        };
        if found { Some(FileSpec(spec)) } else { None }
    }

    #[inline]
    pub fn name(&self) -> Pstr63 {
        name_of(&self.0.name)
    }

    pub const fn folder(&self) -> Folder {
        Folder { volume: self.0.vRefNum, id: self.0.parID }
    }

    #[inline]
    fn info(&self) -> OsResult<sys::FInfo> {
        assert_main("files::FileSpec");
        check_system()?;
        let (mut spec, mut info) = (self.0, sys::FInfo::default());
        // SAFETY: a file's place, and one for the result.
        OsError::check(unsafe { sys::FSpGetFInfo(&mut spec, &mut info) })?;
        Ok(info)
    }

    /// Whether there is a file with this name; a folder is none.
    #[inline]
    pub fn exists(&self) -> bool {
        self.info().is_ok()
    }

    /// Its type and its creator.
    #[inline]
    pub fn kind(&self) -> OsResult<([u8; 4], [u8; 4])> {
        self.info().map(|info| (info.fdType.to_be_bytes(), info.fdCreator.to_be_bytes()))
    }

    /// Whether a folder has this name.
    #[inline]
    fn is_folder(&self) -> bool {
        let mut name = [0; 256];
        name[..64].copy_from_slice(&self.0.name);
        self.folder().about(&mut name, self.0.parID, 0).is_ok()
    }

    /// Its whole path, as AppleScript and the Finder write it
    /// ("Macintosh HD:Folder:File"), in the end of `buffer`. `bdNamErr` (-37)
    /// when that is too small.
    #[inline]
    pub fn path<'a>(&self, buffer: &'a mut [u8]) -> OsResult<&'a [u8]> {
        const ROOTS_PARENT: i32 = 1;
        assert_main("files::FileSpec::path");
        check_system()?;
        let mut start = buffer.len();
        let mut put = |name: &[u8], colon: bool| {
            start = start.checked_sub(name.len() + colon as usize).ok_or(OsError(-37))?;
            buffer[start..start + name.len()].copy_from_slice(name);
            if colon {
                buffer[start + name.len()] = b':';
            }
            Ok(())
        };
        put(self.name().as_bytes(), false)?;
        let mut folder = self.0.parID;
        while folder != ROOTS_PARENT {
            let mut name = [0; 256];
            let mut block = sys::CInfoPBRec::default();
            // SAFETY: a block about the folder itself, and room for its name.
            unsafe {
                block.dirInfo.ioVRefNum = self.0.vRefNum;
                block.dirInfo.ioDrDirID = folder;
                block.dirInfo.ioFDirIndex = -1;
                block.dirInfo.ioNamePtr = name.as_mut_ptr();
                OsError::check(sys::PBGetCatInfoSync(&mut block))?;
                folder = block.dirInfo.ioDrParID;
            }
            put(name_of(&name).as_bytes(), true)?;
        }
        Ok(&buffer[start..])
    }

    /// Deletes the file. That there is none is no error; a folder with the
    /// name stays, and is one (`notAFileErr`, -1302).
    #[inline]
    pub fn delete(&self) -> OsResult<()> {
        assert_main("files::FileSpec::delete");
        check_system()?;
        // The File Manager would delete an empty one.
        if self.is_folder() {
            return Err(NOT_A_FILE);
        }
        let mut spec = self.0;
        // SAFETY: a file's place.
        match OsError::check(unsafe { sys::FSpDelete(&mut spec) }) {
            Err(NOT_FOUND) => Ok(()),
            result => result,
        }
    }

    /// Reads the start of the data fork, and gives how much there was.
    #[inline]
    pub fn read(&self, buffer: &mut [u8]) -> OsResult<usize> {
        assert_main("files::FileSpec::read");
        check_system()?;
        Fork::open(self, false, READ)?.read(buffer)
    }

    /// Writes a text file that SimpleText opens, in place of what is there;
    /// `styles` is the text's `styl` (TextEdit's
    /// `style_scrap`; `None` for plain
    /// text). A file that is there is replaced once the new one is complete:
    /// when the disk is full, the old one stays.
    #[inline]
    pub fn write_text(&self, text: &[u8], styles: Option<&[u8]>) -> OsResult<()> {
        self.replace(*b"TEXT", *b"ttxt", |new| {
            Fork::open(new, false, READ_WRITE)?.write(text)?;
            styles.map_or(Ok(()), |styles| new.add_styles(styles))
        })
    }

    /// Copies the file with both of its forks, its type and its creator, in
    /// place of what is there, as [`write_text`](Self::write_text) does.
    /// `each` is called after each part with the number of bytes copied so
    /// far, to show it or to let threads run.
    #[inline]
    pub fn copy_to(&self, to: &FileSpec, each: &mut dyn FnMut(u32)) -> OsResult<()> {
        const PART: usize = 32 * 1024;
        /// The Finder has seen the file: not this new one.
        const SEEN: u16 = 0x0100;
        let mut info = self.info()?;
        let mut buffer = RawHandle::try_new_clear(PART).map_err(|_| OsError(-108))?;
        to.replace(info.fdType.to_be_bytes(), info.fdCreator.to_be_bytes(), |new| {
            let mut copied = 0;
            for resources in [false, true] {
                let (source, target) = (Fork::open(self, resources, READ)?, Fork::open(new, resources, READ_WRITE)?);
                loop {
                    let count = buffer.with_bytes_mut(|buffer| {
                        let count = source.read(buffer)?;
                        target.write(&buffer[..count]).map(|()| count)
                    })?;
                    if count == 0 {
                        break;
                    }
                    copied += count as u32;
                    each(copied);
                }
            }
            info.fdFlags &= !SEEN;
            info.fdLocation = Default::default();
            let mut spec = new.0;
            // SAFETY: a file's place and what it gets.
            OsError::check(unsafe { sys::FSpSetFInfo(&mut spec, &mut info) })
        })
    }

    /// Has `fill` make a new file beside this one, which then takes its place.
    /// When the old one is gone and the new one cannot get its name, the new
    /// one stays under the name it has: it is the only one then.
    #[inline]
    fn replace(&self, kind: [u8; 4], creator: [u8; 4], fill: impl FnOnce(&FileSpec) -> OsResult<()>) -> OsResult<()> {
        assert_main("files::FileSpec");
        check_system()?;
        if self.is_folder() {
            return Err(NOT_A_FILE);
        }
        let new = self.unused_name()?;
        let mut spec = new.0;
        // SAFETY: the places of files.
        let result = OsError::check(unsafe { sys::FSpCreate(&mut spec, four(creator), four(kind), 0) })
            .and_then(|()| fill(&new))
            .and_then(|()| self.delete());
        let result = match result {
            // SAFETY: as above, and a Pascal string.
            Ok(()) => OsError::check(unsafe { sys::FSpRename(&mut spec, self.0.name.as_ptr()) }),
            Err(error) => {
                // Not half a file.
                let _ = new.delete();
                Err(error)
            }
        };
        // SAFETY: a disk's number.
        unsafe { sys::FlushVol(ptr::null(), self.0.vRefNum) };
        result
    }

    /// A place in the same folder where there is nothing.
    #[inline]
    fn unused_name(&self) -> OsResult<FileSpec> {
        for number in b'0'..=b'9' {
            let mut name = Pstr63::new();
            let own = self.name();
            name.set_from_bytes(&own.as_bytes()[..own.len().min(26)]);
            let mut raw = [0; 32];
            raw[..name.len()].copy_from_slice(name.as_bytes());
            raw[name.len()..name.len() + 5].copy_from_slice(&[b' ', b'n', b'e', b'w', number]);
            let len = name.len() + 5;
            name.set_from_bytes(&raw[..len]);
            let mut spec = sys::FSSpec::default();
            // SAFETY: a Pascal string and a place for the result.
            match OsError::check(unsafe { sys::FSMakeFSSpec(self.0.vRefNum, self.0.parID, name.as_ptr(), &mut spec) }) {
                Ok(()) => {}
                Err(NOT_FOUND) => return Ok(FileSpec(spec)),
                Err(error) => return Err(error),
            }
        }
        Err(EXISTS)
    }

    /// Adds the resource `styl` 128.
    #[inline]
    fn add_styles(&self, styles: &[u8]) -> OsResult<()> {
        let handle = RawHandle::try_from_bytes(styles).map_err(|_| OsError(-108))?;
        let mut spec = self.0;
        // SAFETY: a file's place; the handle goes to the file, or is dropped.
        // The current resource file is the one before again.
        unsafe {
            let current = sys::CurResFile();
            sys::FSpCreateResFile(&mut spec, four(*b"ttxt"), four(*b"TEXT"), 0);
            let file = sys::FSpOpenResFile(&mut spec, READ_WRITE as _);
            if file == -1 {
                return Err(OsError(sys::ResError()));
            }
            let raw = handle.into_raw();
            sys::AddResource(raw, four(*b"styl"), 128, b"\0".as_ptr());
            let added = OsError::check(sys::ResError());
            if added.is_err() {
                sys::DisposeHandle(raw);
            }
            // Writes the resource and disposes of its handle.
            sys::CloseResFile(file);
            let closed = OsError::check(sys::ResError());
            sys::UseResFile(current);
            added.and(closed)
        }
    }
}
