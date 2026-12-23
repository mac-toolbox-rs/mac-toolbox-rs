use pulp::bytemuck::{Pod, Zeroable};
use pulp::Simd;

/// 16 bytes of numbers at a multiple of 16: what AltiVec loads and stores in
/// one instruction.
///
/// A slice such as `&[f32]` may start anywhere, so a loop over
/// `S::as_simd_f32s` loads each vector with four instructions, wherever the
/// numbers really are. A loop over `&[Aligned<[f32; 4]>]` needs one, because
/// the type says where they are.
///
/// **Copy the 16 bytes out of the slice first** (`for (&a, ..)` or
/// `let mut a = *to;`), use them as vectors, and to change them put them back
/// whole (`*to = a;`). The copy is the one load, and putting it back the one
/// store. Vectors made straight from a reference into the slice give the same
/// numbers, but they are loaded with four instructions again.
///
/// The memory comes from a `Vec` of this type, or from a `TempBuffer` (large
/// blocks outside the partition), which starts at a multiple of 16. Its bytes
/// are turned into this type by [`bytemuck`](pulp::bytemuck), which checks the
/// address and the length (a multiple of 16):
///
/// ```
/// use mac_toolbox_altivec::{dispatch, pulp::{bytemuck, Simd, WithSimd}, Aligned};
///
/// /// The sum of the products of the weights and the inputs.
/// struct Dot<'a>(&'a [Aligned<[f32; 4]>], &'a [Aligned<[f32; 4]>]);
///
/// impl WithSimd for Dot<'_> {
///     type Output = f32;
///     #[inline(always)]
///     fn with_simd<S: Simd>(self, simd: S) -> f32 {
///         let mut sum = simd.splat_f32s(0.0);
///         for (&a, &b) in self.0.iter().zip(self.1) {
///             // One vector with AltiVec, four single numbers without.
///             for (a, b) in a.as_simd::<S>().iter().zip(b.as_simd::<S>()) {
///                 sum = simd.mul_add_e_f32s(*a, *b, sum);
///             }
///         }
///         simd.reduce_sum_f32s(sum)
///     }
/// }
///
/// # let mut buffer = vec![Aligned([0u8; 16]); 64];
/// # let buffer: &mut [u8] = bytemuck::cast_slice_mut(&mut buffer);
/// // `buffer` is a `TempBuffer`, or any other `&mut [u8]` that is aligned.
/// let weights: &mut [Aligned<[f32; 4]>] = bytemuck::cast_slice_mut(buffer);
/// weights.fill(Aligned([1.0, 2.0, 3.0, 4.0]));
/// assert_eq!(dispatch(Dot(weights, weights)), 64.0 * 30.0);
/// ```
///
/// AltiVec ignores the last four bits of an address: an "aligned" load from
/// anywhere else gives the wrong 16 bytes, and no error. That is why the
/// alignment is part of a type here, and not a promise of the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C, align(16))]
pub struct Aligned<T>(pub T);

/// Panics for vectors of more than 16 bytes, which would not find room (no
/// Mac has them). It looks at the type alone, so nothing is left of it in the
/// loop.
#[inline(always)]
fn fits<V>() {
    assert!(size_of::<V>() <= 16, "vectors of more than 16 bytes");
}

macro_rules! aligned {
    ($($t:ident $n:literal $vectors:ident $as_simd:ident $as_mut_simd:ident)*) => { $(
        // Safety: 16 bytes of plain numbers, so no padding, and any bits will do.
        unsafe impl Zeroable for Aligned<[$t; $n]> {}
        // Safety: as above.
        unsafe impl Pod for Aligned<[$t; $n]> {}

        impl Aligned<[$t; $n]> {
            /// The numbers as vectors of `S`: one with AltiVec, single numbers
            /// without. Call it on a copy, not on an element of a slice (see
            /// [`Aligned`]).
            #[inline(always)]
            pub fn as_simd<S: Simd>(&self) -> &[S::$vectors] {
                fits::<S::$vectors>();
                S::$as_simd(&self.0).0
            }

            /// The numbers as vectors of `S`, to change them. Call it on a copy,
            /// and put the copy back (see [`Aligned`]).
            #[inline(always)]
            pub fn as_mut_simd<S: Simd>(&mut self) -> &mut [S::$vectors] {
                fits::<S::$vectors>();
                S::$as_mut_simd(&mut self.0).0
            }
        }
    )* };
}

aligned! {
    f32 4 f32s as_simd_f32s as_mut_simd_f32s
    i32 4 i32s as_simd_i32s as_mut_simd_i32s
    u32 4 u32s as_simd_u32s as_mut_simd_u32s
    i16 8 i16s as_simd_i16s as_mut_simd_i16s
    u16 8 u16s as_simd_u16s as_mut_simd_u16s
    i8 16 i8s as_simd_i8s as_mut_simd_i8s
    u8 16 u8s as_simd_u8s as_mut_simd_u8s
}
