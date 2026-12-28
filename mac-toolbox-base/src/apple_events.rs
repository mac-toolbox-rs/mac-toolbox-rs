//! The Apple events that every application gets from the Finder: open these
//! documents, and quit (System 7 on).
//!
//! The system sends them only to a program whose `SIZE` resource says that it
//! takes high-level events. The linkers' own `SIZE` says so, unless the program
//! is linked with `--mac-high-level-events=0`. Without [`install`], and so an
//! answer to "quit", such a program keeps the Mac from shutting down.
//!
//! ```rust,ignore
//! fn init(&mut self, ctx: Ctx) { let _ = apple_events::install(); }
//! // The framework's event loop hands each event to its handler; then:
//! Event::HighLevel(_) => while let Some(request) = apple_events::next() { ... }
//! ```

use crate::collections::HVec;
use crate::error::{OsError, OsResult};
use crate::files::FileSpec;
use crate::sys;
use core::ptr::addr_of_mut;

/// What the Finder, or another program, asks for.
#[derive(Clone, Copy, Debug)]
pub enum Request {
    /// The program was started by itself: the time for a new document.
    OpenApplication,
    /// One of the documents that were opened; several come one after the other.
    OpenDocument(FileSpec),
    Quit,
}

type Handler = unsafe extern "pascal" fn(*const sys::AppleEvent, *mut sys::AppleEvent, i32) -> sys::OSErr;

const CORE: u32 = u32::from_be_bytes(*b"aevt");

/// The requests that nobody has taken yet. Only the main thread is here.
static mut WAITING: Option<HVec<Request>> = None;
static mut INSTALLED: bool = false;

fn add(request: Request) -> OsResult<()> {
    // SAFETY: the main thread, and no other reference: nothing below comes back here.
    let waiting = unsafe { &mut *addr_of_mut!(WAITING) };
    if waiting.is_none() {
        *waiting = Some(HVec::try_new().map_err(|_| OsError(-108))?);
    }
    waiting.as_mut().map_or(Ok(()), |waiting| waiting.try_push(request).map_err(|_| OsError(-108)))
}

/// The request that came first, taken out.
pub fn next() -> Option<Request> {
    crate::main_thread::assert_main("apple_events::next");
    // SAFETY: as in `add`.
    let waiting = unsafe { &mut *addr_of_mut!(WAITING) }.as_mut()?;
    waiting.with_mut(|all| {
        if !all.is_empty() {
            all.rotate_left(1);
        }
    });
    waiting.pop()
}

/// Answers the four events that an application must know: open application,
/// open documents, print documents (with an error) and quit. An error before
/// System 7 (`unimpErr`, -4).
pub fn install() -> OsResult<()> {
    crate::main_thread::assert_main("apple_events::install");
    // gestaltAppleEventsPresent
    if crate::os::gestalt(*b"evnt").is_none_or(|has| has & 1 == 0) {
        return Err(OsError(-4));
    }
    let handlers: [(&[u8; 4], Handler); 4] =
        [(b"oapp", on_open_application), (b"odoc", on_open_documents), (b"pdoc", on_print), (b"quit", on_quit)];
    for (id, handler) in handlers {
        let routine = routine(handler);
        if routine.is_null() {
            return Err(OsError(-108));
        }
        // SAFETY: a routine with a handler's parameters, which is kept.
        OsError::check(unsafe { sys::AEInstallEventHandler(CORE as _, u32::from_be_bytes(*id) as _, routine, 0, 0) })?;
    }
    // SAFETY: the main thread.
    unsafe { INSTALLED = true };
    Ok(())
}

#[cfg(target_arch = "powerpc")]
fn routine(handler: Handler) -> sys::AEEventHandlerUPP {
    // Pascal's convention, a result of two bytes, three parameters of four.
    const ABOUT: u32 = 2 << 4 | 3 << 6 | 3 << 8 | 3 << 10;
    const POWERPC: u8 = 1;
    // SAFETY: a routine with these parameters.
    unsafe { sys::NewRoutineDescriptor(core::mem::transmute::<Handler, sys::ProcPtr>(handler), ABOUT as _, POWERPC) as _ }
}

#[cfg(not(target_arch = "powerpc"))]
fn routine(handler: Handler) -> sys::AEEventHandlerUPP {
    handler as *mut core::ffi::c_void as _
}

/// Hands a high-level event to its handler; the framework's event loop calls
/// it. Does nothing before [`install`].
#[inline]
pub fn process(event: &mut crate::events::EventRecord) {
    const HIGH_LEVEL: u16 = 23;
    // SAFETY: the main thread; an event of this program's.
    unsafe {
        if INSTALLED && event.what() == HIGH_LEVEL {
            sys::AEProcessAppleEvent(event.as_mut_ptr());
        }
    }
}

unsafe extern "pascal" fn on_open_application(_: *const sys::AppleEvent, _: *mut sys::AppleEvent, _: i32) -> sys::OSErr {
    result(add(Request::OpenApplication))
}

unsafe extern "pascal" fn on_quit(_: *const sys::AppleEvent, _: *mut sys::AppleEvent, _: i32) -> sys::OSErr {
    result(add(Request::Quit))
}

unsafe extern "pascal" fn on_print(_: *const sys::AppleEvent, _: *mut sys::AppleEvent, _: i32) -> sys::OSErr {
    const NOT_HANDLED: sys::OSErr = -1708;
    NOT_HANDLED
}

unsafe extern "pascal" fn on_open_documents(event: *const sys::AppleEvent, _: *mut sys::AppleEvent, _: i32) -> sys::OSErr {
    const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");
    const LIST: u32 = u32::from_be_bytes(*b"list");
    const FILE: u32 = u32::from_be_bytes(*b"fss ");
    let mut documents = sys::AEDescList::default();
    // SAFETY: the event that is being handled, and places for the results.
    unsafe {
        let error = sys::AEGetParamDesc(event as *mut _, DIRECT_OBJECT as _, LIST as _, &mut documents);
        if error != 0 {
            return error;
        }
        let mut count = 0;
        let mut done = OsError::check(sys::AECountItems(&mut documents, &mut count));
        for index in 1..=count {
            let (mut spec, mut keyword, mut kind, mut size) = (sys::FSSpec::default(), 0, 0, 0);
            let place = (&raw mut spec).cast();
            let room = size_of::<sys::FSSpec>() as i32;
            let error = sys::AEGetNthPtr(&mut documents, index, FILE as _, &mut keyword, &mut kind, place, room, &mut size);
            // One that cannot be found does not keep the others from opening.
            done = done.and(OsError::check(error).and_then(|()| add(Request::OpenDocument(FileSpec::from_sys(spec)))));
        }
        sys::AEDisposeDesc(&mut documents);
        result(done)
    }
}

fn result(done: OsResult<()>) -> sys::OSErr {
    done.err().map_or(0, |error| error.0)
}
