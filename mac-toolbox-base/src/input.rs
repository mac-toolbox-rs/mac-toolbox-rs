//! Moving the pointer, clicking and typing in the user's place, in whatever
//! program is in front (Macs with the Cursor Device Manager: System 7.5 on).
//!
//! A Time Manager task does it, so it goes on while the front program follows
//! the mouse in a menu or a window's title bar and no other program runs.

use crate::sys;
use core::cell::UnsafeCell;
use core::ptr;
use core::sync::atomic::{AtomicU32, AtomicU8, Ordering::Relaxed};

/// Modifier keys, to be added up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers(u8);

impl Modifiers {
    pub const NONE: Self = Self(0);
    pub const COMMAND: Self = Self(1);
    pub const SHIFT: Self = Self(2);
    pub const OPTION: Self = Self(4);
    pub const CONTROL: Self = Self(8);

    pub const fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

/// One thing the pointer or the keyboard does. The next one is done when the
/// Mac has had the time to notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// To a point of the main screen.
    MoveTo { x: i16, y: i16 },
    /// Presses the mouse button, which stays down.
    Press,
    Release,
    /// Holds these modifier keys down from here on, and lets go of others.
    Hold(Modifiers),
    /// A key, down and up. `character` is in MacRoman; 0x1B is Escape, 0x0D
    /// Return, 0x08 Delete, 0x09 Tab, and 0x1C to 0x1F are the arrows left,
    /// right, up and down.
    Key { character: u8 },
    Wait { milliseconds: u16 },
}

const ROOM: usize = 256;

/// The steps to do. One writer at `HEAD` (whoever has the [`Input`]), one
/// reader at `TAIL` (the task).
static STEPS: [AtomicU32; ROOM] = [const { AtomicU32::new(0) }; ROOM];
static HEAD: AtomicU32 = AtomicU32::new(0);
static TAIL: AtomicU32 = AtomicU32::new(0);
/// The writer wants everything before `CANCEL_TO` to end; the task answers
/// with 0.
static CANCEL: AtomicU32 = AtomicU32::new(0);
/// `HEAD` as it was at the last `cancel`: the steps from there on are new.
static CANCEL_TO: AtomicU32 = AtomicU32::new(0);
/// What the user would have to let go of: bit 0 the button, the modifiers
/// from bit 8.
static DOWN: AtomicU32 = AtomicU32::new(0);
/// How often the task has waited for the step at `TAIL`, plus one; 0 before
/// the step is done. The task's own.
static WAITED: AtomicU32 = AtomicU32::new(0);
/// 1: the task is installed. 2: it was.
static STATE: AtomicU8 = AtomicU8::new(0);

/// The task comes by this often, in milliseconds.
const PACE: u32 = 10;

// An interrupt sees these in the order they are written: on 68k only
// volatile accesses keep it (see `aio::irq`), on PowerPC sequentially
// consistent ones.
fn get(from: &AtomicU32) -> u32 {
    #[cfg(target_arch = "m68k")]
    // SAFETY: the value's own address; an aligned load of a 68k Mac is whole.
    return unsafe { from.as_ptr().read_volatile() };
    #[cfg(not(target_arch = "m68k"))]
    from.load(core::sync::atomic::Ordering::SeqCst)
}

fn put(to: &AtomicU32, value: u32) {
    #[cfg(target_arch = "m68k")]
    // SAFETY: as in `get`.
    unsafe {
        to.as_ptr().write_volatile(value)
    };
    #[cfg(not(target_arch = "m68k"))]
    to.store(value, core::sync::atomic::Ordering::SeqCst)
}

impl Step {
    // The kind in the top 4 bits, then two numbers of 14 bits.
    fn pack(self) -> u32 {
        let of = |kind: u32, a: u32, b: u32| kind << 28 | (a & 0x3FFF) << 14 | b & 0x3FFF;
        match self {
            Step::MoveTo { x, y } => of(1, x.clamp(0, 0x3FFF) as u32, y.clamp(0, 0x3FFF) as u32),
            Step::Press => of(2, 0, 0),
            Step::Release => of(3, 0, 0),
            Step::Hold(keys) => of(4, 0, keys.0 as u32),
            Step::Key { character } => of(5, 0, character as u32),
            Step::Wait { milliseconds } => 6 << 28 | milliseconds as u32,
        }
    }
}

/// The pointer and the keyboard of this Mac.
///
/// There is one for a program. It can go to another thread, and works from
/// there on Mac OS 9 whatever the main thread does.
///
/// The task ends with the program, through a hook of
/// [`processes::at_exit`](crate::processes::at_exit). A panic in a std
/// program without the feature `panic_alert` runs no hooks: on System 7 the
/// task then goes on in memory that is no longer the program's (Mac OS 9
/// ends it). Use that feature.
///
/// ```rust,ignore
/// let mut input = Input::new().ok_or("no pointer to move")?;
/// input.push(Step::MoveTo { x: 20, y: 10 });
/// input.push(Step::Press);
/// input.push(Step::Release);
/// ```
#[must_use = "it is given out once"]
pub struct Input(());

impl Input {
    /// Main thread. `None` on a Mac without the Cursor Device Manager or
    /// without a mouse, when the program has had it before, and when it has
    /// as many exit hooks as there is room for: the task needs one.
    pub fn new() -> Option<Self> {
        crate::main_thread::assert_main("input::Input::new");
        if STATE.load(Relaxed) != 0 || !crate::compat::trap_available(CURSOR_DEVICES) {
            return None;
        }
        // The task makes no call that a Macintosh with this manager lacks.
        // SAFETY: the main thread, before the task is there.
        unsafe {
            device::find()?;
            let task = TASK.0.get();
            (*task).tmAddr = task_proc()?;
            // Before the task: without it nothing would end it. (The hook
            // does nothing while `STATE` is 0.)
            if !crate::processes::try_at_exit(stop) {
                return None;
            }
            sys::InsTime(task.cast());
            sys::PrimeTime(task.cast(), PACE as _);
        }
        STATE.store(1, Relaxed);
        Some(Input(()))
    }

    /// Puts a step after the others; it is done within a few hundredths of a
    /// second when there is none. `false` when 255 wait already.
    pub fn push(&mut self, step: Step) -> bool {
        let head = get(&HEAD);
        if head.wrapping_sub(get(&TAIL)) >= ROOM as u32 - 1 {
            return false;
        }
        put(&STEPS[head as usize % ROOM], step.pack());
        put(&HEAD, head.wrapping_add(1));
        true
    }

    /// Whether every step has been done.
    pub fn is_idle(&self) -> bool {
        get(&CANCEL) == 0 && get(&HEAD) == get(&TAIL)
    }

    /// Forgets the steps that wait, and lets go of the button and the keys.
    /// Steps pushed after this are done.
    pub fn cancel(&mut self) {
        put(&CANCEL_TO, get(&HEAD));
        put(&CANCEL, 1);
    }

    /// Where the pointer is on the main screen. A place it was not moved to
    /// says that the user has taken the mouse.
    pub fn pointer(&self) -> (i16, i16) {
        // RawMouse. SAFETY: a global of the system, read at once.
        let at = unsafe { ptr::with_exposed_provenance::<u32>(0x82C).read_volatile() };
        (at as i16, (at >> 16) as i16)
    }
}

/// The exit hook: the task must not outlive the program.
fn stop() {
    if STATE.load(Relaxed) == 1 {
        STATE.store(2, Relaxed);
        // SAFETY: installed, and nothing primes it after this. Then the task
        // no longer runs, so its part can be done here.
        unsafe {
            sys::RmvTime(TASK.0.get().cast());
            let_go();
        }
    }
}

struct TaskCell(UnsafeCell<sys::TMTask>);
// SAFETY: written before the task is installed, then the Time Manager's.
unsafe impl Sync for TaskCell {}
static TASK: TaskCell = TaskCell(UnsafeCell::new(sys::TMTask {
    qLink: ptr::null_mut(),
    qType: 0,
    tmAddr: None,
    tmCount: 0,
    tmWakeUp: 0,
    tmReserved: 0,
}));

/// The task, at interrupt level: a step when there is one, and again.
#[no_mangle]
extern "C" fn mtb_input_task() {
    // SAFETY: what `step` and `let_go` call is for interrupts (the Cursor
    // Device Manager is called from the mouse's own, `PostEvent` by drivers);
    // the task is installed.
    unsafe {
        if get(&CANCEL) != 0 {
            let_go();
            put(&TAIL, get(&CANCEL_TO));
            WAITED.store(0, Relaxed);
            put(&CANCEL, 0);
        } else {
            let tail = get(&TAIL);
            if tail != get(&HEAD) {
                let done = step(get(&STEPS[tail as usize % ROOM]), WAITED.load(Relaxed) * PACE);
                WAITED.store(if done { 0 } else { WAITED.load(Relaxed) + 1 }, Relaxed);
                if done {
                    put(&TAIL, tail.wrapping_add(1));
                }
            }
        }
        sys::PrimeTime(TASK.0.get().cast(), PACE as _);
    }
}

/// Begins the step when `waited` is 0; `true` when the next one can come.
unsafe fn step(step: u32, waited: u32) -> bool {
    let (kind, a, b) = (step >> 28, step >> 14 & 0x3FFF, step & 0x3FFF);
    let begins = waited == 0;
    match kind {
        1 => {
            if begins {
                device::move_to(a as i32, b as i32);
            }
            // Programs see it from the next vertical retrace on.
            waited >= 40
        }
        2 | 3 => {
            if begins {
                let down = kind == 2;
                put(&DOWN, get(&DOWN) & !1 | down as u32);
                device::button(down);
            }
            waited >= 40
        }
        4 => {
            if begins {
                hold(b as u8);
            }
            waited >= 20
        }
        5 => {
            // The system's queue has room for about 20 events, and loses the
            // oldest. A program that is busy gets its time.
            if key_waits() && waited < 3000 {
                // Not begun: `waited` counts on.
                return false;
            }
            key(b as u8);
            true
        }
        6 => waited >= step & 0xFFFF,
        _ => true,
    }
}

unsafe fn let_go() {
    if get(&DOWN) & 1 != 0 {
        device::button(false);
    }
    if get(&DOWN) >> 8 != 0 {
        hold(0);
    }
    put(&DOWN, 0);
}

/// Holds these modifiers down, as the map of the keys that are down has it:
/// the system takes an event's modifiers from there.
unsafe fn hold(keys: u8) {
    // KeyMap, whose bit n is that of the key n; the codes of the command,
    // shift, option and control keys.
    let map: *mut u8 = ptr::with_exposed_provenance_mut(0x174);
    let before = (get(&DOWN) >> 8) as u8;
    for (bit, code) in [0x37u8, 0x38, 0x3A, 0x3B].into_iter().enumerate() {
        let (byte, mask) = (map.add(code as usize / 8), 1u8 << (code % 8));
        let now = byte.read_volatile();
        if keys >> bit & 1 != 0 {
            byte.write_volatile(now | mask);
        } else if before >> bit & 1 != 0 {
            byte.write_volatile(now & !mask);
        }
    }
    put(&DOWN, get(&DOWN) & 0xFF | (keys as u32) << 8);
}

/// Whether no program has taken the last key yet.
unsafe fn key_waits() -> bool {
    const KEY_DOWN: i16 = 3;
    let mut at = (*sys::GetEvQHdr()).qHead as *const sys::EvQEl;
    // A driver may add one meanwhile: the elements stay in their places, and
    // there are fewer than this.
    for _ in 0..64 {
        if at.is_null() {
            return false;
        }
        if (*at).evtQWhat == KEY_DOWN {
            return true;
        }
        at = (*at).qLink as *const sys::EvQEl;
    }
    false
}

unsafe fn key(character: u8) {
    const KEY_DOWN: i16 = 3;
    const KEY_UP: i16 = 4;
    let keys = (get(&DOWN) >> 8) as u8;
    // cmdKey, shiftKey, optionKey, controlKey: the bits 8, 9, 11 and 12.
    let modifiers = (keys & 3) as i16 * 0x100 | (keys >> 2 & 3) as i16 * 0x800;
    let message = (code_of(character) as i32) << 8 | character as i32;
    for what in [KEY_DOWN, KEY_UP] {
        let mut event: sys::EvQElPtr = ptr::null_mut();
        if sys::PPostEvent(what, message, &mut event) == 0 && !event.is_null() {
            let place = &raw mut (*event).evtQModifiers;
            place.write_unaligned(place.read_unaligned() | modifiers);
        }
    }
}

/// The key that has this character on a U.S. keyboard; 0 for one that takes
/// more than a key. Programs go by the character, but for a few.
fn code_of(character: u8) -> u8 {
    // From the space on, and the letters' capitals with them.
    const CODES: [u8; 64] = [
        49, 18, 39, 20, 21, 23, 26, 39, 25, 29, 28, 24, 43, 27, 47, 44, // space to /
        29, 18, 19, 20, 21, 23, 22, 26, 28, 25, 41, 41, 43, 24, 47, 44, // 0 to ?
        19, 0, 11, 8, 2, 14, 3, 5, 4, 34, 38, 40, 37, 46, 45, 31, // @ to O
        35, 12, 15, 1, 17, 32, 9, 13, 7, 16, 6, 33, 42, 30, 22, 27, // P to _
    ];
    match character {
        0x03 => 0x4C,
        0x08 => 0x33,
        0x09 => 0x30,
        0x0D => 0x24,
        0x1B => 0x35,
        0x1C..=0x1F => [0x7B, 0x7C, 0x7E, 0x7D][character as usize - 0x1C],
        0x01 => 0x73,
        0x04 => 0x77,
        0x0B => 0x74,
        0x0C => 0x79,
        0x7F => 0x75,
        b'`' | b'~' => 50,
        b' '..=b'_' => CODES[character as usize - 32],
        b'a'..=b'}' => CODES[character as usize - 64],
        _ => 0,
    }
}

const CURSOR_DEVICES: u16 = 0xAADB;

/// The Cursor Device Manager.
mod device {
    use super::*;
    use core::sync::atomic::AtomicPtr;

    /// The first pointing device: its calls move the one pointer there is.
    static DEVICE: AtomicPtr<sys::CursorDevice> = AtomicPtr::new(ptr::null_mut());

    pub(super) unsafe fn find() -> Option<()> {
        #[cfg(not(target_arch = "m68k"))]
        {
            const TOOLBOX: i8 = 1;
            let trap = sys::NGetTrapAddress(CURSOR_DEVICES, TOOLBOX as _);
            TRAP.store(core::mem::transmute::<sys::ProcPtr, *mut sys::RoutineDescriptor>(trap), Relaxed);
        }
        let mut first: sys::CursorDevicePtr = ptr::null_mut();
        if next(&mut first) != 0 || first.is_null() {
            return None;
        }
        DEVICE.store(first, Relaxed);
        Some(())
    }

    pub(super) unsafe fn move_to(x: i32, y: i32) {
        let device = DEVICE.load(Relaxed);
        #[cfg(target_arch = "m68k")]
        sys::CursorDeviceMoveTo(device, x, y);
        #[cfg(not(target_arch = "m68k"))]
        sys::CallUniversalProc(TRAP.load(Relaxed), about(3), 1i32, device, x, y);
    }

    pub(super) unsafe fn button(down: bool) {
        let device = DEVICE.load(Relaxed);
        #[cfg(target_arch = "m68k")]
        if down { sys::CursorDeviceButtonDown(device) } else { sys::CursorDeviceButtonUp(device) };
        #[cfg(not(target_arch = "m68k"))]
        sys::CallUniversalProc(TRAP.load(Relaxed), about(1), if down { 4i32 } else { 5 }, device);
    }

    unsafe fn next(device: &mut sys::CursorDevicePtr) -> i16 {
        #[cfg(target_arch = "m68k")]
        return sys::CursorDeviceNextDevice(device);
        #[cfg(not(target_arch = "m68k"))]
        return sys::CallUniversalProc(TRAP.load(Relaxed), about(1), 11i32, device as *mut sys::CursorDevicePtr) as i16;
    }

    // The bindings have these calls for 68k programs only: InterfaceLib's
    // were wrong, and Apple gave out glue code instead. The trap itself is
    // right on every Mac.
    #[cfg(not(target_arch = "m68k"))]
    static TRAP: AtomicPtr<sys::RoutineDescriptor> = AtomicPtr::new(ptr::null_mut());

    /// The trap's kind of call (the selector in D0, the parameters on the
    /// stack as Pascal has them, a result of two bytes), with this many
    /// parameters of four bytes.
    #[cfg(not(target_arch = "m68k"))]
    fn about(parameters: u32) -> sys::ProcInfoType {
        const D0_DISPATCHED_PASCAL: u32 = 8;
        let mut about = D0_DISPATCHED_PASCAL | 2 << 4 | 3 << 6;
        for at in 0..parameters {
            about |= 3 << (8 + 2 * at);
        }
        about as _
    }
}

#[cfg(target_arch = "m68k")]
unsafe fn task_proc() -> Option<sys::ProcPtr> {
    // As in `aio::tm`: the Time Manager saves the registers that a C function
    // may change, and this one reads no argument.
    Some(Some(core::mem::transmute::<extern "C" fn(), unsafe extern "C" fn() -> core::ffi::c_long>(mtb_input_task)))
}

#[cfg(not(target_arch = "m68k"))]
unsafe fn task_proc() -> Option<sys::ProcPtr> {
    extern "C" fn task(_: *mut sys::TMTask) {
        mtb_input_task()
    }
    // uppTimerProcInfo: the task's record in A1. Made once: `Input::new`
    // comes here once.
    const PROC_INFO: sys::ProcInfoType = 0xB802;
    let upp = sys::NewRoutineDescriptor(core::mem::transmute::<extern "C" fn(*mut sys::TMTask), sys::ProcPtr>(task), PROC_INFO, 1);
    if upp.is_null() { None } else { Some(core::mem::transmute::<sys::UniversalProcPtr, sys::ProcPtr>(upp)) }
}
