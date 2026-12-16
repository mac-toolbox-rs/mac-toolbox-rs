//! Raw bindings to the classic Mac OS Toolbox, for 68k and PowerPC.
//!
//! `generated.rs` is written by `gen/gen_bindings.py` from the API definitions
//! of the clang-retro Mac SDK: types, structures, constants, low-memory
//! globals and calls.
//!
//! - **PowerPC:** a call is an import from a shared library (InterfaceLib and
//!   the others). The symbol is `__imp_<name>`, which the SDK's `peflink`
//!   resolves.
//! - **68k:** a call is an inline function that pushes its arguments as a
//!   Pascal caller does, or loads registers, and executes the A-line trap. A
//!   call with no trap (library glue in Apple's 68k libraries) is not there.
//!
//! `gen/left-out.txt` lists what each CPU does not have, and why.
//!
//! # Point
//!
//! `Point` is a `u32`: the vertical coordinate in the high half and the
//! horizontal one in the low half. That is its layout in memory, and how it
//! travels by value on both CPUs.

#![no_std]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![cfg_attr(target_arch = "m68k", feature(asm_experimental_arch))]
#![feature(abi_pascal)]

// C type names, as the bindgen-made bindings of this crate had them.
pub type c_schar = i8;
pub type c_uchar = u8;
pub type c_short = i16;
pub type c_ushort = u16;
pub type c_int = i32;
pub type c_uint = u32;
pub type c_ulong = u32;
pub type c_longlong = i64;
pub type c_ulonglong = u64;

include!("generated.rs");

// Names from Apple's Universal Interfaces that the SDK's definitions lack.
pub type StyleParameter = i16;

// LLVM's 68k code generator calls `abort` where other CPUs have a trap
// instruction (unreachable code, a failed bounds check with panic = "abort").
// (A/UX has its own `abort`, in its C library. So has the SDK's C library,
// which std brings (feature `std`): its `abort` leaves through `_exit`, which
// closes the console, so that a panic message can be read before the end.)
#[cfg(all(target_arch = "m68k", not(target_os = "aux"), not(feature = "std")))]
#[no_mangle]
pub extern "C" fn abort() -> ! {
    unsafe { ExitToShell() };
    loop {}
}

// Open Transport's client glue (PowerPC): the calls Apple's static client
// library wrapped around the shared library's ...Priv calls.
#[cfg(not(target_arch = "m68k"))]
mod ot_glue;
#[cfg(not(target_arch = "m68k"))]
pub use ot_glue::{
    CloseOpenTransport, InitOpenTransport, OTCloseProvider, OTOpenEndpoint, OTOpenInternetServices,
};

/// A/UX: point A5 at the Macintosh environment's globals (the low-memory global
/// `CurrentA5`), which every Toolbox trap expects.
///
/// A UNIX process does not start with it there. A/UX's C glue loads it around
/// each call; this crate's traps are inline, so the program does it once, first
/// thing in `main`. It stays: the compiler never uses A5 on this target, and
/// A/UX's C library puts it back wherever it borrows it.
#[cfg(target_os = "aux")]
#[inline(always)]
pub unsafe fn aux_enter_mac_environment() {
    // movea.l (0x0904).w, a5
    ::core::arch::asm!(".short 0x2A78, 0x0904");
}

/// Run what the C code in this crate's 68k glue registered with `atexit`
/// (the Apple Shared Library Manager's cleanup, once Open Transport has been
/// started). Call it before `ExitToShell`. Nothing to do on PowerPC, nor with
/// the feature `std` on classic Mac OS, where the C library's `exit` runs them.
#[inline]
pub unsafe fn run_exit_functions() {
    #[cfg(all(target_arch = "m68k", any(not(feature = "std"), target_os = "aux")))]
    {
        extern "C" {
            fn __mtb_run_atexit();
        }
        __mtb_run_atexit();
    }
}

/// 68k: call code compiled by MPW C (the MacTCP resolver, Apple's shared
/// libraries) with 4-byte arguments, the first in `args[0]`; the result is
/// D0. MPW code may change D2, which today's compilers expect kept across a
/// call, so the glue (the SDK's `aslm.c`) saves it.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn mpw_call(function: *const c_void, args: &[i32]) -> i32 {
    extern "C" {
        fn __mac_mpw_call(function: *const c_void, nargs: i32, args: *const i32) -> i32;
    }
    __mac_mpw_call(function, args.len() as i32, args.as_ptr())
}
