//! Random numbers for the crates that ask `getrandom` for them (`rand`,
//! `uuid`, `ring`, `rustls`), which has no classic Mac OS of its own. They
//! come from the `getentropy` of the C library that std programs have, so this
//! is for programs with std on the classic Mac OS, PowerPC and 68k.
//!
//! Depend on it with the feature of each version of getrandom that is in
//! `cargo tree`, and name it once so that it is linked:
//!
//! ```toml
//! mac-toolbox-getrandom = { path = "../mac-toolbox-getrandom", features = ["v02", "v04"] }
//! ```
//!
//! ```rust,ignore
//! use mac_toolbox_getrandom as _;
//! ```
//!
//! getrandom depends on `libc`, whose port to the classic Mac OS is at
//! <https://github.com/mac-toolbox-rs/libc>: `ports/random_bytes` shows the
//! `[patch.crates-io]` for it.
//!
//! getrandom 0.4 also has to be told, in `.cargo/config.toml`:
//!
//! ```toml
//! [target.powerpc-apple-macos9]
//! rustflags = ['--cfg', 'getrandom_backend="custom"']
//! ```

#![no_std]

#[cfg(all(any(target_arch = "m68k", target_arch = "powerpc"), not(target_os = "aux")))]
mod hooks {
    extern "C" {
        fn getentropy(buffer: *mut core::ffi::c_void, length: usize) -> i32;
    }

    /// Fills `buffer` with random bytes; `false` when the Mac has none to give.
    pub fn fill(buffer: &mut [u8]) -> bool {
        // getentropy gives 256 bytes at the most.
        const MOST: usize = 256;
        // SAFETY: as many bytes as the part has.
        buffer.chunks_mut(MOST).all(|part| unsafe { getentropy(part.as_mut_ptr().cast(), part.len()) } == 0)
    }

    #[cfg(feature = "v02")]
    fn version_02(buffer: &mut [u8]) -> Result<(), getrandom02::Error> {
        if fill(buffer) { Ok(()) } else { Err(getrandom02::Error::UNSUPPORTED) }
    }

    #[cfg(feature = "v02")]
    getrandom02::register_custom_getrandom!(version_02);

    /// What getrandom calls with `getrandom_backend="custom"`.
    ///
    /// # Safety
    ///
    /// `dest` is `len` bytes that can be written to; they need not be set.
    #[cfg(feature = "v04")]
    #[no_mangle]
    unsafe extern "Rust" fn __getrandom_v03_custom(dest: *mut u8, len: usize) -> Result<(), getrandom04::Error> {
        // SAFETY: as above; set before there is a slice of them.
        let buffer = unsafe {
            dest.write_bytes(0, len);
            core::slice::from_raw_parts_mut(dest, len)
        };
        if fill(buffer) { Ok(()) } else { Err(getrandom04::Error::UNSUPPORTED) }
    }
}

#[cfg(all(any(target_arch = "m68k", target_arch = "powerpc"), not(target_os = "aux")))]
pub use hooks::fill;
