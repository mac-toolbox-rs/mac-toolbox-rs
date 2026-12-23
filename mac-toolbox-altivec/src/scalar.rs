//! The operations without AltiVec.

use crate::simd::{Block, Simd};
use core::array::from_fn;

/// The operations of [`Simd`] one element at a time, for any processor. The
/// results are AltiVec's, bit for bit.
///
/// [`dispatch`](crate::lanes::dispatch) uses it on Macs without AltiVec. A test can
/// run a kernel with it directly, on the development computer too:
/// `kernel.run(Scalar)`.
#[derive(Clone, Copy, Debug)]
pub struct Scalar;

macro_rules! each {
    ($a:ident, $b:ident, |$x:ident, $y:ident| $e:expr) => {
        from_fn(#[inline(always)] |i| { let ($x, $y) = ($a[i], $b[i]); $e })
    };
    ($a:ident, |$x:ident| $e:expr) => {
        $a.map(#[inline(always)] |$x| $e)
    };
}

#[rustfmt::skip]
impl Simd for Scalar {
    type U8 = [u8; 16];
    type U16 = [u16; 8];
    type U32 = [u32; 4];
    const IS_ALTIVEC: bool = false;

    #[inline(always)] fn load_u8(self, from: &[u8; 16]) -> [u8; 16] { *from }
    #[inline(always)] fn load_u16(self, from: &[u16; 8]) -> [u16; 8] { *from }
    #[inline(always)] fn load_u32(self, from: &[u32; 4]) -> [u32; 4] { *from }
    #[inline(always)] fn to_array_u8(self, a: [u8; 16]) -> [u8; 16] { a }
    #[inline(always)] fn to_array_u16(self, a: [u16; 8]) -> [u16; 8] { a }
    #[inline(always)] fn to_array_u32(self, a: [u32; 4]) -> [u32; 4] { a }
    #[inline(always)] fn load_block_u16(self, from: &Block<u16, 8>) -> [u16; 8] { from.0 }
    #[inline(always)] fn load_block_u32(self, from: &Block<u32, 4>) -> [u32; 4] { from.0 }
    #[inline(always)] fn store_block_u16(self, to: &mut Block<u16, 8>, a: [u16; 8]) { to.0 = a }
    #[inline(always)] fn store_block_u32(self, to: &mut Block<u32, 4>, a: [u32; 4]) { to.0 = a }
    #[inline(always)] fn splat_u8(self, value: u8) -> [u8; 16] { [value; 16] }
    #[inline(always)] fn splat_u16(self, value: u16) -> [u16; 8] { [value; 8] }
    #[inline(always)] fn splat_u32(self, value: u32) -> [u32; 4] { [value; 4] }

    #[inline(always)]
    fn bytes(self, a: [u32; 4]) -> [u8; 16] { from_fn(|i| a[i / 4].to_be_bytes()[i % 4]) }
    #[inline(always)]
    fn words(self, a: [u8; 16]) -> [u32; 4] {
        from_fn(|i| u32::from_be_bytes([a[i * 4], a[i * 4 + 1], a[i * 4 + 2], a[i * 4 + 3]]))
    }
    #[inline(always)]
    fn bytes_of_u16(self, a: [u16; 8]) -> [u8; 16] { from_fn(|i| a[i / 2].to_be_bytes()[i % 2]) }
    #[inline(always)]
    fn u16_of_bytes(self, a: [u8; 16]) -> [u16; 8] {
        from_fn(|i| u16::from_be_bytes([a[i * 2], a[i * 2 + 1]]))
    }

    #[inline(always)] fn and(self, a: [u32; 4], b: [u32; 4]) -> [u32; 4] { each!(a, b, |x, y| x & y) }
    #[inline(always)] fn or(self, a: [u32; 4], b: [u32; 4]) -> [u32; 4] { each!(a, b, |x, y| x | y) }
    #[inline(always)] fn xor(self, a: [u32; 4], b: [u32; 4]) -> [u32; 4] { each!(a, b, |x, y| x ^ y) }
    #[inline(always)]
    fn select(self, mask: [u32; 4], yes: [u32; 4], no: [u32; 4]) -> [u32; 4] {
        from_fn(|i| (yes[i] & mask[i]) | (no[i] & !mask[i]))
    }

    #[inline(always)]
    fn add_saturating_u8(self, a: [u8; 16], b: [u8; 16]) -> [u8; 16] { each!(a, b, |x, y| x.saturating_add(y)) }
    #[inline(always)]
    fn sub_saturating_u8(self, a: [u8; 16], b: [u8; 16]) -> [u8; 16] { each!(a, b, |x, y| x.saturating_sub(y)) }
    #[inline(always)]
    fn average_u8(self, a: [u8; 16], b: [u8; 16]) -> [u8; 16] { each!(a, b, |x, y| ((x as u16 + y as u16 + 1) >> 1) as u8) }
    #[inline(always)] fn min_u8(self, a: [u8; 16], b: [u8; 16]) -> [u8; 16] { each!(a, b, |x, y| x.min(y)) }
    #[inline(always)] fn max_u8(self, a: [u8; 16], b: [u8; 16]) -> [u8; 16] { each!(a, b, |x, y| x.max(y)) }
    #[inline(always)]
    fn mul_even_u8(self, a: [u8; 16], b: [u8; 16]) -> [u16; 8] { from_fn(|i| a[i * 2] as u16 * b[i * 2] as u16) }
    #[inline(always)]
    fn mul_odd_u8(self, a: [u8; 16], b: [u8; 16]) -> [u16; 8] { from_fn(|i| a[i * 2 + 1] as u16 * b[i * 2 + 1] as u16) }
    #[inline(always)]
    fn high_bytes(self, even: [u16; 8], odd: [u16; 8]) -> [u8; 16] {
        from_fn(|i| ((if i % 2 == 0 { even[i / 2] } else { odd[i / 2] }) >> 8) as u8)
    }
    #[inline(always)]
    fn permute(self, a: [u8; 16], b: [u8; 16], which: [u8; 16]) -> [u8; 16] {
        each!(which, |w| { let at = (w & 31) as usize; if at < 16 { a[at] } else { b[at - 16] } })
    }

    #[inline(always)] fn add_u16(self, a: [u16; 8], b: [u16; 8]) -> [u16; 8] { each!(a, b, |x, y| x.wrapping_add(y)) }
    #[inline(always)] fn sub_u16(self, a: [u16; 8], b: [u16; 8]) -> [u16; 8] { each!(a, b, |x, y| x.wrapping_sub(y)) }
    #[inline(always)]
    fn shl_u16<const BITS: u16>(self, a: [u16; 8]) -> [u16; 8] { const { assert!(BITS < 16) }; each!(a, |x| x << BITS) }
    #[inline(always)]
    fn shr_u16<const BITS: u16>(self, a: [u16; 8]) -> [u16; 8] { const { assert!(BITS < 16) }; each!(a, |x| x >> BITS) }

    #[inline(always)] fn add_u32(self, a: [u32; 4], b: [u32; 4]) -> [u32; 4] { each!(a, b, |x, y| x.wrapping_add(y)) }
    #[inline(always)] fn sub_u32(self, a: [u32; 4], b: [u32; 4]) -> [u32; 4] { each!(a, b, |x, y| x.wrapping_sub(y)) }
    #[inline(always)]
    fn shl_u32<const BITS: u32>(self, a: [u32; 4]) -> [u32; 4] { const { assert!(BITS < 32) }; each!(a, |x| x << BITS) }
    #[inline(always)]
    fn shr_u32<const BITS: u32>(self, a: [u32; 4]) -> [u32; 4] { const { assert!(BITS < 32) }; each!(a, |x| x >> BITS) }
    #[inline(always)]
    fn equal_u32(self, a: [u32; 4], b: [u32; 4]) -> [u32; 4] { each!(a, b, |x, y| if x == y { !0 } else { 0 }) }

    #[inline(always)]
    fn pack_pixels(self, a: [u32; 4], b: [u32; 4]) -> [u16; 8] {
        from_fn(|i| {
            let p = if i < 4 { a[i] } else { b[i - 4] };
            ((p >> 9 & 0x8000) | (p >> 9 & 0x7C00) | (p >> 6 & 0x03E0) | (p >> 3 & 0x001F)) as u16
        })
    }
    #[inline(always)]
    fn unpack_pixels(self, a: [u16; 8]) -> ([u32; 4], [u32; 4]) {
        let one = |p: u16| {
            let p = p as u32;
            let top = if p & 0x8000 != 0 { 0xFF00_0000 } else { 0 };
            top | (p & 0x7C00) << 6 | (p & 0x03E0) << 3 | (p & 0x001F)
        };
        (from_fn(|i| one(a[i])), from_fn(|i| one(a[i + 4])))
    }
}
