//! Looking at resources: the ones in the application's file, by type and ID
//! or by name, with their sizes, names and contents.
//!
//! Most programs never need this: windows, menus, dialogs and strings are
//! made from their resources by the calls for those things. This module is
//! for a program's own resource types, and for looking at what a file holds.
//!
//! ```rust,ignore
//! use mac_toolbox_core::resources::{self, ResType, Resource};
//!
//! // Everything in the application's own file
//! for kind in resources::types() {
//!     for resource in resources::of_type(kind) {
//!         let info = resource.info();
//!         println!("{} {} {} bytes", info.res_type, info.id, resource.size());
//!     }
//! }
//!
//! // One resource, and two bytes of it
//! if let Some(dialog) = Resource::get(ResType::new(b"DLOG"), 128) {
//!     let items = dialog.with_data(|bytes| i16::from_be_bytes([bytes[18], bytes[19]]));
//! }
//! ```

use crate::strings::{pstr, Pstr255};
use crate::sys;
use core::fmt;

/// A resource type: four characters, such as `WIND` or `STR#`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ResType(pub u32);

impl ResType {
    /// The type with these four characters: `ResType::new(b"MENU")`.
    #[inline]
    pub const fn new(code: &[u8; 4]) -> Self {
        Self(u32::from_be_bytes(*code))
    }

    /// The four characters.
    #[inline]
    pub const fn bytes(self) -> [u8; 4] {
        self.0.to_be_bytes()
    }

    /// The type as the number the Resource Manager uses.
    #[inline]
    pub const fn code(self) -> u32 {
        self.0
    }
}

impl fmt::Display for ResType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use fmt::Write;
        for byte in self.bytes() {
            // Types are nearly always ASCII; anything else shows as "?".
            f.write_char(if (0x20..0x7F).contains(&byte) { byte as char } else { '?' })?;
        }
        Ok(())
    }
}

impl fmt::Debug for ResType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ResType({})", self)
    }
}

/// What the Resource Manager knows about a resource besides its contents.
#[derive(Clone, Copy, Debug)]
pub struct ResourceInfo {
    /// The resource's ID.
    pub id: i16,
    /// Its type.
    pub res_type: ResType,
    /// Its name; empty when it has none.
    pub name: Pstr255,
}

/// A resource the Resource Manager has found.
///
/// This refers to the resource; it does not own it. The Resource Manager
/// keeps a resource until its file is closed, which for the application's own
/// file is when the program ends, and for a [`ResFile`] when the last
/// `ResFile` of it goes.
///
/// **A resource whose file has been closed** (or that [`ResFile::add`]
/// replaced) is gone: its handle was disposed of by the Resource Manager.
/// Such a `Resource` reads as empty: [`with_data`](Self::with_data) gives no
/// bytes, [`size`](Self::size) 0, [`info`](Self::info) ID 0 with type 0 and
/// no name, [`attrs`](Self::attrs) 0. The check is cheap: each `Resource`
/// remembers how many times resources had been disposed of when it was
/// found, and the file it came from; only after that count has changed does
/// it look itself up in the open files' maps (`HomeResFile`; no memory is
/// read through the old handle), and it is used only if its handle is still
/// in the same file, and that file has stayed open since (a file opened
/// later may get the same reference number, and the Memory Manager may give
/// the old handle's master pointer to one of its resources).
///
/// **While [`with_data`](Self::with_data) lends the bytes** they stay: a
/// [`ResFile`] dropped or closed inside the closure is closed when the last
/// `with_data` returns (its changes are written at once), and
/// [`ResFile::add`] that replaces the resource being read takes it out of
/// the file at once and disposes of it when the borrow ends.
///
/// **Loading** (`get`, `get_named`, `get_in_current_file`, the iterators,
/// and `with_data` of a purged resource) is an allocation the program asks
/// for: in the low-space state (`mem::low_space`) it is refused (`None`, or
/// no bytes), and it never takes the memory reserve.
#[derive(Clone, Copy, Debug)]
pub struct Resource {
    handle: sys::Handle,
    /// `CLOSED` when it was found.
    epoch: u32,
    /// Its file's reference number when it was found (`HomeResFile`).
    file: i16,
    /// Its type and ID when it was found (`GetResInfo`).
    code: u32,
    id: i16,
}

impl PartialEq for Resource {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.handle == other.handle
    }
}
impl Eq for Resource {}

/// How many times the Resource Manager has disposed of resources that a
/// `Resource` may refer to: a resource file closed by `ResFile`, a resource
/// replaced by `ResFile::add`. Main thread only.
static mut CLOSED: u32 = 0;

/// The current `CLOSED`.
#[inline]
fn closed_epoch() -> u32 {
    // Safety: main thread; a plain read.
    unsafe { core::ptr::read(core::ptr::addr_of!(CLOSED)) }
}

/// Called after the Resource Manager disposed of resources (a file closed,
/// a resource replaced): every `Resource` found before checks that it still
/// exists before it is read.
#[inline]
pub(crate) fn resources_disposed() {
    // Safety: main thread.
    unsafe { *core::ptr::addr_of_mut!(CLOSED) = closed_epoch().wrapping_add(1) };
}

/// The resources whose bytes `with_data` is lending (innermost last), each
/// with whether `ResFile::add` replaced it meanwhile (it is disposed of when
/// the last borrow of it ends). Main thread only.
const MAX_BORROWS: usize = 8;
static mut BORROWED: [(usize, bool); MAX_BORROWS] = [(0, false); MAX_BORROWS];
/// How many of `BORROWED` are in use.
static mut BORROWS: usize = 0;

/// `BORROWED[..BORROWS]`, on the main thread (every caller is).
#[inline]
fn borrowed() -> &'static mut [(usize, bool)] {
    // Safety: main thread, one call at a time; no reference outlives its
    // caller (the closure of `with_data` runs between two calls).
    unsafe {
        let count = core::ptr::read(core::ptr::addr_of!(BORROWS));
        let all: &'static mut [(usize, bool); MAX_BORROWS] = &mut *core::ptr::addr_of_mut!(BORROWED);
        &mut all[..count]
    }
}

/// True while a `with_data` closure runs: a `ResFile` closed then is closed
/// when the borrow ends.
#[inline]
pub(crate) fn borrowing() -> bool {
    !borrowed().is_empty()
}

/// For `ResFile::add` after it took `old` out of its file: true when `old`
/// is being lent (its disposal then waits for the end of the borrow).
#[inline]
pub(crate) fn defer_dispose(old: sys::Handle) -> bool {
    let mut lent = false;
    for slot in borrowed().iter_mut() {
        if slot.0 == old as usize {
            slot.1 = true;
            lent = true;
        }
    }
    lent
}

/// The type and ID of a resource handle (`GetResInfo`); `(0, 0)` when it is
/// not one. Reads the resource map only.
#[inline]
fn res_type_id(handle: sys::Handle) -> (u32, i16) {
    let mut id = 0i16;
    let mut code: sys::ResType = 0;
    let mut name = Pstr255::new();
    unsafe {
        sys::GetResInfo(handle, &mut id, &mut code, name.as_mut_ptr());
        if sys::ResError() != 0 {
            return (0, 0);
        }
    }
    (code, id)
}

/// One borrow of a resource's bytes by `with_data`; locks it, and when it
/// ends puts its state back (or disposes of it, when `add` replaced it and
/// no outer borrow has it), then, at the end of the outermost one, closes
/// the files dropped meanwhile.
struct Borrow {
    handle: sys::Handle,
    state: i8,
}

impl Borrow {
    /// `None` when `MAX_BORROWS` are lent already.
    #[inline]
    fn new(handle: sys::Handle) -> Option<Self> {
        unsafe {
            let count = core::ptr::read(core::ptr::addr_of!(BORROWS));
            if count == MAX_BORROWS {
                return None;
            }
            (*core::ptr::addr_of_mut!(BORROWED))[count] = (handle as usize, false);
            *core::ptr::addr_of_mut!(BORROWS) = count + 1;
            let state = crate::compat::h_get_state(handle);
            sys::HLock(handle);
            Some(Borrow { handle, state })
        }
    }
}

impl Drop for Borrow {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            let count = core::ptr::read(core::ptr::addr_of!(BORROWS)) - 1;
            *core::ptr::addr_of_mut!(BORROWS) = count;
            let replaced = (*core::ptr::addr_of!(BORROWED))[count].1;
            if !replaced {
                // Only the lock is put back: the Toolbox may have changed
                // the other flags meanwhile, and they are its own (the Menu
                // Manager's `HNoPurge` of a menu read in the closure must
                // stay, or the menu could be purged under it).
                crate::compat::h_restore_lock(self.handle, self.state);
            } else if !borrowed().iter().any(|slot| slot.0 == self.handle as usize) {
                sys::DisposeHandle(self.handle);
            }
            if count == 0 {
                res_file_impls::close_deferred();
            }
        }
    }
}

impl Resource {
    #[inline]
    fn found(handle: sys::Handle) -> Option<Self> {
        if handle.is_null() {
            None
        } else {
            let (code, id) = res_type_id(handle);
            Some(Self { handle, epoch: closed_epoch(), file: unsafe { sys::HomeResFile(handle) }, code, id })
        }
    }

    /// True while the resource still exists: its handle is still in its
    /// file's map, as the same type and ID, and that file was not closed
    /// (and another opened with its reference number) since. The Toolbox
    /// itself releases resources (the 64K and 128K ROMs' `GetNewWindow`
    /// releases the `WIND` it read; `DetachResource` takes one out of its
    /// map), and the Memory Manager may then give the old master pointer to
    /// another handle: so the map is asked every time, and no memory is read
    /// through the handle before it answers.
    #[inline]
    fn live(&self) -> bool {
        unsafe {
            if sys::HomeResFile(self.handle) != self.file || sys::ResError() != 0 {
                return false;
            }
        }
        res_type_id(self.handle) == (self.code, self.id)
            && (self.epoch == closed_epoch() || res_file_impls::opened_since(self.file) <= self.epoch)
    }

    /// A Resource Manager call that loads a resource for the program:
    /// refused in the low-space state, never given the reserve.
    #[inline]
    fn load(f: impl FnOnce() -> sys::Handle) -> sys::Handle {
        crate::mem::program_alloc(core::ptr::null_mut(), f)
    }

    /// The resource of this type and ID, looked for in every open resource
    /// file: the application's first, then the System's. `None` also when
    /// it cannot be loaded (no memory; the low-space state).
    #[inline]
    pub fn get(res_type: ResType, id: i16) -> Option<Self> {
        crate::main_thread::assert_main("resources::Resource::get");
        Self::found(Self::load(|| unsafe { sys::GetResource(res_type.0, id) }))
    }

    /// The resource of this type and ID in the current resource file only,
    /// which is the application's own unless the program has opened another.
    #[inline]
    pub fn get_in_current_file(res_type: ResType, id: i16) -> Option<Self> {
        crate::main_thread::assert_main("resources::Resource::get_in_current_file");
        if crate::compat::is_64k_rom() {
            // No Get1Resource (A81F) on the 64K ROM: the whole chain, then
            // kept only if it came from the current file.
            return Self::found(Self::load(|| unsafe { sys::GetResource(res_type.0, id) })).filter(Resource::in_current_file);
        }
        Self::found(Self::load(|| unsafe { sys::Get1Resource(res_type.0, id) }))
    }

    /// True when the resource came from the current resource file. The
    /// System file is named both by its reference number (`SysMap`) and by
    /// 0 (which `HomeResFile` can give on the 64K ROM).
    #[inline]
    fn in_current_file(&self) -> bool {
        unsafe {
            let (home, current) = (sys::HomeResFile(self.handle), sys::CurResFile());
            let system = |file: i16| file == 0 || file == sys::LMGetSysMap();
            home == current || (system(home) && system(current))
        }
    }

    /// The resource of this type with this name.
    #[inline]
    pub fn get_named(res_type: ResType, name: &pstr) -> Option<Self> {
        crate::main_thread::assert_main("resources::Resource::get_named");
        Self::found(Self::load(|| unsafe { sys::GetNamedResource(res_type.0, name.as_ptr()) }))
    }

    /// The resource's ID, type and name (ID 0, type 0 and no name for a
    /// resource that is gone).
    pub fn info(&self) -> ResourceInfo {
        let mut id = 0i16;
        let mut code: sys::ResType = 0;
        let mut name = Pstr255::new();
        if self.live() {
            unsafe { sys::GetResInfo(self.handle, &mut id, &mut code, name.as_mut_ptr()) };
        }
        ResourceInfo { id, res_type: ResType(code), name }
    }

    /// The resource's attribute bits (see [`attrs`]); 0 for a resource
    /// that is gone.
    #[inline]
    pub fn attrs(&self) -> u8 {
        if !self.live() {
            return 0;
        }
        (unsafe { sys::GetResAttrs(self.handle) } & 0xFF) as u8
    }

    /// The size of the resource's contents in bytes.
    pub fn size(&self) -> usize {
        self.with_data(|bytes| bytes.len())
    }

    /// Calls `f` with the resource's contents.
    ///
    /// The contents are read from the file if they are not in memory, and
    /// kept from moving while `f` runs. A resource that cannot be read (no
    /// memory to load it again, the low-space state) or that is gone (its
    /// file closed) is given as no bytes at all, as is one read inside 8
    /// `with_data` closures already.
    ///
    /// The bytes stay while `f` runs, whatever it does with the framework:
    /// a [`ResFile`] closed in `f` is closed when the last `with_data`
    /// returns, and a [`ResFile::add`] that replaces this resource leaves
    /// these bytes as they were (they are disposed of afterwards).
    pub fn with_data<R>(&self, f: impl FnOnce(&[u8]) -> R) -> R {
        if !self.live() || !self.loaded() {
            return f(&[]);
        }
        let Some(_borrow) = Borrow::new(self.handle) else { return f(&[]) };
        unsafe {
            let size = sys::GetHandleSize(self.handle).max(0) as usize;
            f(core::slice::from_raw_parts(*self.handle as *const u8, size))
        }
    }

    /// Loads the resource if it was purged (`LoadResource`, an allocation
    /// of the program's: refused in the low-space state); true when it is in
    /// memory. The caller has checked that it is live.
    #[inline]
    fn loaded(&self) -> bool {
        unsafe {
            if (*self.handle).is_null() {
                Self::load(|| {
                    sys::LoadResource(self.handle);
                    self.handle
                });
            }
            !(*self.handle).is_null()
        }
    }

    /// The Memory Manager handle of the resource, for calls this crate does
    /// not wrap. Using it needs `unsafe`: it is valid only while the
    /// resource's file is open.
    #[inline]
    pub fn as_raw(&self) -> sys::Handle {
        self.handle
    }
}

/// Resource attribute bits, as [`Resource::attrs`] returns them.
pub mod attrs {
    /// Loaded into the system heap.
    pub const SYS_HEAP: u8 = 0x40;
    /// May be purged from memory when room is needed.
    pub const PURGEABLE: u8 = 0x20;
    /// Kept from moving in memory.
    pub const LOCKED: u8 = 0x10;
    /// May not be changed.
    pub const PROTECTED: u8 = 0x08;
    /// Loaded when its file is opened.
    pub const PRELOAD: u8 = 0x04;
    /// Changed since it was read.
    pub const CHANGED: u8 = 0x02;
}

/// The resource types in the current resource file, which is the
/// application's own unless the program has opened another.
#[inline]
pub fn types() -> Types {
    crate::main_thread::assert_main("resources::types");
    // The 64K ROM has no Count1Types (A81C): every open file's types, each
    // kept only if the current file has a resource of it (see `next`).
    let count = unsafe { if crate::compat::is_64k_rom() { sys::CountTypes() } else { sys::Count1Types() } };
    Types { _main_only: crate::main_thread::MainThreadOnly, next: 1, count }
}

/// The resources of one type in the current resource file.
#[inline]
pub fn of_type(res_type: ResType) -> Resources {
    crate::main_thread::assert_main("resources::of_type");
    // The 64K ROM has no Count1Resources (A80D): every open file's, each
    // kept only if it is in the current file (see `next`).
    let count = unsafe {
        if crate::compat::is_64k_rom() { sys::CountResources(res_type.0) } else { sys::Count1Resources(res_type.0) }
    };
    Resources { _main_only: crate::main_thread::MainThreadOnly, res_type, next: 1, count }
}

/// The error code of the last Resource Manager call; 0 when it succeeded.
#[inline]
pub fn last_error() -> i16 {
    crate::main_thread::assert_main("resources::last_error");
    unsafe { sys::ResError() }
}

/// One string of a string list (`STR#`) resource. `index` counts from 1.
/// The string is empty if there is no such list or no such string.
pub fn string_from_list(list_id: i16, index: i16) -> Pstr255 {
    crate::main_thread::assert_main("resources::string_from_list");
    let mut s = Pstr255::new();
    // Loads the list: the program's allocation (refused in the low-space
    // state: the string is then empty).
    crate::mem::program_alloc((), || unsafe { sys::GetIndString(s.as_mut_ptr(), list_id, index) });
    s
}

/// Iterator over resource types; see [`types`].
#[derive(Clone, Debug)]
pub struct Types {
    _main_only: crate::main_thread::MainThreadOnly,
    next: i16,
    count: i16,
}

impl Iterator for Types {
    type Item = ResType;

    fn next(&mut self) -> Option<ResType> {
        while self.next <= self.count {
            let mut code: sys::ResType = 0;
            if crate::compat::is_64k_rom() {
                unsafe { sys::GetIndType(&mut code, self.next) };
                self.next += 1;
                if !current_file_has_type(code) {
                    continue;
                }
            } else {
                unsafe { sys::Get1IndType(&mut code, self.next) };
                self.next += 1;
            }
            return Some(ResType(code));
        }
        None
    }
}

/// On the 64K ROM: does the current resource file have a resource of `code`?
#[inline]
fn current_file_has_type(code: sys::ResType) -> bool {
    unsafe {
        let current = sys::CurResFile();
        let count = sys::CountResources(code);
        for index in 1..=count {
            let h = look_up(|| sys::GetIndResource(code, index));
            if !h.is_null() && sys::HomeResFile(h) == current {
                return true;
            }
        }
        false
    }
}

/// A resource looked up without loading it (`SetResLoad(false)`, for the
/// 64K ROM, which has no `Get1` calls): the Resource Manager makes an empty
/// handle for it, so this is an allocation of the program's (refused in the
/// low-space state, never given the reserve), and on the 64K ROM it is
/// tried only where the ROM's unchecked block fits
/// (`mem::__room_to_look_up`). Null when it cannot be looked up.
#[inline]
fn look_up(f: impl FnOnce() -> sys::Handle) -> sys::Handle {
    Resource::load(|| unsafe {
        if !crate::mem::__room_to_look_up() {
            return core::ptr::null_mut();
        }
        sys::SetResLoad(0);
        let handle = f();
        sys::SetResLoad(1);
        handle
    })
}

/// Iterator over the resources of a type; see [`of_type`].
#[derive(Clone, Debug)]
pub struct Resources {
    _main_only: crate::main_thread::MainThreadOnly,
    res_type: ResType,
    next: i16,
    count: i16,
}

impl Iterator for Resources {
    type Item = Resource;

    fn next(&mut self) -> Option<Resource> {
        // One the Resource Manager cannot give (out of memory, say) is passed over.
        while self.next <= self.count {
            let handle = unsafe {
                if crate::compat::is_64k_rom() {
                    // No Get1IndResource (A80E): look without loading, and
                    // load only one of the current file.
                    let h = look_up(|| sys::GetIndResource(self.res_type.0, self.next));
                    if h.is_null() || sys::HomeResFile(h) != sys::CurResFile() {
                        core::ptr::null_mut()
                    } else {
                        Resource::load(|| {
                            sys::LoadResource(h);
                            h
                        })
                    }
                } else {
                    Resource::load(|| sys::Get1IndResource(self.res_type.0, self.next))
                }
            };
            self.next += 1;
            if let Some(resource) = Resource::found(handle) {
                return Some(resource);
            }
        }
        None
    }
}

// ============================================================================
// Toolbox interop (see the crate's docs): a resource's data as std's types.
// ============================================================================

// In a module of their own: an `impl` written straight in this module would
// come before the impls that macros and derives make in the order the
// compiler numbers them, and change their symbols in every program (a no_std
// program's binary must not change).
#[cfg(feature = "std")]
mod interop_impls {
    use super::*;

    impl Resource {
        /// A copy of the resource's data, for std's side (a worker thread can
        /// take it; the resource itself stays on the main thread).
        #[inline]
        pub fn to_vec(&self) -> std::vec::Vec<u8> {
            self.with_data(|data| data.to_vec())
        }
    }
}

// ============================================================================
// A resource's data in a handle of the program's own, to lock, lend or pin
// (see mac-toolbox-base's `handle::Locked`). In a module of its own, at the
// end, as above.
// ============================================================================

mod handle_impls {
    use super::*;
    use crate::handle::RawHandle;

    impl Resource {
        /// A copy of the resource's data in a new handle that the program
        /// owns: from temporary memory where the system has it and has room,
        /// otherwise from the application heap
        /// ([`RawHandle::try_new_large`]). `None` when the data cannot be
        /// loaded or there is no memory for the copy. Main thread only.
        ///
        /// This is how a resource's data goes to threads: lend the copy
        /// (`lock_high()`, for `std::thread::scope` workers) or pin it (`pin()`,
        /// feature `std`), which the borrow checker guards as for any other
        /// handle. The resource's own handle is never lent: the Resource
        /// Manager owns it, `Resource` is `Copy`, and the Toolbox and other
        /// code may lock and unlock it, so no guard over it could keep it
        /// from moving.
        #[inline]
        pub fn to_handle(&self) -> Option<RawHandle> {
            crate::main_thread::assert_main("resources::Resource::to_handle");
            if !self.live() || !self.loaded() {
                return None;
            }
            let size = unsafe { sys::GetHandleSize(self.handle) }.max(0) as usize;
            // Allocated before the resource is locked, so the copy does not
            // land below a locked block.
            let mut copy = RawHandle::try_new_large(size).ok()?;
            // `with_data` loads the resource again if the allocation purged
            // it; a size that changed meanwhile is not copied.
            let same = self.with_data(|data| {
                if data.len() != size {
                    return false;
                }
                copy.with_bytes_mut(|block| block.copy_from_slice(data));
                true
            });
            same.then_some(copy)
        }
    }
}

// ============================================================================
// Resource files of the program's own: preferences, documents with
// resources. In a module of its own, at the end (see above).
// ============================================================================

mod res_file_impls {
    use super::*;
    use crate::error::{OsError, OsResult};
    use crate::handle::RawHandle;

    /// A resource file the program opened (`OpenResFile`), to read and
    /// write resources in: a preferences file, a document's resource fork.
    /// Every call works on the Macintosh 128K's 64K ROM and MFS too.
    ///
    /// The file is written out and closed (`CloseResFile`, which updates it)
    /// when the last `ResFile` that opened it is dropped or closed: opening a
    /// file that is already open as a `ResFile` gives a second `ResFile` for
    /// the same file, and the file stays open until both are gone. A file
    /// that was open before, and not through `ResFile` (the application's
    /// own file, the System file), is only updated (`UpdateResFile`), never
    /// closed, so the running program's code stays loaded.
    ///
    /// **Which file is current** (where `Resource::get` starts looking):
    /// opening a `ResFile` never changes it. `open` puts back the file that
    /// was current before `OpenResFile` (which makes the file it opens
    /// current, and on the 64K and 128K ROMs also one that was open already:
    /// the System file, or a document opened twice). So the program's own
    /// file stays current, and `Resource::get` finds the program's own
    /// resources whatever was opened. A `ResFile`'s resources are reached
    /// with [`with_resource`](Self::with_resource) and [`add`](Self::add),
    /// any search through it with [`with_current`](Self::with_current) (the
    /// file current for one closure), or [`use_current`](Self::use_current)
    /// (current until changed). When a `ResFile` goes while its file is
    /// current, and its file is closed by that (the last `ResFile` of it) or
    /// was open before (the System file, the program's own), the program's
    /// own file (`CurApRefNum`) is made current; another `ResFile` of the
    /// same file that stays open keeps it current. Whatever the order the
    /// `ResFile`s go in, the current file is the program's own or one a live
    /// `ResFile` made current.
    /// Main thread only.
    #[derive(Debug)]
    pub struct ResFile {
        ref_num: i16,
        /// Whether this is one of the holders counted in `OPENED` (a file
        /// that `ResFile::open` opened); false for a file open before.
        counted: bool,
        _main_only: crate::main_thread::MainThreadOnly,
    }

    /// The most resource files open through `ResFile` at once.
    const MAX_OPEN: usize = 16;

    /// The files `ResFile::open` opened: (reference number, number of
    /// `ResFile`s holding it, `CLOSED` when it was opened). Reference number
    /// 0 is a free slot; 0 holders, a file whose last `ResFile` went while
    /// `Resource::with_data` was lending bytes (closed when that ends).
    /// Main thread only.
    static mut OPENED: [(i16, u16, u32); MAX_OPEN] = [(0, 0, 0); MAX_OPEN];

    /// `OPENED`, on the main thread (every caller asserts it).
    #[inline]
    fn opened() -> &'static mut [(i16, u16, u32); MAX_OPEN] {
        // Safety: only ever reached on the main thread, one call at a time,
        // and no reference outlives the caller.
        unsafe { &mut *core::ptr::addr_of_mut!(OPENED) }
    }

    /// `CLOSED` when the file `ref_num` was opened through `ResFile`; 0 for
    /// a file open before (the application's, the System's: never closed).
    #[inline]
    pub(super) fn opened_since(ref_num: i16) -> u32 {
        opened().iter().find(|slot| slot.0 == ref_num && ref_num != 0).map_or(0, |slot| slot.2)
    }

    /// Closes the files whose last `ResFile` went while bytes were lent
    /// (`Resource::with_data`), now that no borrow is left.
    #[inline]
    pub(super) fn close_deferred() {
        for slot in opened().iter_mut() {
            if slot.0 != 0 && slot.1 == 0 {
                let ref_num = core::mem::replace(&mut slot.0, 0);
                close_file(ref_num);
            }
        }
    }

    /// `CloseResFile`; its resources are gone, and when it was current the
    /// program's own file is made current.
    #[inline]
    fn close_file(ref_num: i16) {
        unsafe {
            let was_current = sys::CurResFile() == ref_num;
            sys::CloseResFile(ref_num);
            // Its resources are disposed of: `Resource`s of it are gone.
            resources_disposed();
            if was_current {
                sys::UseResFile(sys::LMGetCurApRefNum());
            }
        }
    }

    /// How many resource files are open (the maps chained from
    /// low-memory `TopMapHndl`; next map at offset 16 of a map).
    #[inline]
    fn open_map_count() -> usize {
        let mut count = 0;
        unsafe {
            let mut map = sys::LMGetTopMapHndl();
            // Bounded: a damaged chain must not hang the program.
            while !map.is_null() && !(*map).is_null() && count < 256 {
                count += 1;
                map = core::ptr::read_unaligned((*map).add(16) as *const sys::Handle);
            }
        }
        count
    }

    /// The Resource Manager's error as a result.
    #[inline]
    fn res_result() -> OsResult<()> {
        OsError::check(unsafe { sys::ResError() })
    }

    impl ResFile {
        /// Creates the file `name` on the default volume with an empty
        /// resource fork (`CreateResFile`), or adds one to a file that has
        /// none. A file that already has a resource fork is left alone
        /// (`dupFNErr`, -48). Its type and creator are 0: set them with
        /// `files::set_file_info`.
        #[inline]
        pub fn create(name: &pstr) -> OsResult<()> {
            crate::main_thread::assert_main("resources::ResFile::create");
            // Writes an empty map through a block in the heap.
            if crate::mem::low_space() {
                return Err(OsError(-108));
            }
            crate::mem::guarded(|| unsafe { sys::CreateResFile(name.as_ptr()) });
            res_result()
        }

        /// Opens the resource fork of `name` on the default volume
        /// (`OpenResFile`). The current resource file stays what it was
        /// (see [`ResFile`]); a file that is already open is not opened
        /// again. `tmfoErr` (-42) when [`ResFile`]s already hold 16 files.
        #[inline]
        pub fn open(name: &pstr) -> OsResult<ResFile> {
            crate::main_thread::assert_main("resources::ResFile::open");
            let before = open_map_count();
            let previous = unsafe { sys::CurResFile() };
            // The map is read into the heap: the program's allocation.
            if crate::mem::low_space() {
                return Err(OsError(-108));
            }
            let ref_num = crate::mem::guarded(|| unsafe { sys::OpenResFile(name.as_ptr()) });
            let err = unsafe { sys::ResError() };
            // The file current before stays current (`OpenResFile` made the
            // file current, also one that was open already).
            restore_current(previous);
            if ref_num == -1 {
                return Err(OsError(if err == 0 { -1 } else { err }));
            }
            let table = opened();
            let counted = if open_map_count() > before {
                // Newly opened: ours to close.
                match table.iter_mut().find(|slot| slot.0 == 0) {
                    Some(slot) => *slot = (ref_num, 1, closed_epoch()),
                    None => {
                        unsafe { sys::CloseResFile(ref_num) };
                        return Err(OsError(-42));
                    }
                }
                true
            } else if let Some(slot) = table.iter_mut().find(|slot| slot.0 == ref_num && ref_num != 0) {
                // Open through another `ResFile` (or waiting to be closed
                // after a borrow): one more holder.
                slot.1 += 1;
                true
            } else {
                // Open before, not by us (the application, the System).
                false
            };
            Ok(ResFile { ref_num, counted, _main_only: crate::main_thread::MainThreadOnly })
        }

        /// Gives up this holder of the file: `CloseResFile` when it was the
        /// last one, else `UpdateResFile`; then the Resource Manager's error.
        /// If the file was the current one and is closed now, or was open
        /// before `ResFile`, the program's own file is made current. While
        /// `Resource::with_data` lends bytes, the last holder only updates
        /// the file, and it is closed when the borrow ends.
        #[inline]
        fn release(&self) -> OsResult<()> {
            let was_current = unsafe { sys::CurResFile() } == self.ref_num;
            let last = self.counted && {
                let table = opened();
                match table.iter_mut().find(|slot| slot.1 != 0 && slot.0 == self.ref_num) {
                    Some(slot) => {
                        slot.1 -= 1;
                        if slot.1 == 0 && !borrowing() {
                            slot.0 = 0;
                        }
                        slot.1 == 0
                    }
                    None => false,
                }
            };
            let result = unsafe {
                if last && !borrowing() {
                    sys::CloseResFile(self.ref_num);
                    // Its resources are disposed of: `Resource`s of it are gone.
                    resources_disposed();
                } else {
                    sys::UpdateResFile(self.ref_num);
                }
                res_result()
            };
            if was_current && (last || !self.counted) {
                unsafe { sys::UseResFile(sys::LMGetCurApRefNum()) };
            }
            result
        }

        /// The Resource Manager's reference number of the file.
        #[inline]
        pub fn ref_num(&self) -> i16 {
            self.ref_num
        }

        /// Runs `f` with this file as the current resource file (so that
        /// `Resource::get` searches it first, then the files opened before
        /// it), and puts the one before back; where that one was closed in
        /// `f`, the program's own file is made current.
        #[inline]
        pub fn with_current<R>(&self, f: impl FnOnce() -> R) -> R {
            self.using(f)
        }

        /// Makes this file the current resource file until something else
        /// is made current: `Resource::get` then searches it first, then the
        /// files opened before it (the program's own file comes after the
        /// files opened later than it, so a file opened after the program's
        /// own hides the program's resources of the same type and ID, and
        /// the System file current hides the program's own altogether).
        /// See [`ResFile`] for what happens when it goes while current.
        /// `resFNotFound` (-193) when the file is not open (any more).
        #[inline]
        pub fn use_current(&self) -> OsResult<()> {
            crate::main_thread::assert_main("resources::ResFile::use_current");
            unsafe {
                sys::UseResFile(self.ref_num);
                if sys::CurResFile() != self.ref_num {
                    return Err(OsError(-193));
                }
            }
            Ok(())
        }

        /// The same as [`with_current`](Self::with_current).
        #[inline]
        pub fn using<R>(&self, f: impl FnOnce() -> R) -> R {
            let before = unsafe { sys::CurResFile() };
            unsafe { sys::UseResFile(self.ref_num) };
            let result = f();
            // `before` may have been closed in `f`: then the program's own.
            restore_current(before);
            result
        }

        /// Adds a resource with these bytes (`AddResource`; written to the
        /// disk by [`update`](Self::update) or when the file is closed). An
        /// existing resource of the type and ID is replaced (when its bytes
        /// are being read in `Resource::with_data`, they stay until that
        /// returns, then are disposed of).
        #[inline]
        pub fn add(&self, res_type: ResType, id: i16, name: &pstr, data: &[u8]) -> OsResult<()> {
            crate::main_thread::assert_main("resources::ResFile::add");
            let handle = RawHandle::try_from_bytes(data).map_err(|_| OsError(-108))?;
            self.using(|| unsafe {
                // `UseResFile` fails quietly on a file that is not open:
                // then nothing goes into whatever file is current.
                if sys::CurResFile() != self.ref_num {
                    sys::DisposeHandle(handle.into_raw());
                    return Err(OsError(-193));
                }
                // Replace: the old one goes first. Looked up without loading
                // it (an empty handle is made for it: a master pointer, and
                // on the 64K ROM an unchecked block), guarded.
                if !crate::mem::__room_to_look_up() {
                    sys::DisposeHandle(handle.into_raw());
                    return Err(OsError(-108));
                }
                sys::SetResLoad(0);
                let old = crate::mem::guarded(|| {
                    if crate::compat::is_64k_rom() {
                        let h = sys::GetResource(res_type.0, id);
                        if !h.is_null() && sys::HomeResFile(h) == self.ref_num { h } else { core::ptr::null_mut() }
                    } else {
                        sys::Get1Resource(res_type.0, id)
                    }
                });
                sys::SetResLoad(1);
                if !old.is_null() {
                    sys::RemoveResource(old);
                    // Bytes `with_data` is lending stay until it returns.
                    if !defer_dispose(old) {
                        sys::DisposeHandle(old);
                    }
                    // A `Resource` of the old one is gone.
                    resources_disposed();
                }
                let raw = handle.into_raw();
                // The map grows: the program's allocation (the room was
                // checked by `try_from_bytes` above; never the reserve).
                crate::mem::guarded(|| sys::AddResource(raw, res_type.0, id, name.as_ptr()));
                let err = sys::ResError();
                if err != 0 {
                    sys::DisposeHandle(raw);
                    return Err(OsError(err));
                }
                sys::WriteResource(raw);
                res_result()
            })
        }

        /// Calls `f` with the bytes of the resource of this type and ID in
        /// this file only; `None` when it has none.
        #[inline]
        pub fn with_resource<R>(&self, res_type: ResType, id: i16, f: impl FnOnce(&[u8]) -> R) -> Option<R> {
            crate::main_thread::assert_main("resources::ResFile::with_resource");
            self.using(|| {
                if unsafe { sys::CurResFile() } != self.ref_num {
                    return None;
                }
                Resource::get_in_current_file(res_type, id).map(|r| r.with_data(f))
            })
        }

        /// Writes the file's changed resources and map to the disk
        /// (`UpdateResFile`).
        #[inline]
        pub fn update(&self) -> OsResult<()> {
            unsafe { sys::UpdateResFile(self.ref_num) };
            res_result()
        }

        /// Writes and closes the file (`CloseResFile`), with its error; only
        /// writes it (`UpdateResFile`) while another `ResFile` holds it, or
        /// when it was open before (see [`ResFile`]). Inside
        /// `Resource::with_data` the file is written now and closed when the
        /// borrow ends.
        #[inline]
        pub fn close(self) -> OsResult<()> {
            let this = core::mem::ManuallyDrop::new(self);
            this.release()
        }
    }

    impl Drop for ResFile {
        #[inline]
        fn drop(&mut self) {
            let _ = self.release();
        }
    }
}
pub use res_file_impls::ResFile;

/// Makes `previous` the current resource file again; where it is not open
/// (`UseResFile` then fails quietly), the program's own file
/// (`CurApRefNum`). At the end (see the crate's note on panic locations).
#[inline]
fn restore_current(previous: i16) {
    unsafe {
        sys::UseResFile(previous);
        if sys::CurResFile() != previous || sys::ResError() != 0 {
            sys::UseResFile(sys::LMGetCurApRefNum());
        }
    }
}
