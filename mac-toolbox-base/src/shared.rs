//! Calls of the shared libraries that not every PowerPC Mac has, looked up
//! while the program runs. An import of one would keep the program from
//! starting on a Mac without the library.

use crate::sys;
use core::ptr;

/// A shared library that is loaded.
pub struct Library(sys::ConnectionID);

impl Library {
    /// `name` is a Pascal string. `None` when the Mac does not have it. It
    /// stays loaded until the program ends.
    pub fn open(name: &[u8]) -> Option<Self> {
        let mut library: sys::ConnectionID = ptr::null_mut();
        let mut main: sys::Ptr = ptr::null_mut();
        let mut message = [0u8; 256];
        if name.len() != 1 + *name.first()? as usize {
            return None;
        }
        // SAFETY: a Pascal string, and places for the results. kPowerPCCFragArch;
        // kLoadCFrag, as nothing else may have loaded it.
        let error = unsafe {
            sys::GetSharedLibrary(name.as_ptr(), u32::from_be_bytes(*b"pwpc"), 1, &mut library, &mut main, message.as_mut_ptr())
        };
        if error == 0 { Some(Self(library)) } else { None }
    }

    /// The address of what the library exports as `name`, a Pascal string.
    pub fn find(&self, name: &[u8]) -> Option<sys::Ptr> {
        let mut symbol: sys::Ptr = ptr::null_mut();
        let mut class: sys::SymClass = 0;
        if name.len() != 1 + *name.first()? as usize {
            return None;
        }
        // SAFETY: a Pascal string, and places for the results.
        let error = unsafe { sys::FindSymbol(self.0, name.as_ptr(), &mut symbol, &mut class) };
        if error == 0 && !symbol.is_null() { Some(symbol) } else { None }
    }
}

/// Declares a struct of the calls a module uses of one library, with
/// `Calls::get()`: `None` on a Mac without the library or one of them, and on
/// every 68k program. It looks once. The types are the declarations' in the
/// SDK, but for a result shorter than 32 bits: PowerPC leaves the rest of the
/// register undefined, so that is a `u32` here, to cut (`as i16`).
#[doc(hidden)]
#[macro_export]
macro_rules! __shared_calls {
    ($calls:ident from $library:literal { $($field:ident = $name:literal: fn($($arg:ty),* $(,)?) $(-> $ret:ty)?;)+ }) => {
        #[derive(Clone, Copy)]
        struct $calls { $($field: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)+ }

        impl $calls {
            fn get() -> Option<Self> {
                $crate::main_thread::assert_main("shared library calls");
                #[cfg(not(target_arch = "powerpc"))]
                return None;
                #[cfg(target_arch = "powerpc")]
                {
                    static mut FOUND: Option<Option<$calls>> = None;
                    // SAFETY: only the main thread is here, and nothing keeps
                    // a reference.
                    if let Some(found) = unsafe { (&raw const FOUND).read() } {
                        return found;
                    }
                    let look = || {
                        let library = $crate::shared::Library::open($library)?;
                        Some(Self { $(
                            // SAFETY: a routine's address is its transition
                            // vector, as a function pointer is.
                            $field: unsafe {
                                core::mem::transmute::<$crate::sys::Ptr, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(library.find($name)?)
                            },
                        )+ })
                    };
                    let found = look();
                    unsafe { (&raw mut FOUND).write(Some(found)) };
                    found
                }
            }
        }
    };
}
