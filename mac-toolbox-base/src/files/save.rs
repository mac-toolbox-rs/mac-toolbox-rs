//! The dialog that asks where to save a file, with and without std.

use super::places::check_system;
use super::{FileSpec, Folder};
use crate::error::{OsError, OsResult};
use crate::strings::pstr;
use crate::sys;

/// Where the user wants a file, from [`ask_where_to_save`]. Write the file at
/// [`file`](Self::file), then call [`complete`](Self::complete).
pub struct SavePlace {
    file: FileSpec,
    replacing: bool,
    reply: Option<navigation::Reply>,
}

impl SavePlace {
    #[inline]
    pub fn file(&self) -> &FileSpec {
        &self.file
    }

    /// Whether there is a file already, which the user agreed to replace.
    #[inline]
    pub fn is_replacing(&self) -> bool {
        self.replacing
    }

    /// Tells the dialog that the file is written.
    #[inline]
    pub fn complete(self) -> OsResult<()> {
        crate::main_thread::assert_main("files::SavePlace::complete");
        self.reply.map_or(Ok(()), navigation::Reply::complete)
    }
}

/// Asks for the name and the place of a new file: Navigation Services' dialog
/// where the Mac has it (Mac OS 8.5 and later, PowerPC programs), and Standard
/// File's of System 7 elsewhere. Both ask before a file is replaced. `message`
/// is what the dialog says, `name` the name it begins with, and `folder` where
/// (`None`: where the user was the last time). `Ok(None)`
/// when the user cancels, an error before System 7 (`unimpErr`, -4).
///
/// While Navigation Services' dialog waits, threads and async tasks run, and
/// `main_thread::with_behind` lets the program answer the events of its
/// windows. Standard File's dialog stops all of them.
#[inline]
pub fn ask_where_to_save(
    message: &pstr,
    name: &pstr,
    folder: Option<Folder>,
    file_type: [u8; 4],
    creator: [u8; 4],
) -> OsResult<Option<SavePlace>> {
    crate::main_thread::assert_main("files::ask_where_to_save");
    check_system()?;
    if let Some(answer) = navigation::ask(message, name, folder, file_type, creator) {
        return answer;
    }
    // gestaltStandardFile58
    if crate::os::gestalt(*b"stdf").is_none_or(|has| has & 1 == 0) {
        return Err(OsError(-4));
    }
    if !crate::mem::has_room_for_standard_file(true, 64) {
        return Err(OsError(-108));
    }
    let mut reply = sys::StandardFileReply::default();
    // SAFETY: Pascal strings, and a place for the answer.
    unsafe {
        if let Some(folder) = folder {
            // Where Standard File looks for the folder it begins with.
            sys::LMSetSFSaveDisk((-(folder.volume() as i32)) as _);
            sys::LMSetCurDirStore(folder.id());
        }
        sys::StandardPutFile(message.as_ptr(), name.as_ptr(), &mut reply);
    }
    if reply.sfGood == 0 {
        return Ok(None);
    }
    Ok(Some(SavePlace { file: FileSpec(reply.sfFile), replacing: reply.sfReplacing != 0, reply: None }))
}

/// Asks which file to open, of any type: the same two dialogs as
/// [`ask_where_to_save`], and the same goes on behind them. `message` is what
/// Navigation Services' dialog says, `folder` where it begins (`None`: where
/// the user was the last time). `Ok(None)` when the user cancels, an
/// error before System 7 (`unimpErr`, -4).
#[inline]
pub fn ask_which_to_open(message: &pstr, folder: Option<Folder>) -> OsResult<Option<FileSpec>> {
    crate::main_thread::assert_main("files::ask_which_to_open");
    check_system()?;
    if let Some(answer) = navigation::ask_which(message, folder) {
        return answer;
    }
    // gestaltStandardFile58
    if crate::os::gestalt(*b"stdf").is_none_or(|has| has & 1 == 0) {
        return Err(OsError(-4));
    }
    if !crate::mem::has_room_for_standard_file(false, 64) {
        return Err(OsError(-108));
    }
    const ALL_TYPES: i16 = -1;
    let mut reply = sys::StandardFileReply::default();
    // SAFETY: no filter, no list, and a place for the answer.
    unsafe {
        if let Some(folder) = folder {
            // Where Standard File looks for the folder it begins with.
            sys::LMSetSFSaveDisk((-(folder.volume() as i32)) as _);
            sys::LMSetCurDirStore(folder.id());
        }
        sys::StandardGetFile(core::ptr::null_mut(), ALL_TYPES, core::ptr::null_mut(), &mut reply);
    }
    Ok((reply.sfGood != 0).then_some(FileSpec(reply.sfFile)))
}

mod navigation {
    use super::*;
    use crate::handle::RawHandle;
    use core::ffi::c_void;
    use core::ptr;

    crate::__shared_calls! { Calls from b"\x0DNavigationLib" {
        defaults = b"\x1ANavGetDefaultDialogOptions": fn(*mut sys::NavDialogOptions) -> u32;
        get_file = b"\x0ANavGetFile": fn(*mut sys::AEDesc, *mut sys::NavReplyRecord, *mut sys::NavDialogOptions, *mut sys::RoutineDescriptor, *mut c_void, *mut c_void, *mut c_void, *mut c_void) -> u32;
        put_file = b"\x0ANavPutFile": fn(*mut sys::AEDesc, *mut sys::NavReplyRecord, *mut sys::NavDialogOptions, *mut sys::RoutineDescriptor, u32, u32, *mut c_void) -> u32;
        complete = b"\x0FNavCompleteSave": fn(*mut sys::NavReplyRecord, u32) -> u32;
        dispose = b"\x0FNavDisposeReply": fn(*mut sys::NavReplyRecord) -> u32;
    }}

    /// The dialog's answer, which it gets back.
    pub(super) struct Reply(sys::NavReplyRecord, Calls);

    impl Drop for Reply {
        fn drop(&mut self) {
            // SAFETY: an answer that was given.
            unsafe { (self.1.dispose)(&mut self.0) };
        }
    }

    impl Reply {
        pub(super) fn complete(mut self) -> OsResult<()> {
            const TRANSLATE_IN_PLACE: u32 = 0;
            // SAFETY: an answer that was given.
            OsError::check(unsafe { (self.1.complete)(&mut self.0, TRANSLATE_IN_PLACE) } as i16)
        }
    }

    fn put(field: &mut [u8; 256], text: &pstr) {
        let bytes = text.as_bytes();
        field[0] = bytes.len() as u8;
        field[1..1 + bytes.len()].copy_from_slice(bytes);
    }

    /// The folder to begin in, as the dialog takes it.
    struct Start(sys::AEDesc);

    impl Start {
        fn new(folder: Folder) -> Option<Start> {
            let (spec, mut start) = (folder.spec()?, sys::AEDesc::default());
            // SAFETY: a record of this size, and a place for the result.
            let error = unsafe {
                sys::AECreateDesc(u32::from_be_bytes(*b"fss "), (&raw const spec).cast(), size_of::<sys::FSSpec>() as i32, &mut start)
            };
            if error == 0 { Some(Start(start)) } else { None }
        }
    }

    impl Drop for Start {
        fn drop(&mut self) {
            // SAFETY: made by `new`.
            unsafe { sys::AEDisposeDesc(&mut self.0) };
        }
    }

    /// `None` without Navigation Services.
    pub(super) fn ask(
        message: &pstr,
        name: &pstr,
        folder: Option<Folder>,
        file_type: [u8; 4],
        creator: [u8; 4],
    ) -> Option<OsResult<Option<SavePlace>>> {
        const CANCELED: OsError = OsError(-128);
        const NO_TYPE_POPUP: u32 = 1;
        let calls = Calls::get()?;
        // Two kilobytes: not on the stack.
        let Ok(mut options) = RawHandle::try_new_clear(size_of::<sys::NavDialogOptions>()) else {
            return Some(Err(OsError(-108)));
        };
        let mut ask = || {
            let mut reply = sys::NavReplyRecord::default();
            let start = folder.and_then(Start::new);
            let mut options = options.try_lock_mut().map_err(|_| OsError(-108))?;
            // SAFETY: the block is a record of this size and stays in its
            // place; the others are places for the results.
            let error = unsafe {
                let options: *mut sys::NavDialogOptions = options.as_mut_ptr().cast();
                OsError::check((calls.defaults)(options) as i16)?;
                (*options).dialogOptionFlags |= NO_TYPE_POPUP;
                put(&mut (*options).message, message);
                put(&mut (*options).savedFileName, name);
                (calls.put_file)(
                    start.as_ref().map_or(ptr::null_mut(), |start| (&raw const start.0).cast_mut()),
                    &mut reply,
                    options,
                    handler(),
                    u32::from_be_bytes(file_type),
                    u32::from_be_bytes(creator),
                    ptr::null_mut(),
                )
            };
            match OsError::check(error as i16) {
                Err(CANCELED) => return Ok(None),
                result => result?,
            }
            let mut reply = Reply(reply, calls);
            if reply.0.validRecord == 0 {
                return Ok(None);
            }
            let spec = first(&mut reply)?;
            Ok(Some(SavePlace { file: FileSpec(spec), replacing: reply.0.replacing != 0, reply: Some(reply) }))
        };
        Some(ask())
    }

    /// The first file of the answer.
    fn first(reply: &mut Reply) -> OsResult<sys::FSSpec> {
        let mut spec = sys::FSSpec::default();
        let (mut keyword, mut kind, mut size) = (0, 0, 0);
        // SAFETY: the answer's list, and places for the results.
        OsError::check(unsafe {
            sys::AEGetNthPtr(
                &raw mut reply.0.selection,
                1,
                u32::from_be_bytes(*b"fss "),
                &mut keyword,
                &mut kind,
                (&raw mut spec).cast(),
                size_of::<sys::FSSpec>() as i32,
                &mut size,
            )
        })?;
        Ok(spec)
    }

    /// The dialog for a file to open; `None` without Navigation Services.
    pub(super) fn ask_which(message: &pstr, folder: Option<Folder>) -> Option<OsResult<Option<FileSpec>>> {
        const CANCELED: OsError = OsError(-128);
        const NO_TYPE_POPUP: u32 = 1;
        const SEVERAL_FILES: u32 = 0x80;
        const PREVIEWS: u32 = 0x40;
        let calls = Calls::get()?;
        let Ok(mut options) = RawHandle::try_new_clear(size_of::<sys::NavDialogOptions>()) else {
            return Some(Err(OsError(-108)));
        };
        let mut ask = || {
            let mut reply = sys::NavReplyRecord::default();
            let mut options = options.try_lock_mut().map_err(|_| OsError(-108))?;
            let start = folder.and_then(Start::new);
            let place = start.as_ref().map_or(ptr::null_mut(), |start| (&raw const start.0).cast_mut());
            // SAFETY: as in `ask`; no list of types means all files.
            let error = unsafe {
                let options: *mut sys::NavDialogOptions = options.as_mut_ptr().cast();
                OsError::check((calls.defaults)(options) as i16)?;
                (*options).dialogOptionFlags =
                    ((*options).dialogOptionFlags | NO_TYPE_POPUP) & !(SEVERAL_FILES | PREVIEWS);
                put(&mut (*options).message, message);
                let none = ptr::null_mut();
                (calls.get_file)(place, &mut reply, options, handler(), none, none, none, none)
            };
            match OsError::check(error as i16) {
                Err(CANCELED) => return Ok(None),
                result => result?,
            }
            let mut reply = Reply(reply, calls);
            if reply.0.validRecord == 0 {
                return Ok(None);
            }
            first(&mut reply).map(|spec| Some(FileSpec(spec)))
        };
        Some(ask())
    }

    /// The routine that the dialog gives its events to, made once; null (none)
    /// without memory.
    #[cfg(target_arch = "powerpc")]
    fn handler() -> *mut sys::RoutineDescriptor {
        use core::sync::atomic::{AtomicPtr, Ordering::Relaxed};
        static HANDLER: AtomicPtr<sys::RoutineDescriptor> = AtomicPtr::new(ptr::null_mut());
        type Handler = unsafe extern "pascal" fn(i32, sys::NavCBRecPtr, *mut c_void);
        // Pascal's convention, no result, three parameters of four bytes.
        const ABOUT: u32 = 3 << 6 | 3 << 8 | 3 << 10;
        const POWERPC: u8 = 1;
        if HANDLER.load(Relaxed).is_null() {
            // SAFETY: a routine with these parameters. It is kept.
            let new = unsafe {
                sys::NewRoutineDescriptor(core::mem::transmute::<Handler, sys::ProcPtr>(on_event), ABOUT as _, POWERPC)
            };
            HANDLER.store(new as *mut sys::RoutineDescriptor, Relaxed);
        }
        HANDLER.load(Relaxed)
    }

    #[cfg(not(target_arch = "powerpc"))]
    fn handler() -> *mut sys::RoutineDescriptor {
        ptr::null_mut()
    }

    #[cfg(target_arch = "powerpc")]
    unsafe extern "pascal" fn on_event(message: i32, about: sys::NavCBRecPtr, _: *mut c_void) {
        const EVENT: i32 = 0;
        if message != EVENT || about.is_null() {
            return;
        }
        // SAFETY: what the dialog says about this event.
        unsafe {
            let event = (&raw const (*about).eventData.eventDataParms.event).read_unaligned();
            if !event.is_null() {
                // As in the filter of the program's own dialogs.
                if (*event).what == 0 || ((*event).what == 6 && (*event).message as usize != (*about).window as usize) {
                    crate::main_thread::modal_turn();
                }
                crate::main_thread::tell_behind((*about).window, event);
            }
        }
    }
}
