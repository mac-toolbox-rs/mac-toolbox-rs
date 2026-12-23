//! Loops over rows of pixels, for drawing into an off-screen picture.
//!
//! A 32-bit pixel is `0x00RRGGBB`, a 16-bit one five bits each of red, green and
//! blue below an unused top bit: QuickDraw's direct pixels, as
//! `mac_toolbox::quickdraw::PixelBuffer` has them. Only [`over32`] gives the
//! top byte a meaning; what the others leave in it is not specified, and
//! QuickDraw ignores it.
//!
//! Each function uses AltiVec where the Mac has it, and otherwise a loop for
//! the integer unit that gives the same colors.
//!
//! # Panics
//!
//! The functions with two rows panic when the rows are not equally long.

use crate::lanes::{Kernel, Simd};

/// With AltiVec: the kernel; otherwise the function after it.
macro_rules! choose {
    ($kernel:expr, $plain:expr) => {{
        #[cfg(target_arch = "powerpc")]
        if crate::is_available() {
            // Safety: the processor has AltiVec, and Mac OS knows of it.
            return unsafe { crate::altivec::run($kernel) };
        }
        $plain
    }};
}

#[inline]
fn same_length(a: usize, b: usize) {
    assert!(a == b, "the rows differ in length");
}

/// Calls `f` with each pixel of `row` and the one of `from` at its place.
#[inline(always)]
fn each<T, U: Copy>(row: &mut [T], from: &[U], mut f: impl FnMut(&mut T, U)) {
    same_length(row.len(), from.len());
    for (d, &s) in row.iter_mut().zip(from) {
        f(d, s);
    }
}

/// The products of the bytes at 0 and 16 of `c` with `level`, 16 bits each.
#[inline(always)]
fn mul_pair(c: u32, level: u8) -> u32 {
    if cfg!(target_arch = "m68k") {
        // The 68000 multiplies 16 bits at most. A product of 32 is a call.
        let one = |c: u32| c as u8 as u32 * level as u32;
        one(c >> 16) << 16 | one(c)
    } else {
        (c & 0x00FF_00FF) * level as u32
    }
}

/// Two such products divided by 255, rounded.
#[inline(always)]
fn div_pair(products: u32) -> u32 {
    let t = products + 0x0080_0080;
    ((t + (t >> 8 & 0x00FF_00FF)) >> 8) & 0x00FF_00FF
}

/// The four bytes of a pixel times `level / 255`.
#[inline(always)]
fn scale_pixel(c: u32, level: u8) -> u32 {
    div_pair(mul_pair(c, level)) | div_pair(mul_pair(c >> 8, level)) << 8
}

/// Adds the bytes at 0 and 16, up to 255.
#[inline(always)]
fn add_pair(a: u32, b: u32) -> u32 {
    let sum = (a & 0x00FF_00FF) + (b & 0x00FF_00FF);
    let carry = sum & 0x0100_0100;
    (sum | (carry - (carry >> 8))) & 0x00FF_00FF
}

/// Adds the four bytes of two pixels, each up to 255.
#[inline(always)]
fn add_pixel(a: u32, b: u32) -> u32 {
    add_pair(a, b) | add_pair(a >> 8, b >> 8) << 8
}

// Fill -----------------------------------------------------------------------

struct Fill32<'a>(&'a mut [u32], u32);
impl Kernel for Fill32<'_> {
    type Output = ();
    #[inline(always)]
    fn run<S: Simd>(self, s: S) {
        let color = s.splat_u32(self.1);
        s.update_u32(self.0, #[inline(always)] |_| color);
    }
}

/// Makes every pixel `color`.
pub fn fill32(row: &mut [u32], color: u32) {
    choose!(Fill32(row, color), row.fill(color))
}

struct Fill16<'a>(&'a mut [u16], u16);
impl Kernel for Fill16<'_> {
    type Output = ();
    #[inline(always)]
    fn run<S: Simd>(self, s: S) {
        let color = s.splat_u16(self.1);
        s.update_u16(self.0, #[inline(always)] |_| color);
    }
}

/// Makes every 16-bit pixel `color`.
pub fn fill16(row: &mut [u16], color: u16) {
    choose!(Fill16(row, color), row.fill(color))
}

// Scale ----------------------------------------------------------------------

struct Scale32<'a>(&'a mut [u32], u8);
impl Kernel for Scale32<'_> {
    type Output = ();
    #[inline(always)]
    fn run<S: Simd>(self, s: S) {
        let level = s.splat_u8(self.1);
        s.update_u32(self.0, #[inline(always)] |d| {
            let d = s.bytes(d);
            let even = s.div_255(s.mul_even_u8(d, level));
            let odd = s.div_255(s.mul_odd_u8(d, level));
            s.words(s.high_bytes(even, odd))
        });
    }
}

/// Makes the row darker: 255 leaves it, 0 makes it black.
pub fn scale32(row: &mut [u32], level: u8) {
    choose!(Scale32(row, level), {
        for d in row {
            *d = scale_pixel(*d, level);
        }
    })
}

// Blend ----------------------------------------------------------------------

struct Blend32<'a>(&'a mut [u32], &'a [u32], u8);
impl Kernel for Blend32<'_> {
    type Output = ();
    #[inline(always)]
    fn run<S: Simd>(self, s: S) {
        let (new, old) = (s.splat_u8(self.2), s.splat_u8(255 - self.2));
        s.zip_u32(self.0, self.1, #[inline(always)] |d, c| {
            let (d, c) = (s.bytes(d), s.bytes(c));
            let even = s.add_u16(s.mul_even_u8(d, old), s.mul_even_u8(c, new));
            let odd = s.add_u16(s.mul_odd_u8(d, old), s.mul_odd_u8(c, new));
            s.words(s.high_bytes(s.div_255(even), s.div_255(odd)))
        });
    }
}

/// Mixes `from` into `row`: an `opacity` of 255 gives `from`, 0 leaves `row`,
/// and 128 about half of each. A cross-fade, or a translucent picture.
pub fn blend32(row: &mut [u32], from: &[u32], opacity: u8) {
    same_length(row.len(), from.len());
    choose!(Blend32(row, from, opacity), {
        let (new, old) = (opacity, 255 - opacity);
        each(row, from, |d, c| {
            let one = |d: u32, c: u32| div_pair(mul_pair(d, old) + mul_pair(c, new));
            *d = one(*d, c) | one(*d >> 8, c >> 8) << 8;
        })
    })
}

// Over -----------------------------------------------------------------------

struct Over32<'a>(&'a mut [u32], &'a [u32]);
impl Kernel for Over32<'_> {
    type Output = ();
    #[inline(always)]
    fn run<S: Simd>(self, s: S) {
        // Each pixel's top byte, four times.
        let opacity = s.load_u8(&[0, 0, 0, 0, 4, 4, 4, 4, 8, 8, 8, 8, 12, 12, 12, 12]);
        let full = s.splat_u8(255);
        s.zip_u32(self.0, self.1, #[inline(always)] |d, c| {
            let (d, c) = (s.bytes(d), s.bytes(c));
            let old = s.sub_saturating_u8(full, s.permute(c, c, opacity));
            let even = s.div_255(s.mul_even_u8(d, old));
            let odd = s.div_255(s.mul_odd_u8(d, old));
            s.words(s.add_saturating_u8(s.high_bytes(even, odd), c))
        });
    }
}

/// Draws `from` over `row`, each pixel with an opacity of its own: its top
/// byte, 255 for opaque. The colors of `from` are multiplied by that opacity
/// already ([`premultiply`]). For smooth edges, shadows and glows.
pub fn over32(row: &mut [u32], from: &[u32]) {
    same_length(row.len(), from.len());
    choose!(Over32(row, from), each(row, from, |d, c| {
        *d = add_pixel(scale_pixel(*d, 255 - (c >> 24) as u8), c);
    }))
}

/// A pixel for [`over32`]: `color` (`0x00RRGGBB`) with an opacity.
#[inline]
pub const fn premultiply(color: u32, opacity: u8) -> u32 {
    const fn one(c: u32, a: u32) -> u32 {
        let t = (c & 0xFF) * a + 128;
        (t + (t >> 8)) >> 8
    }
    let a = opacity as u32;
    a << 24 | one(color >> 16, a) << 16 | one(color >> 8, a) << 8 | one(color, a)
}

// Add ------------------------------------------------------------------------

struct Add32<'a>(&'a mut [u32], &'a [u32]);
impl Kernel for Add32<'_> {
    type Output = ();
    #[inline(always)]
    fn run<S: Simd>(self, s: S) {
        s.zip_u32(self.0, self.1, #[inline(always)] |d, c| {
            s.words(s.add_saturating_u8(s.bytes(d), s.bytes(c)))
        });
    }
}

/// Adds the colors of `from` to those of `row`, each up to 255: light on light.
pub fn add32(row: &mut [u32], from: &[u32]) {
    same_length(row.len(), from.len());
    choose!(Add32(row, from), each(row, from, |d, c| *d = add_pixel(*d, c)))
}

// Transparent color ----------------------------------------------------------

struct CopyKeyed32<'a>(&'a mut [u32], &'a [u32], u32);
impl Kernel for CopyKeyed32<'_> {
    type Output = ();
    #[inline(always)]
    fn run<S: Simd>(self, s: S) {
        let colors = s.splat_u32(0x00FF_FFFF);
        let key = s.splat_u32(self.2 & 0x00FF_FFFF);
        s.zip_u32(self.0, self.1, #[inline(always)] |d, c| {
            s.select(s.equal_u32(s.and(c, colors), key), d, c)
        });
    }
}

/// Copies the pixels of `from` that do not have the color `transparent`: a
/// sprite. The top bytes do not count in the comparison.
pub fn copy_keyed32(row: &mut [u32], from: &[u32], transparent: u32) {
    same_length(row.len(), from.len());
    choose!(CopyKeyed32(row, from, transparent), each(row, from, |d, c| {
        if (c ^ transparent) & 0x00FF_FFFF != 0 {
            *d = c;
        }
    }))
}

// 16 and 32 bits -------------------------------------------------------------

struct Widen<'a>(&'a mut [u32], &'a [u16]);
impl Kernel for Widen<'_> {
    type Output = ();
    #[inline(always)]
    fn run<S: Simd>(self, s: S) {
        /// abcde to abcdeabc, in each byte
        #[inline(always)]
        fn spread<S: Simd>(s: S, c: S::U32) -> S::U32 {
            let high = s.and(s.shl_u32::<3>(c), s.splat_u32(0x00F8_F8F8));
            s.or(high, s.and(s.shr_u32::<2>(c), s.splat_u32(0x0007_0707)))
        }
        s.widen_u16(self.0, self.1, #[inline(always)] |c| {
            let (a, b) = s.unpack_pixels(c);
            (spread(s, a), spread(s, b))
        });
    }
}

/// Converts 16-bit pixels to 32-bit ones. White stays white.
pub fn widen16(row: &mut [u32], from: &[u16]) {
    same_length(row.len(), from.len());
    choose!(Widen(row, from), each(row, from, |d, c| {
        let c = c as u32;
        let c = (c & 0x7C00) << 6 | (c & 0x03E0) << 3 | (c & 0x001F);
        *d = c << 3 | (c >> 2 & 0x0007_0707);
    }))
}

struct Narrow<'a>(&'a mut [u16], &'a [u32]);
impl Kernel for Narrow<'_> {
    type Output = ();
    #[inline(always)]
    fn run<S: Simd>(self, s: S) {
        let colors = s.splat_u32(0x00FF_FFFF);
        s.narrow_u32(self.0, self.1, #[inline(always)] |a, b| {
            s.pack_pixels(s.and(a, colors), s.and(b, colors))
        });
    }
}

/// Converts 32-bit pixels to 16-bit ones, without dithering.
pub fn narrow32(row: &mut [u16], from: &[u32]) {
    same_length(row.len(), from.len());
    choose!(Narrow(row, from), each(row, from, |d, c| {
        *d = ((c >> 9 & 0x7C00) | (c >> 6 & 0x03E0) | (c >> 3 & 0x001F)) as u16;
    }))
}

/// The vector code of each loop, run by [`Scalar`]: what AltiVec must give.
/// For the tests, which compare it with the functions above.
///
/// [`Scalar`]: crate::lanes::Scalar
#[doc(hidden)]
pub mod __test {
    use super::*;
    use crate::lanes::Scalar;

    pub fn fill32(row: &mut [u32], color: u32) { Fill32(row, color).run(Scalar) }
    pub fn fill16(row: &mut [u16], color: u16) { Fill16(row, color).run(Scalar) }
    pub fn scale32(row: &mut [u32], level: u8) { Scale32(row, level).run(Scalar) }
    pub fn blend32(row: &mut [u32], from: &[u32], opacity: u8) { Blend32(row, from, opacity).run(Scalar) }
    pub fn over32(row: &mut [u32], from: &[u32]) { Over32(row, from).run(Scalar) }
    pub fn add32(row: &mut [u32], from: &[u32]) { Add32(row, from).run(Scalar) }
    pub fn copy_keyed32(row: &mut [u32], from: &[u32], key: u32) { CopyKeyed32(row, from, key).run(Scalar) }
    pub fn widen16(row: &mut [u32], from: &[u16]) { Widen(row, from).run(Scalar) }
    pub fn narrow32(row: &mut [u16], from: &[u32]) { Narrow(row, from).run(Scalar) }
}
