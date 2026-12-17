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
/// file is when the program ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resource(sys::Handle);

impl Resource {
    #[inline]
    fn found(handle: sys::Handle) -> Option<Self> {
        if handle.is_null() {
            None
        } else {
            Some(Self(handle))
        }
    }

    /// The resource of this type and ID, looked for in every open resource
    /// file: the application's first, then the System's.
    #[inline]
    pub fn get(res_type: ResType, id: i16) -> Option<Self> {
        crate::main_thread::assert_main("resources::Resource::get");
        Self::found(unsafe { sys::GetResource(res_type.0, id) })
    }

    /// The resource of this type and ID in the current resource file only,
    /// which is the application's own unless the program has opened another.
    #[inline]
    pub fn get_in_current_file(res_type: ResType, id: i16) -> Option<Self> {
        crate::main_thread::assert_main("resources::Resource::get_in_current_file");
        Self::found(unsafe { sys::Get1Resource(res_type.0, id) })
    }

    /// The resource of this type with this name.
    #[inline]
    pub fn get_named(res_type: ResType, name: &pstr) -> Option<Self> {
        crate::main_thread::assert_main("resources::Resource::get_named");
        Self::found(unsafe { sys::GetNamedResource(res_type.0, name.as_ptr()) })
    }

    /// The resource's ID, type and name.
    pub fn info(&self) -> ResourceInfo {
        let mut id = 0i16;
        let mut code: sys::ResType = 0;
        let mut name = Pstr255::new();
        unsafe { sys::GetResInfo(self.0, &mut id, &mut code, name.as_mut_ptr()) };
        ResourceInfo { id, res_type: ResType(code), name }
    }

    /// The resource's attribute bits (see [`attrs`]).
    #[inline]
    pub fn attrs(&self) -> u8 {
        (unsafe { sys::GetResAttrs(self.0) } & 0xFF) as u8
    }

    /// The size of the resource's contents in bytes.
    pub fn size(&self) -> usize {
        self.with_data(|bytes| bytes.len())
    }

    /// Calls `f` with the resource's contents.
    ///
    /// The contents are read from the file if they are not in memory, and
    /// kept from moving while `f` runs. A resource that cannot be read is
    /// given as no bytes at all.
    pub fn with_data<R>(&self, f: impl FnOnce(&[u8]) -> R) -> R {
        unsafe {
            sys::LoadResource(self.0);
            let start = *self.0;
            if start.is_null() {
                return f(&[]);
            }
            let state = sys::HGetState(self.0);
            sys::HLock(self.0);
            let size = sys::GetHandleSize(self.0).max(0) as usize;
            let result = f(core::slice::from_raw_parts(start as *const u8, size));
            sys::HSetState(self.0, state);
            result
        }
    }

    /// The Memory Manager handle of the resource, for calls this crate does
    /// not wrap.
    #[inline]
    pub fn as_raw(&self) -> sys::Handle {
        self.0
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
    Types { _main_only: crate::main_thread::MainThreadOnly, next: 1, count: unsafe { sys::Count1Types() } }
}

/// The resources of one type in the current resource file.
#[inline]
pub fn of_type(res_type: ResType) -> Resources {
    crate::main_thread::assert_main("resources::of_type");
    Resources { _main_only: crate::main_thread::MainThreadOnly, res_type, next: 1, count: unsafe { sys::Count1Resources(res_type.0) } }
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
    unsafe { sys::GetIndString(s.as_mut_ptr(), list_id, index) };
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
        if self.next > self.count {
            return None;
        }
        let mut code: sys::ResType = 0;
        unsafe { sys::Get1IndType(&mut code, self.next) };
        self.next += 1;
        Some(ResType(code))
    }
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
            let handle = unsafe { sys::Get1IndResource(self.res_type.0, self.next) };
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
// A resource's data in a handle of the program's own, to lend or pin (see
// mac-toolbox-base's `handle::Lent`). In a module of its own, at the end, as
// above.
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
        /// (`lend()`, for `std::thread::scope` workers) or pin it (`pin()`,
        /// feature `std`), which the borrow checker guards as for any other
        /// handle. The resource's own handle is never lent: the Resource
        /// Manager owns it, `Resource` is `Copy`, and the Toolbox and other
        /// code may lock and unlock it, so no guard over it could keep it
        /// from moving.
        #[inline]
        pub fn to_handle(&self) -> Option<RawHandle> {
            crate::main_thread::assert_main("resources::Resource::to_handle");
            unsafe {
                sys::LoadResource(self.0);
                if (*self.0).is_null() {
                    return None;
                }
            }
            let size = unsafe { sys::GetHandleSize(self.0) }.max(0) as usize;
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
