//! What a program needs beside std to be a good parent for UNIX programs
//! (feature `std`; Mac OS 8.6 and 9, PowerPC): a terminal for them, and the
//! folder that is `/` for them.
//!
//! The programs themselves are started with `std::process::Command`:
//!
//! ```rust,ignore
//! unix::prepare();
//! let (mut terminal, side) = Terminal::open(80, 24)?;
//! let child = Command::new("/usr/bin/bash").arg("-i")
//!     .stdin(side.try_clone()?).stdout(side.try_clone()?).stderr(side).spawn()?;
//! // In the event loop: `terminal.read` gives `WouldBlock` when there is nothing.
//! ```

use std::ffi::{CStr, c_char, c_int, c_long};
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Child;

/// `struct winsize` of the C library.
#[repr(C)]
struct Size {
    rows: u16,
    columns: u16,
}

/// `struct passwd` of the C library.
#[cfg(target_arch = "powerpc")]
#[repr(C)]
struct User {
    name: *const c_char,
    user: c_int,
    group: c_int,
    home: *const c_char,
    shell: *const c_char,
}

#[cfg(target_arch = "powerpc")]
unsafe extern "C" {
    fn openpty(master: *mut c_int, slave: *mut c_int, name: *mut c_char, mode: *const u8, size: *const Size) -> c_int;
    fn ioctl(fd: c_int, request: c_int, ...) -> c_int;
    fn fcntl(fd: c_int, command: c_int, ...) -> c_int;
    fn kill(pid: c_int, signal: c_int) -> c_int;
    fn signal(signal: c_int, action: usize) -> usize;
    fn mac_spawn_copies(on: c_int);
    fn mac_idle_ticks() -> c_long;
    fn mac_unix_root() -> *const c_char;
    fn mac_unix_root_again();
    fn getuid() -> c_int;
    fn getpwuid(user: c_int) -> *const User;
    fn mac_get_finder_info(path: *const c_char, info: *mut [u8; 16]) -> c_int;
    fn mac_set_finder_info(path: *const c_char, info: *const [u8; 16]) -> c_int;
}

#[cfg(target_arch = "powerpc")]
fn check(result: c_int) -> io::Result<c_int> {
    if result < 0 { Err(io::Error::last_os_error()) } else { Ok(result) }
}

/// This program's side of a terminal. Reading and writing never wait: they
/// give `WouldBlock`. When it is dropped, the programs on the terminal get a
/// hangup.
pub struct Terminal(File);

#[cfg(target_arch = "powerpc")]
impl Terminal {
    /// A new terminal, and the side for the programs.
    pub fn open(columns: u16, rows: u16) -> io::Result<(Self, OwnedFd)> {
        const CLOSE_ON_EXEC: (c_int, c_int) = (2, 1);
        let (mut ours, mut theirs) = (-1, -1);
        // SAFETY: places for the results; the new descriptors get their owners.
        unsafe {
            check(openpty(&mut ours, &mut theirs, core::ptr::null_mut(), core::ptr::null(), &Size { rows, columns }))?;
            let (terminal, side) = (Terminal(File::from_raw_fd(ours)), OwnedFd::from_raw_fd(theirs));
            for fd in [ours, theirs] {
                check(fcntl(fd, CLOSE_ON_EXEC.0, CLOSE_ON_EXEC.1))?;
            }
            never_wait(&terminal.0)?;
            Ok((terminal, side))
        }
    }

    /// Tells the programs that their window has another size.
    pub fn resize(&self, columns: u16, rows: u16) -> io::Result<()> {
        const SET_SIZE: c_int = (b'T' as c_int) << 8 | 2;
        let size = Size { rows, columns };
        // SAFETY: the request reads this structure.
        check(unsafe { ioctl(self.0.as_raw_fd(), SET_SIZE, &raw const size) }).map(|_| ())
    }
}

impl Read for Terminal {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(buffer)
    }
}

impl Write for Terminal {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// From now on, reading and writing give `WouldBlock` where they would wait:
/// for this program's side of a pipe (`ChildStdin`, `ChildStdout`) that the
/// event loop reads and writes.
#[cfg(target_arch = "powerpc")]
pub fn never_wait(pipe: &impl AsRawFd) -> io::Result<()> {
    const GET_FLAGS: c_int = 3;
    const SET_FLAGS: c_int = 4;
    const NO_WAIT: c_int = 0x4000;
    // SAFETY: plain calls for a descriptor that is open.
    unsafe {
        let flags = check(fcntl(pipe.as_raw_fd(), GET_FLAGS, 0))?;
        check(fcntl(pipe.as_raw_fd(), SET_FLAGS, flags | NO_WAIT)).map(|_| ())
    }
}

/// What can be told to a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Signal {
    Hangup = 1,
    Interrupt = 2,
    Kill = 9,
    Terminate = 15,
}

/// Sends a signal to a program that this one started. `&mut`, as only a child
/// that has not been waited for still has its number to itself.
#[cfg(target_arch = "powerpc")]
pub fn send(child: &mut Child, signal: Signal) -> io::Result<()> {
    if child.try_wait()?.is_some() {
        return Ok(());
    }
    // SAFETY: a plain call.
    check(unsafe { kill(child.id() as c_int, signal as c_int) }).map(|_| ())
}

/// To be called once, before the first program is started. A write to a
/// program that is gone gives an error then, not the end of this one; and a
/// tool can be started that is open in a window of its own already.
#[cfg(target_arch = "powerpc")]
pub fn prepare() {
    const BROKEN_PIPE: c_int = 13;
    const IGNORE: usize = 1;
    // SAFETY: plain calls.
    unsafe {
        signal(BROKEN_PIPE, IGNORE);
        mac_spawn_copies(1);
    }
}

/// How long, in ticks, an event loop that shows what other programs write may
/// sleep: 0 when something has moved in a pipe or a terminal since the last
/// call, and more and more, up to 12, while nothing does.
#[cfg(target_arch = "powerpc")]
#[inline]
pub fn idle_ticks() -> u32 {
    // SAFETY: a plain call.
    unsafe { mac_idle_ticks() }.max(0) as u32
}

/// The folder that is `/` for this program and those that it starts, by its
/// place on the disk; `None` when there is none.
#[cfg(target_arch = "powerpc")]
pub fn root() -> Option<PathBuf> {
    // SAFETY: a string of the C library, or null.
    let path = unsafe { mac_unix_root().as_ref().map(|path| CStr::from_ptr(path)) }?;
    Some(PathBuf::from(std::ffi::OsStr::from_bytes(path.to_bytes())))
}

/// The user's home folder as UNIX programs know it, such as `/home/ann`:
/// `$HOME`, or else what the C library knows of who is at the Mac. (The
/// Finder gives a program no `$HOME`, and `std::env::home_dir` looks no
/// further.) The folder need not be there.
#[cfg(target_arch = "powerpc")]
pub fn home() -> Option<PathBuf> {
    crate::main_thread::assert_main("unix::home");
    if let Some(home) = std::env::var_os("HOME").filter(|home| !home.is_empty()) {
        return Some(home.into());
    }
    // SAFETY: the C library's own record, or null, which only the main
    // thread asks for here; the text is copied.
    let home = unsafe {
        let user = getpwuid(getuid()).as_ref()?;
        CStr::from_ptr(user.home.as_ref()?)
    };
    Some(PathBuf::from(std::ffi::OsStr::from_bytes(home.to_bytes())))
}

/// Makes `folder` that folder, and says whether it is now. Call it at the
/// start, before there are threads: it sets an environment variable.
#[cfg(target_arch = "powerpc")]
pub fn set_root(folder: &Path) -> bool {
    crate::main_thread::assert_main("unix::set_root");
    // SAFETY: the main thread, at the start.
    unsafe {
        std::env::set_var("UNIX_ROOT", folder);
        mac_unix_root_again();
    }
    root().is_some()
}

/// What the Finder keeps for a file: its type, its creator, its flags, and
/// the place of its icon (`FInfo`). A file that takes another one's place
/// should get the old one's. Any thread may read and set it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FinderInfo([u8; 16]);

impl FinderInfo {
    pub const fn new(file_type: [u8; 4], creator: [u8; 4]) -> Self {
        let ([a, b, c, d], [e, f, g, h]) = (file_type, creator);
        Self([a, b, c, d, e, f, g, h, 0, 0, 0, 0, 0, 0, 0, 0])
    }

    pub fn file_type(&self) -> [u8; 4] {
        [self.0[0], self.0[1], self.0[2], self.0[3]]
    }

    pub fn creator(&self) -> [u8; 4] {
        [self.0[4], self.0[5], self.0[6], self.0[7]]
    }
}

#[cfg(target_arch = "powerpc")]
impl FinderInfo {
    pub fn of(path: &Path) -> io::Result<Self> {
        let (path, mut info) = (name(path)?, [0; 16]);
        // SAFETY: a string, and room for the result.
        check(unsafe { mac_get_finder_info(path.as_ptr(), &mut info) })?;
        Ok(Self(info))
    }

    pub fn set(&self, path: &Path) -> io::Result<()> {
        // SAFETY: a string and a record of this size.
        check(unsafe { mac_set_finder_info(name(path)?.as_ptr(), &self.0) }).map(|_| ())
    }
}

#[cfg(target_arch = "powerpc")]
fn name(path: &Path) -> io::Result<std::ffi::CString> {
    Ok(std::ffi::CString::new(path.as_os_str().as_bytes())?)
}

/// The folder with a UNIX path, as the dialogs for files take it.
#[cfg(target_arch = "powerpc")]
pub fn folder(path: &Path) -> Option<crate::files::Folder> {
    use std::os::unix::fs::MetadataExt;
    // The C library gives the File Manager's own numbers.
    let about = std::fs::metadata(path).ok().filter(|about| about.is_dir())?;
    Some(crate::files::Folder::at(about.dev() as i16, about.ino() as i32))
}

/// The path that UNIX programs know a file by, from the one that the Finder
/// writes ("Work:Unix:home:mac:a.c", in Mac OS Roman): "/home/mac/a.c" when it
/// is below the folder [`root`], else "/Work/...". In UTF-8, as the C library
/// has its paths since 2026-12-27 (one from before takes only ASCII from here).
#[cfg(target_arch = "powerpc")]
pub fn path_from_mac(path: &[u8]) -> PathBuf {
    let mut unix = std::string::String::from("/");
    unix.extend(path.iter().map(|&byte| match byte {
        b':' => '/',
        b'/' => ':',
        other => crate::encoding::macroman_to_char(other),
    }));
    let whole = PathBuf::from(unix);
    match root().and_then(|root| whole.strip_prefix(root).ok().map(Path::to_path_buf)) {
        Some(inside) if !inside.as_os_str().is_empty() => Path::new("/").join(inside),
        _ => whole,
    }
}
