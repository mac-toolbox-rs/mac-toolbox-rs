//! AltiVec, the vector unit of the PowerPC G4 (Apple's "Velocity Engine"), for
//! programs on mac-toolbox-rs.
//!
//! AltiVec works on 16 bytes at a time: four 32-bit pixels, or eight 16-bit
//! ones. This crate gives it to safe code in two ways.
//!
//! - [`pixels`] has the loops that graphics need, ready to call: fill, blend,
//!   draw one picture over another, copy a sprite with a transparent color,
//!   convert between 16 and 32 bits.
//! - [`pulp`] is for the program's own loops, on numbers as well as pixels. A
//!   loop is written once, over the operations of [`pulp::Simd`], and
//!   [`dispatch`] runs it with AltiVec where the Mac has it.
//!
//! The same program runs on every Mac. Without AltiVec (a 601, a 604, a G3,
//! any 68k Mac) no AltiVec instruction is executed.
//!
//! ```
//! use mac_toolbox_altivec::{dispatch, pulp::{Simd, WithSimd}};
//!
//! /// The sum of the products of two slices.
//! struct Dot<'a>(&'a [f32], &'a [f32]);
//!
//! impl WithSimd for Dot<'_> {
//!     type Output = f32;
//!     #[inline(always)]
//!     fn with_simd<S: Simd>(self, simd: S) -> f32 {
//!         // Whole vectors, and the few numbers after them.
//!         let (a, a_rest) = S::as_simd_f32s(self.0);
//!         let (b, b_rest) = S::as_simd_f32s(self.1);
//!         let mut sum = simd.splat_f32s(0.0);
//!         for (a, b) in a.iter().zip(b) {
//!             sum = simd.mul_add_e_f32s(*a, *b, sum);
//!         }
//!         let rest: f32 = a_rest.iter().zip(b_rest).map(|(a, b)| a * b).sum();
//!         simd.reduce_sum_f32s(sum) + rest
//!     }
//! }
//!
//! let numbers = [1.0, 2.0, 3.0, 4.0, 5.0];
//! assert_eq!(dispatch(Dot(&numbers, &numbers)), 55.0);
//! ```
//!
//! # `std::simd`
//!
//! Rust's own vectors (nightly, `#![feature(portable_simd)]`) work in
//! `with_simd` too: leave the `simd` argument alone and use `f32x4`, `u8x16`
//! and so on. On a Mac without AltiVec the same code runs one lane at a time.
//!
//! ```ignore
//! fn with_simd<S: Simd>(self, _: S) -> f32 {
//!     let (_, a, _) = self.0.as_simd::<4>(); // whole vectors, aligned
//!     let (_, b, _) = self.1.as_simd::<4>();
//!     let mut sum = f32x4::splat(0.0);
//!     for (&a, &b) in a.iter().zip(b) {
//!         sum = a.mul_add(b, sum);
//!     }
//!     sum.reduce_sum()
//! }
//! ```
//!
//! Division, remainders and square roots have no AltiVec instruction and are
//! done lane by lane, and so is `swizzle_dyn`. The largest and smallest of
//! `f32`s need the LLVM of this crate's toolchain: an older one crashes on them.
//!
//! # `#[inline(always)]`
//!
//! `with_simd` needs the attribute, as above. AltiVec code is only made inside
//! the one function that [`dispatch`] calls after it has asked for the
//! processor, so the loop has to be compiled into that function. Without the
//! attribute the results are right, but slow to come.
//!
//! # Floating point
//!
//! [`pixels`] and the operations on integers give the same bits on every Mac.
//! Operations on `f32` can differ in the last bit: sums are added in another
//! order, and `mul_add_e_f32s` rounds once or twice, whichever is faster. There
//! is no AltiVec for `f64`, for division or for square roots; pulp does those
//! one at a time.
//!
//! Very small numbers (denormals) become zero when AltiVec is in its "non-Java"
//! mode. This crate leaves the mode as it finds it.
//!
//! # Task switches
//!
//! Mac OS 9 keeps a task's vector registers across a task switch only when the
//! program marks them in the VRSAVE register. The compiler has to do that, and
//! LLVM does for the target `powerpc-apple-macos9` since December 2026. **Build
//! with a toolchain at least that new**: with an older one the results are now
//! and then wrong, because another task's registers show up in them. (With the
//! feature `std` an older toolchain is recognized, and AltiVec is not used.)
//!
//! Interrupt-level code (completion routines, Time Manager tasks) must not use
//! this crate: nothing saves the vector registers of what it interrupts.
//!
//! # Alignment
//!
//! Slices may start anywhere, and [`pixels`] is fastest when both pictures' rows
//! start at a multiple of 16 bytes. In a loop of the program's own, [`Aligned`]
//! makes AltiVec load and store each vector with one instruction; for large
//! data it goes with `TempBuffer`, whose memory starts at a multiple of 16.
//! An ordinary `Vec<f32>` or `Vec<u8>` often starts 8 bytes off.
#![no_std]
#![cfg_attr(
    target_arch = "powerpc",
    feature(powerpc_target_feature, stdarch_powerpc)
)]
#![cfg_attr(
    all(target_arch = "powerpc", feature = "std"),
    feature(stdarch_powerpc_feature_detection)
)]

#[cfg(all(target_arch = "powerpc", feature = "std"))]
extern crate std;

#[cfg(target_arch = "powerpc")]
mod altivec;
mod aligned;
pub mod pixels;
mod scalar;
mod simd;

pub use aligned::Aligned;
pub use pulp;

use pulp::{Arch, WithSimd};

/// What [`pixels`] is written with: operations on pixels that pulp lacks
/// (saturating sums, packed 16-bit pixels), with the same bits everywhere.
/// Public for `altivec_check` and the tests only.
#[doc(hidden)]
pub mod lanes {
    pub use crate::scalar::Scalar;
    pub use crate::simd::Simd;

    /// A loop written over the operations of [`Simd`].
    pub trait Kernel {
        /// What the loop returns.
        type Output;

        /// Does the work with the operations of `s`. Mark it `#[inline(always)]`.
        fn run<S: Simd>(self, s: S) -> Self::Output;
    }

    /// Runs a kernel with AltiVec where it is there, and with [`Scalar`] elsewhere.
    #[inline]
    pub fn dispatch<K: Kernel>(kernel: K) -> K::Output {
        #[cfg(target_arch = "powerpc")]
        if crate::is_available() {
            // Safety: the processor has AltiVec, and Mac OS knows of it.
            return unsafe { crate::altivec::run(kernel) };
        }
        kernel.run(Scalar)
    }
}

/// The instructions that this computer has: `Arch::AltiVec` where AltiVec
/// [is there](is_available), `Arch::Scalar` everywhere else (the development
/// computer too, so that tests there run what a Mac without AltiVec runs).
///
/// Use this and not `Arch::new()`, which finds AltiVec only with the feature
/// `std`.
#[inline]
pub fn arch() -> Arch {
    #[cfg(target_arch = "powerpc")]
    {
        if is_available() {
            // Safety: the processor has AltiVec, and Mac OS knows of it.
            return Arch::AltiVec(unsafe { pulp::powerpc::AltiVec::new_unchecked() });
        }
    }
    Arch::Scalar
}

/// Runs a loop with AltiVec where [it is there](is_available), and one number at
/// a time elsewhere.
#[inline]
pub fn dispatch<Op: WithSimd>(op: Op) -> Op::Output {
    arch().dispatch(op)
}

/// Whether this Mac has AltiVec, and a system that keeps its registers
/// (Gestalt `'ppcf'`).
///
/// The Mac is asked once. Without the feature `std` the first call has to be
/// on the main thread.
#[cfg(target_arch = "powerpc")]
#[inline]
pub fn is_available() -> bool {
    #[cfg(feature = "std")]
    {
        std::arch::is_powerpc_feature_detected!("altivec")
    }
    #[cfg(not(feature = "std"))]
    {
        use core::sync::atomic::{AtomicU8, Ordering::Relaxed};
        static ANSWER: AtomicU8 = AtomicU8::new(UNKNOWN);
        const UNKNOWN: u8 = 0;
        const NO: u8 = 1;
        const YES: u8 = 2;

        #[cold]
        fn ask() -> u8 {
            /// gestaltPowerPCHasVectorInstructions
            const HAS_VECTOR_INSTRUCTIONS: i32 = 1 << 4;
            match mac_toolbox_base::os::gestalt(*b"ppcf") {
                Some(features) if features & HAS_VECTOR_INSTRUCTIONS != 0 => YES,
                _ => NO,
            }
        }

        let mut answer = ANSWER.load(Relaxed);
        if answer == UNKNOWN {
            answer = ask();
            ANSWER.store(answer, Relaxed);
        }
        answer == YES
    }
}

/// Whether this Mac has AltiVec: never, on this processor.
#[cfg(not(target_arch = "powerpc"))]
#[inline(always)]
pub fn is_available() -> bool {
    false
}
