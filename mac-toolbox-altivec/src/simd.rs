//! The operations a kernel is written with.

use core::fmt::Debug;

/// 16 bytes at a multiple of 16, as AltiVec loads and stores them.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Block<T, const N: usize>(pub [T; N]);

mod sealed {
    pub trait Sealed {}
    impl Sealed for crate::lanes::Scalar {}
    #[cfg(target_arch = "powerpc")]
    impl Sealed for crate::altivec::AltiVec {}
}

/// Vectors of 16 bytes, and what can be done with them.
///
/// A [`Kernel`](crate::lanes::Kernel) gets a value of a type with this trait: AltiVec,
/// or [`Scalar`](crate::lanes::Scalar). Both number the elements from the lowest
/// address, and [`bytes`](Self::bytes) and its reverse
/// [`words`](Self::words) see a pixel's bytes in the Mac's order: of the pixel
/// `0x00RRGGBB`, byte 0 is `00` and byte 3 is `BB`.
///
/// Names end in the type of the elements they work on. Operations that only
/// look at bits ([`xor`](Self::xor), [`select`](Self::select)) are for `U32`.
///
/// The loops over slices come at the end: [`update_u32`](Self::update_u32),
/// [`zip_u32`](Self::zip_u32) and the others.
#[allow(missing_docs)]
pub trait Simd: Copy + Debug + sealed::Sealed {
    /// Sixteen `u8`.
    type U8: Copy;
    /// Eight `u16`.
    type U16: Copy;
    /// Four `u32`.
    type U32: Copy;

    /// Whether this is AltiVec.
    const IS_ALTIVEC: bool;

    // Making vectors ---------------------------------------------------------

    fn load_u8(self, from: &[u8; 16]) -> Self::U8;
    fn load_u16(self, from: &[u16; 8]) -> Self::U16;
    fn load_u32(self, from: &[u32; 4]) -> Self::U32;
    fn to_array_u8(self, a: Self::U8) -> [u8; 16];
    fn to_array_u16(self, a: Self::U16) -> [u16; 8];
    fn to_array_u32(self, a: Self::U32) -> [u32; 4];
    /// The same number in every element.
    fn splat_u8(self, value: u8) -> Self::U8;
    fn splat_u16(self, value: u16) -> Self::U16;
    fn splat_u32(self, value: u32) -> Self::U32;

    // The same 16 bytes as another type --------------------------------------

    fn bytes(self, a: Self::U32) -> Self::U8;
    fn words(self, a: Self::U8) -> Self::U32;
    fn bytes_of_u16(self, a: Self::U16) -> Self::U8;
    fn u16_of_bytes(self, a: Self::U8) -> Self::U16;

    // Bits -------------------------------------------------------------------

    fn and(self, a: Self::U32, b: Self::U32) -> Self::U32;
    fn or(self, a: Self::U32, b: Self::U32) -> Self::U32;
    fn xor(self, a: Self::U32, b: Self::U32) -> Self::U32;
    /// The bits of `yes` where `mask` has ones, those of `no` where it has zeros.
    fn select(self, mask: Self::U32, yes: Self::U32, no: Self::U32) -> Self::U32;

    // Bytes ------------------------------------------------------------------

    /// Adds, with 255 where the sum is larger.
    fn add_saturating_u8(self, a: Self::U8, b: Self::U8) -> Self::U8;
    /// Subtracts, with 0 where the difference is less.
    fn sub_saturating_u8(self, a: Self::U8, b: Self::U8) -> Self::U8;
    /// The average, a half rounded up.
    fn average_u8(self, a: Self::U8, b: Self::U8) -> Self::U8;
    fn min_u8(self, a: Self::U8, b: Self::U8) -> Self::U8;
    fn max_u8(self, a: Self::U8, b: Self::U8) -> Self::U8;
    /// The full products of the bytes 0, 2, 4, ...
    fn mul_even_u8(self, a: Self::U8, b: Self::U8) -> Self::U16;
    /// The full products of the bytes 1, 3, 5, ...
    fn mul_odd_u8(self, a: Self::U8, b: Self::U8) -> Self::U16;
    /// Undoes `mul_even_u8` and `mul_odd_u8` for products scaled back to the
    /// high byte: that byte of each `u16`, in turn from `even` and `odd`.
    fn high_bytes(self, even: Self::U16, odd: Self::U16) -> Self::U8;
    /// Any 16 of the 32 bytes of `a` (0 to 15) and `b` (16 to 31). Each byte
    /// of `which` picks one by its low five bits.
    fn permute(self, a: Self::U8, b: Self::U8, which: Self::U8) -> Self::U8;

    // u16 --------------------------------------------------------------------

    /// Adds, without the carry.
    fn add_u16(self, a: Self::U16, b: Self::U16) -> Self::U16;
    /// Subtracts, without the borrow.
    fn sub_u16(self, a: Self::U16, b: Self::U16) -> Self::U16;
    /// Shifts by `BITS`, 0 to 15.
    fn shl_u16<const BITS: u16>(self, a: Self::U16) -> Self::U16;
    fn shr_u16<const BITS: u16>(self, a: Self::U16) -> Self::U16;

    // u32 --------------------------------------------------------------------

    /// Adds, without the carry.
    fn add_u32(self, a: Self::U32, b: Self::U32) -> Self::U32;
    /// Subtracts, without the borrow.
    fn sub_u32(self, a: Self::U32, b: Self::U32) -> Self::U32;
    /// Shifts by `BITS`, 0 to 31.
    fn shl_u32<const BITS: u32>(self, a: Self::U32) -> Self::U32;
    fn shr_u32<const BITS: u32>(self, a: Self::U32) -> Self::U32;
    /// A mask for [`select`](Self::select): all ones where the two are equal.
    fn equal_u32(self, a: Self::U32, b: Self::U32) -> Self::U32;

    // Pixels -----------------------------------------------------------------

    /// Eight 32-bit pixels as 16-bit ones: the upper five bits of red, green
    /// and blue, and in the top bit the lowest bit of the unused byte.
    fn pack_pixels(self, a: Self::U32, b: Self::U32) -> Self::U16;
    /// Eight 16-bit pixels as 32-bit ones with each color in the lower five
    /// bits of its byte, and the unused byte 0 or 255 as the top bit says.
    fn unpack_pixels(self, a: Self::U16) -> (Self::U32, Self::U32);

    /// `x * y / 255` for bytes, rounded to the nearest, from the product:
    /// the result is in the high byte ([`high_bytes`](Self::high_bytes)
    /// collects it). Right for any sum of products up to 255 * 255.
    #[inline(always)]
    fn div_255(self, product: Self::U16) -> Self::U16 {
        let t = self.add_u16(product, self.splat_u16(128));
        self.add_u16(t, self.shr_u16::<8>(t))
    }

    // Loops ------------------------------------------------------------------
    //
    // The loops over whole blocks count by hand, and use pointers, so that
    // they are as good in a program optimized for size: iterators are not
    // always inlined there.

    #[doc(hidden)]
    fn load_block_u16(self, from: &Block<u16, 8>) -> Self::U16;
    #[doc(hidden)]
    fn load_block_u32(self, from: &Block<u32, 4>) -> Self::U32;
    #[doc(hidden)]
    fn store_block_u16(self, to: &mut Block<u16, 8>, a: Self::U16);
    #[doc(hidden)]
    fn store_block_u32(self, to: &mut Block<u32, 4>, a: Self::U32);

    /// Replaces each four elements of `row` by what `f` makes of them.
    ///
    /// At the ends of the row, where fewer than four are left, `f` gets zeros
    /// for the others, and what it makes of those is dropped. Which pixels come
    /// together depends on where the row starts in memory, so `f` should treat
    /// each element alike. The same holds for the other loops.
    #[inline(always)]
    fn update_u32(self, row: &mut [u32], mut f: impl FnMut(Self::U32) -> Self::U32) {
        let (head, body, tail) = blocks_mut(row);
        self.update_ends_u32(head, &mut f);
        let mut i = 0;
        while i < body.len() {
            // Safety: i is less than the length.
            let block = unsafe { body.get_unchecked_mut(i) };
            let a = self.load_block_u32(block);
            self.store_block_u32(block, f(a));
            i += 1;
        }
        self.update_ends_u32(tail, &mut f);
    }

    #[doc(hidden)]
    #[inline(always)]
    fn update_ends_u32(self, row: &mut [u32], f: &mut impl FnMut(Self::U32) -> Self::U32) {
        for part in row.chunks_mut(4) {
            let mut block = Block([0; 4]);
            block.0[..part.len()].copy_from_slice(part);
            let a = self.load_block_u32(&block);
            self.store_block_u32(&mut block, f(a));
            part.copy_from_slice(&block.0[..part.len()]);
        }
    }

    /// Replaces each four elements of `row` by what `f` makes of them and of
    /// the four of `with` at the same place.
    ///
    /// # Panics
    ///
    /// When the two are not equally long.
    #[inline(always)]
    fn zip_u32(
        self,
        row: &mut [u32],
        with: &[u32],
        mut f: impl FnMut(Self::U32, Self::U32) -> Self::U32,
    ) {
        assert!(row.len() == with.len(), "the rows differ in length");
        let (head, body, tail) = blocks_mut(row);
        let (with_head, with) = with.split_at(head.len());
        let (with_body, with_tail) = with.split_at(body.len() * 4);
        self.zip_ends_u32(head, with_head, &mut f);
        let mut i = 0;
        while i < body.len() {
            // Safety: i is less than the length, and `with_body` has four
            // elements for each block.
            let (block, other) = unsafe {
                (body.get_unchecked_mut(i), &*with_body.as_ptr().add(i * 4).cast::<[u32; 4]>())
            };
            let (a, b) = (self.load_block_u32(block), self.load_u32(other));
            self.store_block_u32(block, f(a, b));
            i += 1;
        }
        self.zip_ends_u32(tail, with_tail, &mut f);
    }

    #[doc(hidden)]
    #[inline(always)]
    fn zip_ends_u32(
        self,
        row: &mut [u32],
        with: &[u32],
        f: &mut impl FnMut(Self::U32, Self::U32) -> Self::U32,
    ) {
        for (part, other) in row.chunks_mut(4).zip(with.chunks(4)) {
            let (mut a, mut b) = (Block([0; 4]), Block([0; 4]));
            a.0[..part.len()].copy_from_slice(part);
            b.0[..part.len()].copy_from_slice(other);
            let result = f(self.load_block_u32(&a), self.load_block_u32(&b));
            self.store_block_u32(&mut a, result);
            part.copy_from_slice(&a.0[..part.len()]);
        }
    }

    /// As [`update_u32`](Self::update_u32), eight `u16` at a time.
    #[inline(always)]
    fn update_u16(self, row: &mut [u16], mut f: impl FnMut(Self::U16) -> Self::U16) {
        let (head, body, tail) = blocks_mut(row);
        self.update_ends_u16(head, &mut f);
        let mut i = 0;
        while i < body.len() {
            // Safety: i is less than the length.
            let block = unsafe { body.get_unchecked_mut(i) };
            let a = self.load_block_u16(block);
            self.store_block_u16(block, f(a));
            i += 1;
        }
        self.update_ends_u16(tail, &mut f);
    }

    #[doc(hidden)]
    #[inline(always)]
    fn update_ends_u16(self, row: &mut [u16], f: &mut impl FnMut(Self::U16) -> Self::U16) {
        for part in row.chunks_mut(8) {
            let mut block = Block([0; 8]);
            block.0[..part.len()].copy_from_slice(part);
            let a = self.load_block_u16(&block);
            self.store_block_u16(&mut block, f(a));
            part.copy_from_slice(&block.0[..part.len()]);
        }
    }

    /// Fills `to` with what `f` makes of `from`: two vectors for each eight
    /// `u16`.
    ///
    /// # Panics
    ///
    /// When the two are not equally long.
    #[inline(always)]
    fn widen_u16(
        self,
        to: &mut [u32],
        from: &[u16],
        mut f: impl FnMut(Self::U16) -> (Self::U32, Self::U32),
    ) {
        assert!(to.len() == from.len(), "the rows differ in length");
        let (head, body, _) = blocks_mut::<u32, 4>(to);
        let (start, pairs) = (head.len(), body.len() / 2);
        let (to_head, to) = to.split_at_mut(start);
        let (from_head, from) = from.split_at(start);
        let (to_body, to_tail) = to.split_at_mut(pairs * 8);
        let (from_body, from_tail) = from.split_at(pairs * 8);
        self.widen_ends_u16(to_head, from_head, &mut f);
        let mut i = 0;
        while i < pairs {
            // Safety: i is less than the number of pairs of blocks, which
            // `to_body` is made of, and `from_body` has eight elements for each.
            let (pair, other) = unsafe {
                (
                    &mut *to_body.as_mut_ptr().cast::<[Block<u32, 4>; 2]>().add(i),
                    &*from_body.as_ptr().add(i * 8).cast::<[u16; 8]>(),
                )
            };
            let (high, low) = f(self.load_u16(other));
            self.store_block_u32(&mut pair[0], high);
            self.store_block_u32(&mut pair[1], low);
            i += 1;
        }
        self.widen_ends_u16(to_tail, from_tail, &mut f);
    }

    #[doc(hidden)]
    #[inline(always)]
    fn widen_ends_u16(
        self,
        to: &mut [u32],
        from: &[u16],
        f: &mut impl FnMut(Self::U16) -> (Self::U32, Self::U32),
    ) {
        for (part, other) in to.chunks_mut(8).zip(from.chunks(8)) {
            let mut block = Block([0; 8]);
            block.0[..other.len()].copy_from_slice(other);
            let (high, low) = f(self.load_block_u16(&block));
            let all = [self.to_array_u32(high), self.to_array_u32(low)];
            part.copy_from_slice(&all.as_flattened()[..part.len()]);
        }
    }

    /// Fills `to` with what `f` makes of `from`: eight `u16` for each two
    /// vectors.
    ///
    /// # Panics
    ///
    /// When the two are not equally long.
    #[inline(always)]
    fn narrow_u32(
        self,
        to: &mut [u16],
        from: &[u32],
        mut f: impl FnMut(Self::U32, Self::U32) -> Self::U16,
    ) {
        assert!(to.len() == from.len(), "the rows differ in length");
        let (head, body, tail) = blocks_mut::<u16, 8>(to);
        let (from_head, from) = from.split_at(head.len());
        let (from_body, from_tail) = from.split_at(body.len() * 8);
        self.narrow_ends_u32(head, from_head, &mut f);
        let mut i = 0;
        while i < body.len() {
            // Safety: i is less than the length, and `from_body` has eight
            // elements for each block.
            let (block, pair) = unsafe {
                (body.get_unchecked_mut(i), &*from_body.as_ptr().add(i * 8).cast::<[[u32; 4]; 2]>())
            };
            let (a, b) = (self.load_u32(&pair[0]), self.load_u32(&pair[1]));
            self.store_block_u16(block, f(a, b));
            i += 1;
        }
        self.narrow_ends_u32(tail, from_tail, &mut f);
    }

    #[doc(hidden)]
    #[inline(always)]
    fn narrow_ends_u32(
        self,
        to: &mut [u16],
        from: &[u32],
        f: &mut impl FnMut(Self::U32, Self::U32) -> Self::U16,
    ) {
        for (part, other) in to.chunks_mut(8).zip(from.chunks(8)) {
            let mut blocks = [Block([0; 4]); 2];
            for (i, &pixel) in other.iter().enumerate() {
                blocks[i / 4].0[i % 4] = pixel;
            }
            let all = self.to_array_u16(f(self.load_block_u32(&blocks[0]), self.load_block_u32(&blocks[1])));
            part.copy_from_slice(&all[..part.len()]);
        }
    }
}

mod element {
    /// The integers that [`blocks_mut`](super::blocks_mut) can cut into blocks.
    pub trait Element: Copy {}
    impl Element for u16 {}
    impl Element for u32 {}
}

/// The part of a row that is made of whole aligned blocks, and what is before
/// and after it. (All of the row is before it when its elements are not at
/// multiples of their size, as can be on a 68k Mac.)
#[inline(always)]
fn blocks_mut<T: element::Element, const N: usize>(
    row: &mut [T],
) -> (&mut [T], &mut [Block<T, N>], &mut [T]) {
    const { assert!(size_of::<Block<T, N>>() == 16 && size_of::<T>() * N == 16) };
    // Safety: a block is N integers without padding, and any bits are integers.
    unsafe { row.align_to_mut() }
}
