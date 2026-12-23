//! The operations with AltiVec.
//!
//! The methods of [`AltiVec`] have no `#[target_feature]` themselves (a trait's
//! method cannot ask for one). They are `#[inline(always)]`, and end up in
//! [`run`], which has it; there the intrinsics become single instructions.
//!
//! Safety, for every `unsafe` here: an [`AltiVec`] is only made by [`run`],
//! which is only called on a processor with AltiVec.

use crate::simd::{Block, Simd};
use crate::lanes::Kernel;
use core::arch::{asm, powerpc::*};
use core::mem::transmute;

/// Proof that the processor has AltiVec.
#[derive(Clone, Copy, Debug)]
pub struct AltiVec(());

/// Runs a kernel with AltiVec.
///
/// # Safety
///
/// The processor must have AltiVec, and the system must keep its registers.
#[target_feature(enable = "altivec")]
pub unsafe fn run<K: Kernel>(kernel: K) -> K::Output {
    kernel.run(AltiVec(()))
}

/// Vector Pack Pixel, which core::arch lacks.
#[inline]
#[target_feature(enable = "altivec")]
unsafe fn vpkpx(a: vector_unsigned_int, b: vector_unsigned_int) -> vector_unsigned_short {
    let packed;
    asm!("vpkpx {}, {}, {}", lateout(vreg) packed, in(vreg) a, in(vreg) b,
        options(pure, nomem, nostack, preserves_flags));
    packed
}

/// Vector Unpack High Pixel.
#[inline]
#[target_feature(enable = "altivec")]
unsafe fn vupkhpx(a: vector_unsigned_short) -> vector_unsigned_int {
    let pixels;
    asm!("vupkhpx {}, {}", lateout(vreg) pixels, in(vreg) a,
        options(pure, nomem, nostack, preserves_flags));
    pixels
}

/// Vector Unpack Low Pixel.
#[inline]
#[target_feature(enable = "altivec")]
unsafe fn vupklpx(a: vector_unsigned_short) -> vector_unsigned_int {
    let pixels;
    asm!("vupklpx {}, {}", lateout(vreg) pixels, in(vreg) a,
        options(pure, nomem, nostack, preserves_flags));
    pixels
}

type U8 = vector_unsigned_char;
type U16 = vector_unsigned_short;
type U32 = vector_unsigned_int;

#[rustfmt::skip]
impl Simd for AltiVec {
    type U8 = U8;
    type U16 = U16;
    type U32 = U32;
    const IS_ALTIVEC: bool = true;

    // LLVM goes by the type's alignment: a block takes one lvx or stvx, an array
    // lvsl, two lvx and vperm.
    #[inline(always)] fn load_u8(self, from: &[u8; 16]) -> U8 { unsafe { transmute(*from) } }
    #[inline(always)] fn load_u16(self, from: &[u16; 8]) -> U16 { unsafe { transmute(*from) } }
    #[inline(always)] fn load_u32(self, from: &[u32; 4]) -> U32 { unsafe { transmute(*from) } }
    #[inline(always)] fn to_array_u8(self, a: U8) -> [u8; 16] { unsafe { transmute(a) } }
    #[inline(always)] fn to_array_u16(self, a: U16) -> [u16; 8] { unsafe { transmute(a) } }
    #[inline(always)] fn to_array_u32(self, a: U32) -> [u32; 4] { unsafe { transmute(a) } }
    #[inline(always)] fn load_block_u16(self, from: &Block<u16, 8>) -> U16 { unsafe { transmute(*from) } }
    #[inline(always)] fn load_block_u32(self, from: &Block<u32, 4>) -> U32 { unsafe { transmute(*from) } }
    #[inline(always)] fn store_block_u16(self, to: &mut Block<u16, 8>, a: U16) { *to = unsafe { transmute(a) } }
    #[inline(always)] fn store_block_u32(self, to: &mut Block<u32, 4>, a: U32) { *to = unsafe { transmute(a) } }
    #[inline(always)] fn splat_u8(self, value: u8) -> U8 { unsafe { vec_splats(value) } }
    #[inline(always)] fn splat_u16(self, value: u16) -> U16 { unsafe { vec_splats(value) } }
    #[inline(always)] fn splat_u32(self, value: u32) -> U32 { unsafe { vec_splats(value) } }

    #[inline(always)] fn bytes(self, a: U32) -> U8 { unsafe { transmute(a) } }
    #[inline(always)] fn words(self, a: U8) -> U32 { unsafe { transmute(a) } }
    #[inline(always)] fn bytes_of_u16(self, a: U16) -> U8 { unsafe { transmute(a) } }
    #[inline(always)] fn u16_of_bytes(self, a: U8) -> U16 { unsafe { transmute(a) } }

    #[inline(always)] fn and(self, a: U32, b: U32) -> U32 { unsafe { vec_and(a, b) } }
    #[inline(always)] fn or(self, a: U32, b: U32) -> U32 { unsafe { vec_or(a, b) } }
    #[inline(always)] fn xor(self, a: U32, b: U32) -> U32 { unsafe { vec_xor(a, b) } }
    #[inline(always)]
    fn select(self, mask: U32, yes: U32, no: U32) -> U32 { unsafe { vec_sel(no, yes, mask) } }

    #[inline(always)] fn add_saturating_u8(self, a: U8, b: U8) -> U8 { unsafe { vec_adds(a, b) } }
    #[inline(always)] fn sub_saturating_u8(self, a: U8, b: U8) -> U8 { unsafe { vec_subs(a, b) } }
    #[inline(always)] fn average_u8(self, a: U8, b: U8) -> U8 { unsafe { vec_avg(a, b) } }
    #[inline(always)] fn min_u8(self, a: U8, b: U8) -> U8 { unsafe { vec_min(a, b) } }
    #[inline(always)] fn max_u8(self, a: U8, b: U8) -> U8 { unsafe { vec_max(a, b) } }
    #[inline(always)] fn mul_even_u8(self, a: U8, b: U8) -> U16 { unsafe { vec_mule(a, b) } }
    #[inline(always)] fn mul_odd_u8(self, a: U8, b: U8) -> U16 { unsafe { vec_mulo(a, b) } }
    #[inline(always)]
    fn high_bytes(self, even: U16, odd: U16) -> U8 {
        const WHICH: [u8; 16] = [0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30];
        self.permute(self.bytes_of_u16(even), self.bytes_of_u16(odd), self.load_u8(&WHICH))
    }
    #[inline(always)]
    fn permute(self, a: U8, b: U8, which: U8) -> U8 { unsafe { vec_perm(a, b, which) } }

    #[inline(always)] fn add_u16(self, a: U16, b: U16) -> U16 { unsafe { vec_add(a, b) } }
    #[inline(always)] fn sub_u16(self, a: U16, b: U16) -> U16 { unsafe { vec_sub(a, b) } }
    #[inline(always)]
    fn shl_u16<const BITS: u16>(self, a: U16) -> U16 { const { assert!(BITS < 16) }; unsafe { vec_sl(a, vec_splats(BITS)) } }
    #[inline(always)]
    fn shr_u16<const BITS: u16>(self, a: U16) -> U16 { const { assert!(BITS < 16) }; unsafe { vec_sr(a, vec_splats(BITS)) } }

    #[inline(always)] fn add_u32(self, a: U32, b: U32) -> U32 { unsafe { vec_add(a, b) } }
    #[inline(always)] fn sub_u32(self, a: U32, b: U32) -> U32 { unsafe { vec_sub(a, b) } }
    #[inline(always)]
    fn shl_u32<const BITS: u32>(self, a: U32) -> U32 { const { assert!(BITS < 32) }; unsafe { vec_sl(a, vec_splats(BITS)) } }
    #[inline(always)]
    fn shr_u32<const BITS: u32>(self, a: U32) -> U32 { const { assert!(BITS < 32) }; unsafe { vec_sr(a, vec_splats(BITS)) } }
    #[inline(always)]
    fn equal_u32(self, a: U32, b: U32) -> U32 { unsafe { transmute(vec_cmpeq(a, b)) } }

    #[inline(always)] fn pack_pixels(self, a: U32, b: U32) -> U16 { unsafe { vpkpx(a, b) } }
    #[inline(always)]
    fn unpack_pixels(self, a: U16) -> (U32, U32) { unsafe { (vupkhpx(a), vupklpx(a)) } }
}
