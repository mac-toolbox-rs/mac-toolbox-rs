//! Files, asynchronously: the File Manager's flat calls (a name or a path,
//! and the default volume), which MFS on the 64K ROM has and HFS takes too,
//! made with `PB...Async` and a completion routine.
//!
//! Nothing borrowed reaches the File Manager: a name is copied into the
//! operation's own buffer, the copy forms (`read_at`, `write_at`, ...) copy
//! through the operation's buffer, and the owned forms (`read_owned`,
//! `write_owned`) hand the buffer itself to the operation until the call has
//! completed. So a future dropped in flight leaves the File Manager working
//! on memory that is still the operation's.
//!
//! What dropping a future in flight does (the File Manager cannot cancel a
//! call):
//!
//! | Call | Dropped in flight |
//! |---|---|
//! | a write | still happens; its buffer is freed after it |
//! | a read | completes into the operation's buffer, which is then freed |
//! | `File::open` and the like | if it opens the file, the file is closed in the background |
//! | a `File` | closed in the background (its error is lost: `close().await` reports it) |
//!
//! Paths ([`AsMacPath`]): a file name (in the default folder: the
//! application's, or std's current folder), a Mac path (`Volume:Folder:Name`,
//! `:Folder:Name`), a Pascal string, or with std a `Path`.

use core::future::poll_fn;
use core::task::{Context, Poll};

use super::cell::MainCell;
use super::coop;
use super::io::{Error, ErrorKind, IoBuf, IoBufMut, Result};
use super::op::{After, Convention, Kind, OpBox};
use crate::strings::{pstr, Pstr63};
use crate::sys;

/// `eofErr`: a read reached the end of the file.
const EOF_ERR: i16 = -39;
/// `dupFNErr`: the file exists.
const DUP_FN_ERR: i16 = -48;
/// `fnfErr`.
const FNF_ERR: i16 = -43;
/// `fsFromStart`.
const FROM_START: i16 = 1;
/// The largest transfer of one call of the copy forms.
const MAX_CHUNK: usize = 32 * 1024;

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------

/// Something that names a file to the File Manager: its bytes in Mac OS
/// Roman, at most 255.
pub trait AsMacPath {
    /// Writes the name's bytes (without a length byte) into `out` (255
    /// bytes); gives how many, or an error for a name that does not fit or
    /// cannot be written in Mac OS Roman.
    fn write_mac_path(&self, out: &mut [u8; 255]) -> Result<usize>;
}

impl AsMacPath for &str {
    fn write_mac_path(&self, out: &mut [u8; 255]) -> Result<usize> {
        let mut n = 0;
        for c in self.chars() {
            let b = to_macroman(c).ok_or(Error::new(ErrorKind::InvalidInput))?;
            if n == 255 {
                return Err(Error::new(ErrorKind::InvalidInput));
            }
            out[n] = b;
            n += 1;
        }
        Ok(n)
    }
}

#[cfg(feature = "utf8")]
fn to_macroman(c: char) -> Option<u8> {
    crate::encoding::char_to_macroman(c)
}

#[cfg(not(feature = "utf8"))]
fn to_macroman(c: char) -> Option<u8> {
    if c.is_ascii() {
        Some(c as u8)
    } else {
        None
    }
}

impl AsMacPath for &pstr {
    fn write_mac_path(&self, out: &mut [u8; 255]) -> Result<usize> {
        let b = self.as_bytes();
        out[..b.len()].copy_from_slice(b);
        Ok(b.len())
    }
}

impl<const N: usize> AsMacPath for &[u8; N] {
    fn write_mac_path(&self, out: &mut [u8; 255]) -> Result<usize> {
        if N > 255 {
            return Err(Error::new(ErrorKind::InvalidInput));
        }
        out[..N].copy_from_slice(&self[..]);
        Ok(N)
    }
}

/// With std, a `Path` as the C library reads one: `/Volume/Folder/Name`
/// names a volume, `Folder/Name` and `Name` start at the current folder (the
/// File Manager's default directory), and a path with a `:` and no `/` is a
/// Mac path.
#[cfg(feature = "std")]
impl AsMacPath for &std::path::Path {
    fn write_mac_path(&self, out: &mut [u8; 255]) -> Result<usize> {
        fn push(out: &mut [u8; 255], n: &mut usize, b: u8) -> Result<()> {
            if *n == 255 {
                return Err(Error::new(ErrorKind::InvalidInput));
            }
            out[*n] = b;
            *n += 1;
            Ok(())
        }
        let s = self.to_str().ok_or(Error::new(ErrorKind::InvalidInput))?;
        if !s.contains('/') {
            return (&s).write_mac_path(out);
        }
        let mut n = 0;
        // "/Volume/a/b" is "Volume:a:b"; "a/b" is ":a:b" (from the
        // current folder); ".." is one more colon.
        let absolute = s.starts_with('/');
        let mut first = true;
        for part in s.split('/').filter(|p| !p.is_empty() && *p != ".") {
            if !(absolute && first) {
                push(out, &mut n, b':')?;
            }
            first = false;
            if part == ".." {
                continue;
            }
            for c in part.chars() {
                let b = to_macroman(c).ok_or(Error::new(ErrorKind::InvalidInput))?;
                push(out, &mut n, b)?;
            }
        }
        if absolute && !s[1..].contains('/') {
            // "/Volume" alone: the volume's root.
            push(out, &mut n, b':')?;
        }
        Ok(n)
    }
}

#[cfg(feature = "std")]
impl AsMacPath for &std::path::PathBuf {
    fn write_mac_path(&self, out: &mut [u8; 255]) -> Result<usize> {
        self.as_path().write_mac_path(out)
    }
}

#[cfg(feature = "std")]
impl AsMacPath for &std::string::String {
    fn write_mac_path(&self, out: &mut [u8; 255]) -> Result<usize> {
        self.as_str().write_mac_path(out)
    }
}

/// Where a path is written before its operation's buffer is made: a static,
/// not the stack (a 255-byte local in every file call's poll was the largest
/// frame of the poll path: on a 68k without an allocator the tasks and their
/// polls share an 8 KB stack).
static PATH: MainCell<[u8; 255]> = MainCell::new([0; 255]);

/// `path`'s bytes as a Pascal string at the start of `buf` (256 bytes or
/// more); its length.
fn put_path(path: &impl AsMacPath, buf: &mut [u8]) -> Result<usize> {
    PATH.with(|name| {
        let n = path.write_mac_path(name)?;
        buf[0] = n as u8;
        buf[1..1 + n].copy_from_slice(&name[..n]);
        Ok(n)
    })
}

/// An operation whose buffer starts with the Pascal string of `path`
/// (`extra` bytes more after it), with `ioNamePtr` and `ioVRefNum` 0 set.
fn named(path: &impl AsMacPath, extra: usize) -> Result<OpBox> {
    let (n, mut op) = PATH.with(|name| {
        let n = path.write_mac_path(name)?;
        let room = if n < 64 { 64 } else { 256 };
        let mut op = OpBox::new(Kind::File, room + extra)?;
        let buf = op.buf();
        buf[0] = n as u8;
        buf[1..1 + n].copy_from_slice(&name[..n]);
        Ok::<_, Error>((n, op))
    })?;
    let _ = n;
    let p = op.buf_ptr();
    // SAFETY: the operation's own parameter block, not in flight; the name
    // is in its own buffer.
    unsafe {
        (*op.io()).fileParam.ioNamePtr = p as sys::StringPtr;
        (*op.io()).fileParam.ioVRefNum = 0;
    }
    Ok(op)
}

/// Makes the call and waits for its completion routine; gives `ioResult`.
/// A call that completed inside its trap takes a unit of the cooperative
/// budget (see `coop`).
async fn call(op: &mut OpBox, trap: unsafe fn(sys::ParmBlkPtr) -> sys::OSErr) -> i16 {
    // SAFETY: the parameter block is filled in by the caller and names only
    // the operation's own buffer (or what it keeps).
    unsafe { op.start(Convention::Register, |pb| trap(pb as sys::ParmBlkPtr)) };
    let r = poll_fn(|cx| op.poll_done(cx)).await;
    if op.was_inline() {
        yield_if_spent().await;
    }
    r
}

/// Pending once (waking itself) when the cooperative budget is spent.
pub(crate) async fn yield_if_spent() {
    if coop::consume() {
        return;
    }
    let mut yielded = false;
    poll_fn(|cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
    .await
}

// ---------------------------------------------------------------------------
// Whole-file calls
// ---------------------------------------------------------------------------

/// Creates an empty file with this creator and type (`PBCreate`, then
/// `PBGetFInfo` and `PBSetFInfo`). `AlreadyExists` when there is one.
pub async fn create(path: impl AsMacPath, creator: [u8; 4], file_type: [u8; 4]) -> Result<()> {
    let mut op = named(&path, 0)?;
    Error::check(call(&mut op, sys::PBCreateAsync).await)?;
    set_type(&mut op, creator, file_type).await
}

async fn set_type(op: &mut OpBox, creator: [u8; 4], file_type: [u8; 4]) -> Result<()> {
    // SAFETY: the call has ended; the block is ours again.
    unsafe { (*op.io()).fileParam.ioFDirIndex = 0 };
    Error::check(call(op, sys::PBGetFInfoAsync).await)?;
    // SAFETY: as above.
    unsafe {
        let p = &mut (*op.io()).fileParam;
        p.ioFlFndrInfo.fdType = u32::from_be_bytes(file_type);
        p.ioFlFndrInfo.fdCreator = u32::from_be_bytes(creator);
    }
    Error::check(call(op, sys::PBSetFInfoAsync).await)
}

/// Deletes a file (`PBDelete`).
pub async fn remove_file(path: impl AsMacPath) -> Result<()> {
    let mut op = named(&path, 0)?;
    Error::check(call(&mut op, sys::PBDeleteAsync).await)
}

/// Deletes an empty folder (`PBDelete`, as for a file: HFS deletes a
/// folder by name when it is empty).
pub async fn remove_dir(path: impl AsMacPath) -> Result<()> {
    remove_file(path).await
}

/// Makes a folder (`PBDirCreate`): HFS only (`Unsupported` on the 64K ROM
/// and on MFS volumes). Gives the new folder's directory ID.
pub async fn create_dir(path: impl AsMacPath) -> Result<i32> {
    if !crate::compat::has_hfs() {
        return Err(Error::new(ErrorKind::Unsupported));
    }
    let mut op = named(&path, 0)?;
    // SAFETY: the operation's own block (big enough for an HFS block): the
    // name set by `named`, the default volume and directory.
    unsafe { (*op.hio()).fileParam.ioDirID = 0 };
    let r = call(&mut op, dir_create).await;
    Error::check(r)?;
    // SAFETY: the call has ended; the new folder's ID comes back in ioDirID.
    Ok(unsafe { (*op.hio()).fileParam.ioDirID })
}

/// `PBDirCreateAsync` on an operation's block.
/// SAFETY (caller): as for any call: an HFS block filled in for it.
unsafe fn dir_create(pb: sys::ParmBlkPtr) -> sys::OSErr {
    // SAFETY: (caller).
    unsafe { sys::PBDirCreateAsync(pb as sys::HParmBlkPtr) }
}

/// `PBGetCatInfoAsync` on an operation's block.
/// SAFETY (caller): as for any call: a catalog block filled in for it.
unsafe fn get_cat_info(pb: sys::ParmBlkPtr) -> sys::OSErr {
    // SAFETY: (caller).
    unsafe { sys::PBGetCatInfoAsync(pb as sys::CInfoPBPtr) }
}

/// Renames a file in its folder (`PBRename`). `to` is a path like `from`
/// and names the same folder: `rename("Disk:Notes:a", "Disk:Notes:b")`.
/// A bare name is in the default directory, as everywhere in this module,
/// so `rename("Disk:Notes:a", "b")` asks to move the file there, which
/// `PBRename` cannot do: HFS refuses it with `bdNamErr` (-37, InvalidInput;
/// measured on Mac OS 9). MFS has one folder per volume.
pub async fn rename(from: impl AsMacPath, to: impl AsMacPath) -> Result<()> {
    let mut op = named(&from, 256)?;
    let at = op.buf_len() - 256;
    put_path(&to, &mut op.buf()[at..])?;
    let p = op.buf_ptr();
    // SAFETY: ioMisc (the new name) points into the operation's own buffer.
    unsafe { (*op.io()).ioParam.ioMisc = p.add(at) as sys::IOMiscType };
    Error::check(call(&mut op, sys::PBRenameAsync).await)
}

/// What [`metadata`] gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metadata {
    pub file_type: [u8; 4],
    pub creator: [u8; 4],
    /// The data fork's length.
    pub len: u32,
    /// The resource fork's length.
    pub rsrc_len: u32,
    /// Seconds since 1904 (local time), as the File Manager keeps them.
    pub created: u32,
    pub modified: u32,
    /// Finder flags.
    pub flags: u16,
    /// A folder (an entry of [`read_dir`] on HFS; never for [`metadata`],
    /// which names files).
    pub is_dir: bool,
}

fn metadata_of(p: &sys::FileParam) -> Metadata {
    Metadata {
        is_dir: false,
        file_type: p.ioFlFndrInfo.fdType.to_be_bytes(),
        creator: p.ioFlFndrInfo.fdCreator.to_be_bytes(),
        len: p.ioFlLgLen as u32,
        rsrc_len: p.ioFlRLgLen as u32,
        created: p.ioFlCrDat,
        modified: p.ioFlMdDat,
        flags: p.ioFlFndrInfo.fdFlags,
    }
}

/// A file's type, creator, lengths and dates (`PBGetFInfo`).
pub async fn metadata(path: impl AsMacPath) -> Result<Metadata> {
    let mut op = named(&path, 0)?;
    Error::check(call(&mut op, sys::PBGetFInfoAsync).await)?;
    // SAFETY: the call has ended.
    Ok(metadata_of(unsafe { &(*op.io()).fileParam }))
}

/// Writes `data` as the whole file: creates it (type `TEXT`, creator
/// `ttxt`) if it is not there, else replaces its data fork.
pub async fn write(path: impl AsMacPath, data: impl AsRef<[u8]>) -> Result<()> {
    let mut f = File::create(path).await?;
    f.write_all_at(0, data.as_ref()).await?;
    f.close().await
}

/// Writes out the default volume's buffers (`PBFlushVol`), or the named
/// volume's (`"Name:"`).
pub async fn flush_volume(volume: impl AsMacPath) -> Result<()> {
    let mut op = named(&volume, 0)?;
    // SAFETY: the call has not started.
    unsafe {
        if *op.buf_ptr() == 0 {
            (*op.io()).ioParam.ioNamePtr = core::ptr::null_mut();
        }
    }
    Error::check(call(&mut op, sys::PBFlushVolAsync).await)
}

/// The reference number of a volume by name (`"Name:"`; `""` for the default
/// volume: 0).
pub async fn volume_ref(volume: impl AsMacPath) -> Result<i16> {
    let mut op = named(&volume, 0)?;
    // SAFETY: the operation's own block.
    unsafe {
        if *op.buf_ptr() == 0 {
            return Ok(0);
        }
        (*op.io()).volumeParam.ioVolIndex = -1;
    }
    Error::check(call(&mut op, sys::PBGetVInfoAsync).await)?;
    // SAFETY: the call has ended.
    Ok(unsafe { (*op.io()).volumeParam.ioVRefNum })
}

// ---------------------------------------------------------------------------
// Listing
// ---------------------------------------------------------------------------

/// One entry of a [`read_dir`]: a file, or on HFS a folder.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    name: Pstr63,
    meta: Metadata,
}

impl Entry {
    /// The entry's name (in its folder).
    pub fn name(&self) -> &pstr {
        &self.name
    }
    pub fn metadata(&self) -> Metadata {
        self.meta
    }
    /// A folder (HFS).
    pub fn is_dir(&self) -> bool {
        self.meta.is_dir
    }
}

enum Where {
    /// Not looked up yet.
    Path,
    /// HFS: the folder's volume and directory ID (indexed `PBGetCatInfo`).
    Hfs { vol: i16, dir: i32 },
    /// MFS (the 64K ROM, or an MFS volume): the volume's files (indexed
    /// `PBGetFInfo`).
    Flat { vol: i16 },
    Done,
}

/// The entries of a folder, by index: on HFS its files and folders
/// (indexed `PBGetCatInfo`), on MFS (one folder per volume) the volume's
/// files (indexed `PBGetFInfo`).
pub struct ReadDir {
    /// The path as a Pascal string.
    path: [u8; 256],
    at: Where,
    index: i16,
}

/// Lists a folder: `""` for the default folder, `"Name:"` for a volume's
/// root (MFS: the volume), `"Name:Folder:"`, `":Folder:"` for a folder of
/// the default folder. A path that names a file gives `NotADirectory`, and
/// a folder path on an MFS volume `NotFound`.
pub fn read_dir(folder: impl AsMacPath) -> ReadDir {
    let mut path = [0u8; 256];
    let at = match put_path(&folder, &mut path) {
        Ok(_) => Where::Path,
        Err(_) => Where::Done,
    };
    let index = if matches!(at, Where::Done) { -1 } else { 1 };
    ReadDir { path, at, index }
}

impl ReadDir {
    /// The next entry, or `None` after the last.
    pub async fn next(&mut self) -> Option<Result<Entry>> {
        if matches!(self.at, Where::Done) {
            if self.index == -1 {
                self.index = 0;
                return Some(Err(Error::new(ErrorKind::InvalidInput)));
            }
            return None;
        }
        if matches!(self.at, Where::Path) {
            match self.find().await {
                Ok(at) => self.at = at,
                Err(e) => {
                    self.at = Where::Done;
                    return Some(Err(e));
                }
            }
        }
        let r = match self.at {
            Where::Hfs { vol, dir } => self.entry_hfs(vol, dir).await,
            Where::Flat { vol } => self.entry_flat(vol).await,
            _ => None,
        };
        if !matches!(r, Some(Ok(_))) {
            self.at = Where::Done;
        }
        r
    }

    /// The path's bytes (without the length).
    fn path(&self) -> &[u8] {
        &self.path[1..1 + self.path[0] as usize]
    }

    /// Where the folder is: its volume and directory ID on HFS.
    async fn find(&self) -> Result<Where> {
        // Borrowed, not copied: a copy would put 256 more bytes in the future.
        let p = self.path();
        // "Name:" alone (a volume) and "" (the default folder) are what MFS
        // has; anything else names a folder.
        let colon = p.iter().position(|b| *b == b':');
        let volume_only = p.is_empty() || colon == Some(p.len() - 1) && colon != Some(0);
        if !crate::compat::has_hfs() {
            return self.flat(volume_only).await;
        }
        // The volume: named at the path's start ("Name:..."), else the
        // default one (0, with the folder's ID below).
        let vol = match colon {
            Some(c) if c > 0 => volume_ref(&p[..c + 1]).await?,
            _ => 0,
        };
        if p.is_empty() {
            // The default folder: directory ID 0 with volume 0.
            return Ok(Where::Hfs { vol: 0, dir: 0 });
        }
        let mut op = named(&p, 0)?;
        // SAFETY: the operation's own block, large enough for a catalog
        // block; `named` set the name and volume 0; the directory ID is 0
        // (the path is full or from the default folder) and the index 0
        // (look up by name).
        unsafe {
            let c = &mut (*op.cat()).hFileInfo;
            c.ioFDirIndex = 0;
            c.ioDirID = 0;
        }
        let r = call(&mut op, get_cat_info).await;
        if r == -123 {
            // wrgVolTypErr: an MFS volume (a 400K disk under HFS).
            return self.flat(volume_only).await;
        }
        Error::check(r)?;
        // SAFETY: the call has ended: the block is a catalog entry.
        let (attrib, dir) = unsafe { ((*op.cat()).dirInfo.ioFlAttrib, (*op.cat()).dirInfo.ioDrDirID) };
        if attrib as u8 & 0x10 == 0 {
            return Err(Error::new(ErrorKind::NotADirectory));
        }
        Ok(Where::Hfs { vol, dir })
    }

    async fn flat(&self, volume_only: bool) -> Result<Where> {
        if !volume_only {
            // MFS has no folders.
            return Err(Error::new(ErrorKind::NotFound));
        }
        Ok(Where::Flat { vol: volume_ref(self.path()).await? })
    }

    async fn entry_hfs(&mut self, vol: i16, dir: i32) -> Option<Result<Entry>> {
        let mut op = match OpBox::new(Kind::File, 256) {
            Ok(op) => op,
            Err(e) => return Some(Err(e)),
        };
        let p = op.buf_ptr();
        // SAFETY: the operation's own block (a catalog block); the name comes
        // back in its buffer (256 bytes).
        unsafe {
            let c = &mut (*op.cat()).hFileInfo;
            c.ioNamePtr = p as sys::StringPtr;
            c.ioVRefNum = vol;
            c.ioDirID = dir;
            c.ioFDirIndex = self.index;
        }
        match call(&mut op, get_cat_info).await {
            0 => {}
            FNF_ERR => return None,
            e => return Some(Err(Error::from_os(e as i32))),
        }
        self.index += 1;
        let name = entry_name(&mut op);
        // SAFETY: the call has ended: a catalog entry, a folder when bit 4 of
        // ioFlAttrib is set.
        let meta = unsafe {
            let c = &*op.cat();
            if c.dirInfo.ioFlAttrib as u8 & 0x10 != 0 {
                let d = &c.dirInfo;
                Metadata {
                    file_type: [0; 4],
                    creator: [0; 4],
                    len: 0,
                    rsrc_len: 0,
                    created: d.ioDrCrDat,
                    modified: d.ioDrMdDat,
                    flags: d.ioDrUsrWds.frFlags,
                    is_dir: true,
                }
            } else {
                let f = &c.hFileInfo;
                Metadata {
                    file_type: f.ioFlFndrInfo.fdType.to_be_bytes(),
                    creator: f.ioFlFndrInfo.fdCreator.to_be_bytes(),
                    len: f.ioFlLgLen as u32,
                    rsrc_len: f.ioFlRLgLen as u32,
                    created: f.ioFlCrDat,
                    modified: f.ioFlMdDat,
                    flags: f.ioFlFndrInfo.fdFlags,
                    is_dir: false,
                }
            }
        };
        Some(Ok(Entry { name, meta }))
    }

    async fn entry_flat(&mut self, vol: i16) -> Option<Result<Entry>> {
        let mut op = match OpBox::new(Kind::File, 256) {
            Ok(op) => op,
            Err(e) => return Some(Err(e)),
        };
        let p = op.buf_ptr();
        // SAFETY: the operation's own block; the name comes back in its
        // buffer, 256 bytes (MFS names may have 255 characters).
        unsafe {
            (*op.io()).fileParam.ioNamePtr = p as sys::StringPtr;
            (*op.io()).fileParam.ioVRefNum = vol;
            (*op.io()).fileParam.ioFDirIndex = self.index;
        }
        let r = call(&mut op, sys::PBGetFInfoAsync).await;
        match r {
            0 => {}
            FNF_ERR => return None,
            e => return Some(Err(Error::from_os(e as i32))),
        }
        self.index += 1;
        let name = entry_name(&mut op);
        // SAFETY: the call has ended.
        let meta = metadata_of(unsafe { &(*op.io()).fileParam });
        Some(Ok(Entry { name, meta }))
    }
}

/// The name an indexed call wrote into the operation's buffer (at most 63
/// characters kept).
fn entry_name(op: &mut OpBox) -> Pstr63 {
    let buf = op.buf();
    let len = (buf[0] as usize).min(63);
    Pstr63::from_content(&buf[1..1 + len])
}

impl AsMacPath for &[u8] {
    fn write_mac_path(&self, out: &mut [u8; 255]) -> Result<usize> {
        if self.len() > 255 {
            return Err(Error::new(ErrorKind::InvalidInput));
        }
        out[..self.len()].copy_from_slice(self);
        Ok(self.len())
    }
}

// ---------------------------------------------------------------------------
// Open files
// ---------------------------------------------------------------------------

/// The call of a `File` in progress: kept by the file, so a future dropped
/// in the middle leaves it here, and the next call waits for it first.
///
/// The `async fn`s (`read_at`, `write_at`, `read`, `write`, ...) mark their
/// call abandoned when they are dropped in flight: a later call is then
/// always a new call, made after the abandoned one has ended (the File
/// Manager runs a file's calls in order, so a new write lands after the old
/// one, and a new read sees what was written meanwhile). A cancelled write
/// still happens (the File Manager cannot cancel it); a cancelled read's
/// bytes are dropped, and the position of `read`/`write` does not move.
///
/// mac-toolbox-async's `AsyncReadExt`/`AsyncWriteExt` futures do the same
/// through `File::abandon_call`. A bare `poll_read`/`poll_write` (re-polled
/// after `Pending`, futures-io's style) takes a write in flight for its own only when the
/// new one would write the same bytes at the same place (compared with the
/// call's own copy: on a 68000 about 20 ms for 8 KB, once per completion),
/// and a read when it reads the same length at the same place into the same
/// buffer.
struct Abandon<'a>(&'a mut File);

impl Drop for Abandon<'_> {
    fn drop(&mut self) {
        if let Some(cur) = &mut self.0.cur {
            cur.abandoned = true;
        }
    }
}

struct Cur {
    op: OpBox,
    write: bool,
    pos: u32,
    /// The length asked for (at most `MAX_CHUNK`): the call may be for less
    /// (`len`), when memory was short.
    want: usize,
    len: usize,
    /// A read's buffer: a new read with the same position and length but
    /// another buffer is another call.
    addr: usize,
    /// The call's future was dropped: no later call takes it for its own.
    abandoned: bool,
    /// Made by an `async fn` (which holds the `File` until it ends or is
    /// dropped): its polls need no comparison of the bytes.
    guarded: bool,
}

impl Cur {
    /// Whether a call of `write` at `pos` for `want` bytes (`data` or into
    /// `addr`) is this one, re-polled.
    fn is(&self, write: bool, pos: u32, want: usize, data: &[u8], addr: usize, guarded: bool) -> bool {
        if self.abandoned || self.write != write || self.pos != pos || self.want != want {
            return false;
        }
        if self.guarded && guarded {
            // The same future polled again: an `async fn` holds `&mut File`
            // from its call's start to its end or drop (and its drop marks
            // the call abandoned).
            return true;
        }
        if write {
            self.op.buf_starts_with(&data[..self.len])
        } else {
            self.addr == addr
        }
    }
}

/// An open data fork. Not `Send`: main thread only. Dropped open, it is
/// closed in the background (`PBCloseAsync`; the File Manager runs a file's
/// calls in order, so the close comes after any call still in flight).
/// The files open through [`File`] (their reference numbers), so that
/// `aio::shutdown` closes those still open when the program ends (a quit
/// with a `File` alive in a task): the File Manager would otherwise keep
/// them open, with their last writes in its buffers, after the program has
/// gone on systems before 7. Sixteen at most are tracked.
static OPEN_FILES: MainCell<[i16; 16]> = MainCell::new([0; 16]);

/// Notes an open file for [`close_open_files`]: false when the table is full
/// (the file is then not closed at exit by the layer).
fn track(ref_num: i16) -> bool {
    super::HOOKS.with(|h| h.fs_shutdown = Some(close_open_files));
    OPEN_FILES.with(|o| match o.iter_mut().find(|r| **r == 0) {
        Some(slot) => {
            *slot = ref_num;
            true
        }
        None => false,
    })
}

/// Takes the file off the table: false when it is not there (closed at
/// exit by [`close_open_files`]).
fn untrack(ref_num: i16) -> bool {
    OPEN_FILES.with(|o| match o.iter_mut().find(|r| **r == ref_num) {
        Some(slot) => {
            *slot = 0;
            true
        }
        None => false,
    })
}

/// At exit, after the calls in flight have ended: closes the files still
/// open (synchronously).
fn close_open_files() {
    let open = OPEN_FILES.with(|o| core::mem::replace(o, [0; 16]));
    for r in open {
        if r != 0 {
            // SAFETY: main thread; a fork a `File` opened and nobody closed;
            // no call of ours is in flight on it (drained before).
            unsafe { sys::FSClose(r) };
        }
    }
}

pub struct File {
    ref_num: i16,
    /// On the table of open files (see [`track`]).
    tracked: bool,
    /// The position of the sequential calls (`AsyncRead`/`AsyncWrite`, `read`, `write`).
    pos: u32,
    cur: Option<Cur>,
    _not_send: core::marker::PhantomData<*mut ()>,
}

/// `fsCurPerm`, `fsRdPerm`.
const PERM_CUR: i8 = 0;
const PERM_READ: i8 = 1;

impl File {
    async fn open_with(path: &impl AsMacPath, perm: i8) -> Result<File> {
        let mut op = named(path, 0)?;
        // SAFETY: the operation's own block, not in flight.
        unsafe { (*op.io()).ioParam.ioPermssn = perm };
        // Dropped before the open completes: the reactor closes what it opened.
        op.set_after(After::CloseRefNum);
        let r = call(&mut op, sys::PBOpenAsync).await;
        if r != 0 {
            return Err(Error::from_os(r as i32));
        }
        // SAFETY: the call has ended.
        let ref_num = unsafe { (*op.io()).ioParam.ioRefNum };
        // The File owns the refNum from here (no await in between).
        op.set_after(After::Free);
        let tracked = track(ref_num);
        Ok(File { ref_num, tracked, pos: 0, cur: None, _not_send: core::marker::PhantomData })
    }

    /// Opens the data fork for reading and writing (as the file allows:
    /// `fsCurPerm`).
    pub async fn open(path: impl AsMacPath) -> Result<File> {
        Self::open_with(&path, PERM_CUR).await
    }

    /// Opens the data fork for reading.
    pub async fn open_read(path: impl AsMacPath) -> Result<File> {
        Self::open_with(&path, PERM_READ).await
    }

    /// Creates the file (type `TEXT`, creator `ttxt`) or empties the one
    /// there, and opens it for reading and writing.
    pub async fn create(path: impl AsMacPath) -> Result<File> {
        Self::create_typed(path, *b"ttxt", *b"TEXT").await
    }

    /// As [`File::create`], with this creator and type for a new file.
    pub async fn create_typed(path: impl AsMacPath, creator: [u8; 4], file_type: [u8; 4]) -> Result<File> {
        {
            let mut op = named(&path, 0)?;
            match call(&mut op, sys::PBCreateAsync).await {
                0 => set_type(&mut op, creator, file_type).await?,
                DUP_FN_ERR => {}
                e => return Err(Error::from_os(e as i32)),
            }
        }
        let mut f = Self::open_with(&path, PERM_CUR).await?;
        f.set_len(0).await?;
        Ok(f)
    }

    /// The File Manager's reference number of the open fork.
    pub fn ref_num(&self) -> i16 {
        self.ref_num
    }

    /// Polls a transfer of up to `len` bytes at `pos` (see `Cur`).
    fn poll_transfer(&mut self, cx: &mut Context<'_>, write: bool, pos: u32, data: &[u8], out: &mut [u8], guarded: bool) -> Poll<Result<usize>> {
        let want = if write { data.len() } else { out.len() }.min(MAX_CHUNK);
        let addr = if write { data.as_ptr() as usize } else { out.as_ptr() as usize };
        if want == 0 {
            return Poll::Ready(Ok(0));
        }
        // A call of an earlier future that was dropped (or another call):
        // let it end first.
        if let Some(cur) = &mut self.cur {
            if !cur.is(write, pos, want, data, addr, guarded) {
                if cur.op.poll_done(cx).is_pending() {
                    return Poll::Pending;
                }
                self.cur = None;
            }
        }
        if self.cur.is_none() {
            // The operation's own buffer: the whole length, or less when
            // memory is short (a transfer may be short; 512 bytes at least).
            let mut len = want;
            let mut op = loop {
                match OpBox::new(Kind::File, len) {
                    Ok(op) => break op,
                    Err(e) if e.kind() == ErrorKind::OutOfMemory && len > 512 => len = (len / 2).max(512),
                    Err(e) => return Poll::Ready(Err(e)),
                }
            };
            if write {
                op.buf()[..len].copy_from_slice(&data[..len]);
            }
            let b = op.buf_ptr();
            // SAFETY: the operation's own block; ioBuffer is its own buffer of
            // `len` bytes. The call is made at once.
            unsafe {
                let p = &mut (*op.io()).ioParam;
                p.ioRefNum = self.ref_num;
                p.ioBuffer = b as sys::Ptr;
                p.ioReqCount = len as i32;
                p.ioPosMode = FROM_START;
                p.ioPosOffset = pos as i32;
                let trap: unsafe fn(sys::ParmBlkPtr) -> sys::OSErr = if write { sys::PBWriteAsync } else { sys::PBReadAsync };
                op.start(Convention::Register, |pb| trap(pb as sys::ParmBlkPtr));
            }
            let inline = op.was_inline();
            self.cur = Some(Cur { op, write, pos, want, len, addr, abandoned: false, guarded });
            if inline && !coop::consume() {
                // Done already, but the budget is spent: let the loop run
                // first. The next poll (same call) finds it done.
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
        }
        let cur = self.cur.as_mut().unwrap();
        let r = match cur.op.poll_done(cx) {
            Poll::Pending => return Poll::Pending,
            Poll::Ready(r) => r,
        };
        let mut cur = self.cur.take().unwrap();
        if r != 0 && !(r == EOF_ERR && !write) {
            return Poll::Ready(Err(Error::from_os(r as i32)));
        }
        // SAFETY: the call has ended.
        let n = (unsafe { (*cur.op.io()).ioParam.ioActCount }).max(0) as usize;
        let n = n.min(cur.len);
        if !write {
            out[..n].copy_from_slice(&cur.op.buf()[..n]);
        }
        Poll::Ready(Ok(n))
    }

    /// Reads up to `buf.len()` bytes (32 KB at most per call) from `pos`:
    /// fewer at the end of the file, 0 there (and fewer when memory is too
    /// short for a buffer of the whole length: the copy forms read through
    /// a buffer of the operation's own; `read_owned` needs none).
    pub async fn read_at(&mut self, pos: u32, buf: &mut [u8]) -> Result<usize> {
        let g = Abandon(self);
        poll_fn(|cx| g.0.poll_transfer(cx, false, pos, &[], buf, true)).await
    }

    /// Writes up to `data.len()` bytes (32 KB at most per call) at `pos`;
    /// gives how many (fewer when memory is too short for a copy of the
    /// whole length: `write_owned` needs no copy).
    pub async fn write_at(&mut self, pos: u32, data: &[u8]) -> Result<usize> {
        let g = Abandon(self);
        poll_fn(|cx| g.0.poll_transfer(cx, true, pos, data, &mut [], true)).await
    }

    /// Writes all of `data` at `pos`.
    pub async fn write_all_at(&mut self, mut pos: u32, mut data: &[u8]) -> Result<()> {
        while !data.is_empty() {
            let n = self.write_at(pos, data).await?;
            if n == 0 {
                return Err(Error::new(ErrorKind::Other));
            }
            pos += n as u32;
            data = &data[n..];
        }
        Ok(())
    }

    /// Reads at the file's position and moves it on (`AsyncRead`).
    pub fn poll_read(&mut self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
        self.poll_read_as(cx, buf, false)
    }

    fn poll_read_as(&mut self, cx: &mut Context<'_>, buf: &mut [u8], guarded: bool) -> Poll<Result<usize>> {
        let pos = self.pos;
        let r = self.poll_transfer(cx, false, pos, &[], buf, guarded);
        if let Poll::Ready(Ok(n)) = r {
            self.pos += n as u32;
        }
        r
    }

    /// Writes at the file's position and moves it on (`AsyncWrite`).
    pub fn poll_write(&mut self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        self.poll_write_as(cx, data, false)
    }

    fn poll_write_as(&mut self, cx: &mut Context<'_>, data: &[u8], guarded: bool) -> Poll<Result<usize>> {
        let pos = self.pos;
        let r = self.poll_transfer(cx, true, pos, data, &mut [], guarded);
        if let Poll::Ready(Ok(n)) = r {
            self.pos += n as u32;
        }
        r
    }

    /// Marks the call in flight (if any) abandoned: its result is no one's,
    /// and the next read or write is a new call, made after it has ended.
    /// What the futures of the `async fn`s do when dropped in flight, and
    /// what mac-toolbox-async's `AsyncRead::abandon_read` and
    /// `AsyncWrite::abandon_write` do for a `File`.
    pub fn abandon_call(&mut self) {
        if let Some(cur) = &mut self.cur {
            cur.abandoned = true;
        }
    }

    /// Waits for a call left by a dropped future (`AsyncWrite::poll_flush`).
    pub fn poll_flush(&mut self, cx: &mut Context<'_>) -> Poll<Result<()>> {
        if let Some(cur) = &mut self.cur {
            if cur.op.poll_done(cx).is_pending() {
                return Poll::Pending;
            }
            self.cur = None;
        }
        Poll::Ready(Ok(()))
    }

    /// Reads at the file's position (and moves it on). Dropped in flight,
    /// it reads nothing as far as the file's position is concerned.
    pub async fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let g = Abandon(self);
        poll_fn(|cx| g.0.poll_read_as(cx, buf, true)).await
    }

    /// Writes at the file's position (and moves it on). Dropped in flight,
    /// the write still happens but the position does not move.
    pub async fn write(&mut self, data: &[u8]) -> Result<usize> {
        let g = Abandon(self);
        poll_fn(|cx| g.0.poll_write_as(cx, data, true)).await
    }

    /// The position of `read`/`write`.
    pub fn position(&self) -> u32 {
        self.pos
    }

    pub fn set_position(&mut self, pos: u32) {
        self.pos = pos;
    }

    /// Writes all of `buf` at `pos` without copying it: the buffer goes with
    /// the call and comes back with the result (dropped in flight, it is
    /// freed after the write has happened).
    pub async fn write_owned<B: IoBuf>(&mut self, pos: u32, buf: B) -> (Result<usize>, B) {
        if let Err(e) = poll_fn(|cx| self.poll_flush(cx)).await {
            return (Err(e), buf);
        }
        let mut op = match OpBox::new(Kind::File, 0) {
            Ok(op) => op,
            Err(e) => return (Err(e), buf),
        };
        let (p, len) = (buf.io_ptr(), buf.io_len());
        op.keep(buf);
        // SAFETY: the operation's own block; ioBuffer points into the kept
        // buffer, which the operation owns until the call has completed
        // (IoBuf: the bytes do not move with the value).
        unsafe {
            let io = &mut (*op.io()).ioParam;
            io.ioRefNum = self.ref_num;
            io.ioBuffer = p as sys::Ptr;
            io.ioReqCount = len as i32;
            io.ioPosMode = FROM_START;
            io.ioPosOffset = pos as i32;
        }
        let r = call(&mut op, sys::PBWriteAsync).await;
        // SAFETY: the call has ended.
        let n = (unsafe { (*op.io()).ioParam.ioActCount }).max(0) as usize;
        let buf = op.take_kept::<B>();
        (if r == 0 { Ok(n) } else { Err(Error::from_os(r as i32)) }, buf)
    }

    /// Reads up to `buf.capacity()` bytes at `pos` into `buf` without
    /// copying (its length becomes what was read; 0 at the end).
    pub async fn read_owned<B: IoBufMut>(&mut self, pos: u32, mut buf: B) -> (Result<usize>, B) {
        if let Err(e) = poll_fn(|cx| self.poll_flush(cx)).await {
            return (Err(e), buf);
        }
        let mut op = match OpBox::new(Kind::File, 0) {
            Ok(op) => op,
            Err(e) => return (Err(e), buf),
        };
        let (p, cap) = (buf.io_ptr_mut(), buf.io_capacity());
        op.keep(buf);
        // SAFETY: as in `write_owned`, for writes into the kept buffer.
        unsafe {
            let io = &mut (*op.io()).ioParam;
            io.ioRefNum = self.ref_num;
            io.ioBuffer = p as sys::Ptr;
            io.ioReqCount = cap as i32;
            io.ioPosMode = FROM_START;
            io.ioPosOffset = pos as i32;
        }
        let r = call(&mut op, sys::PBReadAsync).await;
        // SAFETY: the call has ended.
        let n = ((unsafe { (*op.io()).ioParam.ioActCount }).max(0) as usize).min(cap);
        let mut buf = op.take_kept::<B>();
        // SAFETY: the File Manager wrote `n` <= capacity bytes.
        unsafe { buf.io_set_len(n) };
        (if r == 0 || r == EOF_ERR { Ok(n) } else { Err(Error::from_os(r as i32)) }, buf)
    }

    /// The data fork's length (`PBGetEOF`).
    pub async fn len(&mut self) -> Result<u32> {
        let mut op = OpBox::new(Kind::File, 0)?;
        // SAFETY: the operation's own block.
        unsafe { (*op.io()).ioParam.ioRefNum = self.ref_num };
        Error::check(call(&mut op, sys::PBGetEOFAsync).await)?;
        // SAFETY: the call has ended; the length comes back in ioMisc.
        Ok(unsafe { (*op.io()).ioParam.ioMisc } as usize as u32)
    }

    /// Sets the data fork's length (`PBSetEOF`).
    pub async fn set_len(&mut self, len: u32) -> Result<()> {
        let mut op = OpBox::new(Kind::File, 0)?;
        // SAFETY: the operation's own block; ioMisc holds the length.
        unsafe {
            (*op.io()).ioParam.ioRefNum = self.ref_num;
            (*op.io()).ioParam.ioMisc = len as usize as sys::IOMiscType;
        }
        Error::check(call(&mut op, sys::PBSetEOFAsync).await)
    }

    /// Closes the file (`PBClose`), after any call left by a dropped future.
    pub async fn close(mut self) -> Result<()> {
        poll_fn(|cx| self.poll_flush(cx)).await?;
        let mut op = OpBox::new(Kind::File, 0)?;
        if self.tracked && !untrack(self.ref_num) {
            // Closed by the layer's exit already.
            self.ref_num = 0;
            return Ok(());
        }
        // SAFETY: the operation's own block.
        unsafe { (*op.io()).ioParam.ioRefNum = self.ref_num };
        self.ref_num = 0;
        Error::check(call(&mut op, sys::PBCloseAsync).await)
    }
}

impl Drop for File {
    fn drop(&mut self) {
        // A call still in flight becomes an orphan (it ends on its own).
        self.cur = None;
        if self.ref_num == 0 {
            return;
        }
        if self.tracked && !untrack(self.ref_num) {
            // Closed by the layer's exit already (the refNum may now be
            // another file's).
            return;
        }
        // After the layer's exit no call is started (`OpBox::new` fails):
        // the close is synchronous then.
        match OpBox::new(Kind::File, 0) {
            Ok(mut op) => {
                // SAFETY: the operation's own block; dropped at once while in
                // flight, it becomes an orphan the reactor frees.
                unsafe {
                    (*op.io()).ioParam.ioRefNum = self.ref_num;
                    op.start(Convention::Register, |pb| sys::PBCloseAsync(pb as sys::ParmBlkPtr));
                }
            }
            Err(_) => {
                // No memory for the call: close synchronously (it waits for
                // the calls queued before it).
                // SAFETY: the fork this value opened.
                unsafe { sys::FSClose(self.ref_num) };
            }
        }
    }
}
