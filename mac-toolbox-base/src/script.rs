//! Scripts in AppleScript, and in every other language that has an Open
//! Scripting Architecture component on this Mac (System 7 on).

use crate::handle::RawHandle;
use crate::strings::pstr;
use crate::sys;
use core::ffi::c_void;
use core::ptr;

#[cfg(not(target_arch = "m68k"))]
crate::__shared_calls! {
    Calls from b"\x0EAppleScriptLib" {
        do_script = b"\x0BOSADoScript": fn(sys::ComponentInstance, *const sys::AEDesc, u32, u32, i32, *mut sys::AEDesc) -> i32;
        error = b"\x0EOSAScriptError": fn(sys::ComponentInstance, u32, u32, *mut sys::AEDesc) -> i32;
        set_active = b"\x10OSASetActiveProc": fn(sys::ComponentInstance, *mut sys::RoutineDescriptor, i32) -> i32;
        set_send = b"\x0EOSASetSendProc": fn(sys::ComponentInstance, *mut sys::RoutineDescriptor, i32) -> i32;
    }
}

/// What a script may reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Itself: it computes. It can send no Apple event, and so it cannot use
    /// other programs, files, dialogs or scripting additions. One that has
    /// the word "application" in it is not run at all, since AppleScript
    /// opens the application itself.
    ///
    /// This is made for AppleScript. A language that does more than send
    /// Apple events when it wants something of the Mac is not kept from it.
    Nothing,
    /// Every program on this Mac, the scripting additions, and the user.
    Everything,
}

/// Why a script gave no result.
pub struct ScriptError {
    /// The error's number: -128 for a script that was stopped, -2740 and
    /// its neighbors for one that is not in the language.
    pub number: i32,
    /// The language's own words.
    pub message: Option<RawHandle>,
}

impl ScriptError {
    fn plain(number: i32) -> Self {
        Self { number, message: None }
    }
}

/// A descriptor that is disposed of.
struct Desc(sys::AEDesc);

impl Desc {
    fn empty() -> Self {
        Self(sys::AEDesc { descriptorType: u32::from_be_bytes(*b"null"), dataHandle: ptr::null_mut() })
    }

    fn text(bytes: &[u8]) -> Option<Self> {
        let mut new = Self::empty();
        // SAFETY: the bytes are copied; a place for the result.
        let error = unsafe { sys::AECreateDesc(TEXT, bytes.as_ptr().cast(), bytes.len() as _, &mut new.0) };
        if error == 0 { Some(new) } else { None }
    }

    /// The block with its bytes, which is the caller's from here on.
    fn into_handle(mut self) -> Option<RawHandle> {
        let data = self.0.dataHandle;
        self.0.dataHandle = ptr::null_mut();
        // SAFETY: a descriptor of plain bytes has an ordinary Handle, and
        // this one has let go of it.
        unsafe { RawHandle::from_raw(data) }
    }
}

impl Drop for Desc {
    fn drop(&mut self) {
        if !self.0.dataHandle.is_null() {
            // SAFETY: ours, and disposed of once.
            unsafe { sys::AEDisposeDesc(&mut self.0) };
        }
    }
}

const TEXT: u32 = u32::from_be_bytes(*b"TEXT");
const SCRIPTING: u32 = u32::from_be_bytes(*b"osa ");
/// The component that passes scripts on to the others.
const GENERIC: u32 = u32::from_be_bytes(*b"scpt");
const CANCELED: i32 = -128;
const PRIVILEGE: sys::OSErr = -10004; // errAEPrivilegeError

fn names_a_program(source: &[u8]) -> bool {
    source.split(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_').any(|word| {
        [&b"application"[..], b"app", b"applications"].iter().any(|name| word.eq_ignore_ascii_case(name))
    })
}

/// Whether AppleScript itself sends this event, to learn the words that the
/// scripting additions add to it (`gdte`, `gdut`).
unsafe fn asks_for_words(event: *const sys::AppleEvent) -> bool {
    let attribute = |keyword: &[u8; 4]| {
        let (mut kind, mut value, mut size): (sys::DescType, u32, sys::Size) = (0, 0, 0);
        let error = sys::AEGetAttributePtr(
            event.cast_mut(),
            i32::from_be_bytes(*keyword),
            u32::from_be_bytes(*b"type"),
            &mut kind,
            (&raw mut value).cast(),
            4,
            &mut size,
        );
        if error == 0 { value.to_be_bytes() } else { [0; 4] }
    };
    attribute(b"evcl") == *b"ascr" && matches!(&attribute(b"evid"), b"gdte" | b"gdut")
}

/// A scripting language, open for scripts.
///
/// ```rust,ignore
/// let script = Script::apple_script().ok_or("there is no AppleScript")?;
/// let answer = script.run(b"2 ^ 10", Reach::Nothing, &mut || true)?;
/// ```
pub struct Script {
    component: sys::ComponentInstance,
    /// What the component's routines have as their argument now: the
    /// innermost [`Running`] of this language, or 0.
    running: core::cell::Cell<i32>,
    #[cfg(not(target_arch = "m68k"))]
    calls: Calls,
}

impl Script {
    /// Whether this Mac has a scripting language.
    pub fn is_available() -> bool {
        crate::main_thread::assert_main("script::Script::is_available");
        Self::find(|_| true).is_some()
    }

    /// The names of the languages there are, AppleScript with most Macs.
    pub fn languages(mut each: impl FnMut(&pstr)) {
        Self::find(|component| {
            Self::name(component, &mut each);
            false
        });
    }

    pub fn apple_script() -> Option<Self> {
        Self::open(Self::find(|component| {
            let mut about = sys::ComponentDescription::default();
            // SAFETY: a component of the list, and a place for the answer.
            let error = unsafe {
                sys::GetComponentInfo(component, &mut about, ptr::null_mut(), ptr::null_mut(), ptr::null_mut())
            };
            error == 0 && about.componentSubType == u32::from_be_bytes(*b"ascr")
        })?)
    }

    /// The language with this name, in capitals or not.
    pub fn language(name: &[u8]) -> Option<Self> {
        Self::open(Self::find(|component| {
            let mut same = false;
            Self::name(component, |this| same = this.as_bytes().eq_ignore_ascii_case(name));
            same
        })?)
    }

    fn name(component: sys::Component, then: impl FnOnce(&pstr)) {
        let Ok(name) = RawHandle::try_new_clear(1) else { return };
        let mut about = sys::ComponentDescription::default();
        // SAFETY: a component of the list; the Handle is ours and gets a
        // Pascal string.
        let error = unsafe {
            sys::GetComponentInfo(component, &mut about, name.as_raw(), ptr::null_mut(), ptr::null_mut())
        };
        if error != 0 {
            return;
        }
        let mut copy = [0; 256];
        name.with_bytes(|bytes| {
            let length = bytes.len().min(256);
            copy[..length].copy_from_slice(&bytes[..length]);
            copy[0] = copy[0].min(length.saturating_sub(1) as u8);
        });
        if let Some(name) = pstr::from_bytes(&copy[..1 + copy[0] as usize]).filter(|name| !name.is_empty()) {
            then(name);
        }
    }

    fn find(mut is_it: impl FnMut(sys::Component) -> bool) -> Option<sys::Component> {
        crate::main_thread::assert_main("script::Script");
        // gestaltComponentMgr
        crate::os::gestalt(*b"cpnt")?;
        let mut looking = sys::ComponentDescription { componentType: SCRIPTING, ..Default::default() };
        let mut at: sys::Component = ptr::null_mut();
        loop {
            // SAFETY: the one before, or null for the first.
            at = unsafe { sys::FindNextComponent(at, &mut looking) };
            if at.is_null() {
                return None;
            }
            let mut about = sys::ComponentDescription::default();
            // SAFETY: a component of the list.
            unsafe { sys::GetComponentInfo(at, &mut about, ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) };
            if about.componentSubType != GENERIC && is_it(at) {
                return Some(at);
            }
        }
    }

    fn open(component: sys::Component) -> Option<Self> {
        #[cfg(not(target_arch = "m68k"))]
        let calls = Calls::get()?;
        // SAFETY: a component of the list.
        let component = crate::mem::program_alloc(ptr::null_mut(), || unsafe { sys::OpenComponent(component) });
        if component.is_null() {
            return None;
        }
        Some(Self {
            component,
            running: core::cell::Cell::new(0),
            #[cfg(not(target_arch = "m68k"))]
            calls,
        })
    }

    /// Runs `source` (MacRoman) and gives its result as text.
    ///
    /// `go_on` is called again and again while the script runs, and while
    /// another program works for it: `false` stops the script, which then
    /// ends with the error -128. The script runs on the main thread, so the
    /// program's windows wait for it; within `main_thread::with_behind` they
    /// get their events while another program answers. `go_on` may itself
    /// run a script.
    pub fn run(&self, source: &[u8], reach: Reach, go_on: &mut dyn FnMut() -> bool) -> Result<RawHandle, ScriptError> {
        const FOR_PEOPLE: i32 = 8;
        const NEVER_ASK: i32 = 0x10;
        const MAY_ASK: i32 = 0x20;
        crate::main_thread::assert_main("script::Script::run");
        if reach == Reach::Nothing && names_a_program(source) {
            return Err(ScriptError::plain(PRIVILEGE as i32));
        }
        let source = Desc::text(source).ok_or(ScriptError::plain(-108))?;
        let mut result = Desc::empty();
        let mut running = Running { go_on, reach, stopped: false, busy: false };
        let about = (&raw mut running).expose_provenance() as i32;
        let how = FOR_PEOPLE | if reach == Reach::Nothing { NEVER_ASK } else { MAY_ASK };
        let (Some(active), Some(send)) = (procs::active(), procs::send()) else {
            return Err(ScriptError::plain(-108));
        };
        // SAFETY: the component is open. `running` outlives the script, and
        // the routines are taken back before it goes.
        let error = unsafe {
            let outer = self.running.replace(about);
            let mut error = self.set_procs(active, send, about);
            if error == 0 {
                error = self.do_script(&source.0, how, &mut result.0);
            }
            // This may have run in the `go_on` of another script, which goes
            // on with its own reach, or not at all.
            self.running.set(outer);
            if outer == 0 {
                self.set_procs(ptr::null_mut(), ptr::null_mut(), 0);
            } else if self.set_procs(active, send, outer) != 0 {
                (*ptr::with_exposed_provenance_mut::<Running>(outer as u32 as usize)).stopped = true;
            }
            error
        };
        match error {
            0 => result.into_handle().or_else(|| RawHandle::try_new(0).ok()).ok_or(ScriptError::plain(-108)),
            _ if running.stopped => Err(ScriptError::plain(CANCELED)),
            // errOSAScriptError: the component has the rest.
            -1753 => Err(self.last_error()),
            other => Err(ScriptError::plain(other)),
        }
    }

    fn last_error(&self) -> ScriptError {
        let ask = |what: &[u8; 4], kind: &[u8; 4]| {
            let mut answer = Desc::empty();
            // SAFETY: the component is open; a place for the answer.
            let error = unsafe { self.script_error(u32::from_be_bytes(*what), u32::from_be_bytes(*kind), &mut answer.0) };
            if error == 0 { answer.into_handle() } else { None }
        };
        let number = ask(b"errn", b"long")
            .and_then(|bytes| bytes.with_bytes(|bytes| bytes.try_into().ok().map(i32::from_be_bytes)))
            .unwrap_or(-1753);
        ScriptError { number, message: ask(b"errs", b"TEXT") }
    }

    #[cfg(not(target_arch = "m68k"))]
    unsafe fn set_procs(&self, active: *mut sys::RoutineDescriptor, send: *mut sys::RoutineDescriptor, about: i32) -> i32 {
        match (self.calls.set_active)(self.component, active, about) {
            0 => (self.calls.set_send)(self.component, send, about),
            error => error,
        }
    }

    #[cfg(target_arch = "m68k")]
    unsafe fn set_procs(&self, active: *mut sys::RoutineDescriptor, send: *mut sys::RoutineDescriptor, about: i32) -> i32 {
        match sys::OSASetActiveProc(self.component, active.cast(), about) as i32 {
            0 => sys::OSASetSendProc(self.component, send.cast(), about) as i32,
            error => error,
        }
    }

    unsafe fn do_script(&self, source: &sys::AEDesc, how: i32, result: &mut sys::AEDesc) -> i32 {
        #[cfg(not(target_arch = "m68k"))]
        return (self.calls.do_script)(self.component, source, 0, TEXT, how, result);
        #[cfg(target_arch = "m68k")]
        return sys::OSADoScript(self.component, source, 0, TEXT, how, result) as i32;
    }

    unsafe fn script_error(&self, what: u32, kind: u32, answer: &mut sys::AEDesc) -> i32 {
        #[cfg(not(target_arch = "m68k"))]
        return (self.calls.error)(self.component, what, kind, answer);
        #[cfg(target_arch = "m68k")]
        return sys::OSAScriptError(self.component, what, kind, answer) as i32;
    }
}

impl Drop for Script {
    fn drop(&mut self) {
        // SAFETY: opened by `open`, and no script of it runs.
        unsafe { sys::CloseComponent(self.component) };
    }
}

/// A script that runs, as its routines find it: their last argument.
struct Running<'a> {
    go_on: &'a mut dyn FnMut() -> bool,
    reach: Reach,
    stopped: bool,
    /// `go_on` is running: it may have come here itself.
    busy: bool,
}

impl Running<'_> {
    /// Whether the script may go on.
    ///
    /// # Safety
    ///
    /// `about` is what `run` gave the component, or 0.
    unsafe fn ask(about: i32) -> bool {
        let this: *mut Running = ptr::with_exposed_provenance_mut(about as u32 as usize);
        if this.is_null() || (*this).busy {
            return true;
        }
        if !(*this).stopped {
            #[cfg(feature = "std")]
            crate::events::yield_to_threads();
            (*this).busy = true;
            let go_on = ((*this).go_on)();
            (*this).busy = false;
            // A script that `go_on` ran may have stopped this one.
            (*this).stopped |= !go_on;
        }
        !(*this).stopped
    }
}

/// The script that waits for another program: `AESend`'s idle routine gets no
/// argument of ours.
static WAITING: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);

unsafe extern "pascal" fn on_active(about: i32) -> sys::OSErr {
    if Running::ask(about) { 0 } else { CANCELED as sys::OSErr }
}

unsafe extern "pascal" fn on_idle(event: *mut sys::EventRecord, sleep: *mut i32, _: *mut c_void) -> u8 {
    use core::sync::atomic::Ordering::Relaxed;
    if !event.is_null() {
        crate::main_thread::tell_behind(ptr::null_mut(), event);
    }
    if !sleep.is_null() {
        *sleep = 2;
    }
    // True ends the wait.
    !Running::ask(WAITING.load(Relaxed)) as u8
}

unsafe extern "pascal" fn on_send(
    event: *const sys::AppleEvent,
    reply: *mut sys::AppleEvent,
    mode: i32,
    priority: i16,
    timeout: i32,
    _: *mut c_void,
    filter: *mut c_void,
    about: i32,
) -> sys::OSErr {
    use core::sync::atomic::Ordering::Relaxed;
    let this: *mut Running = ptr::with_exposed_provenance_mut(about as u32 as usize);
    if this.is_null() || (*this).reach == Reach::Nothing && !asks_for_words(event) {
        return PRIVILEGE;
    }
    let Some(idle) = procs::idle() else { return -108 };
    let before = WAITING.swap(about, Relaxed);
    let error = sys::AESend(
        event.cast_mut(),
        reply,
        mode as _,
        priority as _,
        timeout,
        core::mem::transmute_copy(&idle),
        core::mem::transmute_copy(&filter),
    );
    WAITING.store(before, Relaxed);
    if (*this).stopped { CANCELED as sys::OSErr } else { error }
}

/// The routines as the system calls them: made once, and kept.
mod procs {
    use super::*;

    #[cfg(target_arch = "m68k")]
    macro_rules! routine {
        ($name:ident, $about:expr, $routine:expr, $kind:ty) => {
            pub(super) fn $name() -> Option<*mut sys::RoutineDescriptor> {
                // A 68k routine is its address.
                Some($routine as $kind as *mut sys::RoutineDescriptor)
            }
        };
    }

    #[cfg(not(target_arch = "m68k"))]
    macro_rules! routine {
        ($name:ident, $about:expr, $routine:expr, $kind:ty) => {
            pub(super) fn $name() -> Option<*mut sys::RoutineDescriptor> {
                use core::sync::atomic::{AtomicPtr, Ordering::Relaxed};
                static MADE: AtomicPtr<sys::RoutineDescriptor> = AtomicPtr::new(ptr::null_mut());
                const POWERPC: u8 = 1;
                if MADE.load(Relaxed).is_null() {
                    // SAFETY: a routine with the parameters `$about` says.
                    let new = unsafe {
                        sys::NewRoutineDescriptor(core::mem::transmute::<$kind, sys::ProcPtr>($routine), $about as _, POWERPC)
                    };
                    MADE.store(new as *mut sys::RoutineDescriptor, Relaxed);
                }
                Some(MADE.load(Relaxed)).filter(|made| !made.is_null())
            }
        };
    }

    // Pascal's convention: the size of the result from bit 4, and those of
    // the parameters from bit 6, two bits each (1, 2, and 3 for four bytes).
    routine!(active, 2 << 4 | 3 << 6, on_active, unsafe extern "pascal" fn(i32) -> sys::OSErr);
    routine!(
        idle,
        1 << 4 | 3 << 6 | 3 << 8 | 3 << 10,
        on_idle,
        unsafe extern "pascal" fn(*mut sys::EventRecord, *mut i32, *mut c_void) -> u8
    );
    routine!(
        send,
        2 << 4 | 3 << 6 | 3 << 8 | 3 << 10 | 2 << 12 | 3 << 14 | 3 << 16 | 3 << 18 | 3 << 20,
        on_send,
        unsafe extern "pascal" fn(
            *const sys::AppleEvent,
            *mut sys::AppleEvent,
            i32,
            i16,
            i32,
            *mut c_void,
            *mut c_void,
            i32,
        ) -> sys::OSErr
    );
}
