//! altivec_check: AltiVec against the same operations done by the integer
//! unit, on the Mac it runs on (std; no `unsafe`).
//!
//! 1. Every operation of `Simd` on random vectors.
//! 2. Every loop of `pixels` for rows that start at each place in a block.
//! 3. A loop on floats written with `pulp`, which programs use for their own
//!    loops. (Its operations one by one: `pulp-check` in our fork of pulp.)
//!    The same with `Aligned` numbers in temporary memory.
//! 4. All that from several threads at once for a few seconds. On Mac OS 9
//!    these are preemptive tasks, which lose the vector registers that are not
//!    marked in VRSAVE when the system switches between them. A compiler that
//!    does not mark them fails here.
//!
//! On a Mac without AltiVec it checks that the crate works without it. The last
//! line is `altivec_check: ok (AltiVec)`, `ok (no AltiVec)` or `FAILED`.
#![forbid(unsafe_code)]

use mac_toolbox_altivec::pixels::{self, __test as scalar};
use mac_toolbox_altivec::is_available;
use mac_toolbox_altivec::lanes::{dispatch, Kernel, Scalar, Simd};
use mac_toolbox_altivec::pulp::{self, as_arrays, bytemuck, WithSimd};
use mac_toolbox_altivec::Aligned as Aligned16;
use mac_toolbox_core::memplan::TempBuffer;
use std::time::{Duration, Instant};

struct Random(u32);
impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
}

#[inline(always)]
fn w8<S: Simd>(s: S, v: S::U8) -> [u32; 4] {
    s.to_array_u32(s.words(v))
}
#[inline(always)]
fn w16<S: Simd>(s: S, v: S::U16) -> [u32; 4] {
    w8(s, s.bytes_of_u16(v))
}
#[inline(always)]
fn w32<S: Simd>(s: S, v: S::U32) -> [u32; 4] {
    s.to_array_u32(v)
}

/// Every operation once. The results are in a fixed order, as `u32`s.
#[derive(Clone, Copy)]
struct Operations([[u32; 4]; 3]);
impl Kernel for Operations {
    type Output = [[u32; 4]; 38];
    #[inline(always)]
    fn run<S: Simd>(self, s: S) -> Self::Output {
        let [a, b, c] = self.0.map(#[inline(always)] |v| s.load_u32(&v));
        let (a8, b8, c8) = (s.bytes(a), s.bytes(b), s.bytes(c));
        let (a16, b16) = (s.u16_of_bytes(a8), s.u16_of_bytes(b8));
        let (high, low) = s.unpack_pixels(a16);
        [
            w32(s, a),
            w8(s, s.load_u8(&s.to_array_u8(a8))),
            w16(s, s.load_u16(&s.to_array_u16(a16))),
            w8(s, s.splat_u8(self.0[0][0] as u8)),
            w16(s, s.splat_u16(self.0[0][0] as u16)),
            w32(s, s.splat_u32(self.0[0][0])),
            w32(s, s.and(a, b)),
            w32(s, s.or(a, b)),
            w32(s, s.xor(a, b)),
            w32(s, s.select(c, a, b)),
            w8(s, s.add_saturating_u8(a8, b8)),
            w8(s, s.sub_saturating_u8(a8, b8)),
            w8(s, s.average_u8(a8, b8)),
            w8(s, s.min_u8(a8, b8)),
            w8(s, s.max_u8(a8, b8)),
            w16(s, s.mul_even_u8(a8, b8)),
            w16(s, s.mul_odd_u8(a8, b8)),
            w8(s, s.high_bytes(a16, b16)),
            w8(s, s.permute(a8, b8, c8)),
            w16(s, s.add_u16(a16, b16)),
            w16(s, s.sub_u16(a16, b16)),
            w16(s, s.shl_u16::<0>(a16)),
            w16(s, s.shl_u16::<15>(a16)),
            w16(s, s.shr_u16::<8>(a16)),
            w16(s, s.shr_u16::<15>(a16)),
            w32(s, s.add_u32(a, b)),
            w32(s, s.sub_u32(a, b)),
            w32(s, s.shl_u32::<3>(a)),
            w32(s, s.shl_u32::<31>(a)),
            w32(s, s.shr_u32::<16>(a)),
            w32(s, s.shr_u32::<31>(a)),
            w32(s, s.equal_u32(a, b)),
            w32(s, s.equal_u32(a, a)),
            w32(s, s.equal_u32(s.and(a, c), s.and(b, c))),
            w16(s, s.pack_pixels(a, b)),
            w32(s, high),
            w32(s, low),
            w16(s, s.div_255(s.mul_odd_u8(a8, b8))),
        ]
    }
}

fn operations(random: &mut Random) -> Result<(), String> {
    let mut kernel = Operations([[0; 4]; 3].map(|v| v.map(|_| random.next())));
    kernel.0[1][2] = kernel.0[0][2]; // something for equal_u32 to find
    let (got, want) = (dispatch(kernel), kernel.run(Scalar));
    match (0..want.len()).find(|&i| got[i] != want[i]) {
        Some(i) => Err(format!("operation {i} on {:08x?}: {:08x?}, not {:08x?}", kernel.0, got[i], want[i])),
        None => Ok(()),
    }
}

/// What the loops work on: rows of `N` pixels, `start` and `other` pixels
/// after a multiple of 16 bytes or so (the allocator says).
struct Rows {
    row: Vec<u32>,
    row16: Vec<u16>,
    from: Vec<u32>,
    from16: Vec<u16>,
}

fn loops(random: &mut Random, start: usize, other: usize, n: usize) -> Result<(), String> {
    let r = Rows {
        row: (0..start + n + 5).map(|_| random.next()).collect(),
        row16: (0..start + n + 5).map(|_| random.next() as u16).collect(),
        from: (0..other + n).map(|i| if i % 3 == 0 { 0x00FF_00FF } else { random.next() }).collect(),
        from16: (0..other + n).map(|_| random.next() as u16).collect(),
    };
    let (from, from16) = (&r.from[other..], &r.from16[other..]);
    let x = random.next();
    let (byte, key) = (x as u8, 0x00FF_00FF);

    macro_rules! check {
        ($name:ident, $row:ident $(, $arg:expr)*) => {
            let (mut got, mut want) = (r.$row.clone(), r.$row.clone());
            pixels::$name(&mut got[start..start + n] $(, $arg)*);
            scalar::$name(&mut want[start..start + n] $(, $arg)*);
            if let Some(i) = (0..got.len()).find(|&i| got[i] != want[i]) {
                return Err(format!("{} from {start}, {other}, of {n}: at {i} {:08x}, not {:08x}",
                    stringify!($name), got[i], want[i]));
            }
        };
    }
    check!(fill32, row, x);
    check!(fill16, row16, x as u16);
    check!(scale32, row, byte);
    check!(blend32, row, from, byte);
    check!(over32, row, from);
    check!(add32, row, from);
    check!(copy_keyed32, row, from, key);
    check!(widen16, row, from16);
    check!(narrow32, row16, from);
    Ok(())
}

/// The sum of the products of two slices, 16 at a time.
struct Dot<'a>(&'a [f32], &'a [f32]);
impl WithSimd for Dot<'_> {
    type Output = f32;
    #[inline(always)]
    fn with_simd<S: pulp::Simd>(self, s: S) -> f32 {
        let ((a, a_rest), (b, b_rest)) = (S::as_simd_f32s(self.0), S::as_simd_f32s(self.1));
        let ((a4, a), (b4, b)) = (as_arrays::<4, _>(a), as_arrays::<4, _>(b));
        let mut sums = [s.splat_f32s(0.0); 4];
        for (a, b) in a4.iter().zip(b4) {
            for i in 0..4 {
                sums[i] = s.mul_add_e_f32s(a[i], b[i], sums[i]);
            }
        }
        for (a, b) in a.iter().zip(b) {
            sums[0] = s.mul_add_e_f32s(*a, *b, sums[0]);
        }
        let sum = s.add_f32s(s.add_f32s(sums[0], sums[1]), s.add_f32s(sums[2], sums[3]));
        s.reduce_sum_f32s(sum) + a_rest.iter().zip(b_rest).map(|(a, b)| a * b).sum::<f32>()
    }
}

/// Whole numbers, whose sum has the same bits in any order.
fn dots(random: &mut Random, start: usize, n: usize) -> Result<(), String> {
    let mut numbers = |range: u32| -> Vec<f32> {
        (0..start + n).map(|_| (random.next() % range) as f32 - (range / 2) as f32).collect()
    };
    let (a, b) = (numbers(31), numbers(17));
    let (a, b) = (&a[start..], &b[start..]);
    let want: f32 = a.iter().zip(b).map(|(a, b)| a * b).sum();
    let got = mac_toolbox_altivec::dispatch(Dot(a, b));
    if got == want { Ok(()) } else { Err(format!("dot product from {start} of {n}: {got}, not {want}")) }
}

/// Adds `a` times `x` to `y` and returns the sum of their products from before:
/// an aligned load of each, and an aligned store.
struct MulAdd<'a>(f32, &'a [Aligned16<[f32; 4]>], &'a mut [Aligned16<[f32; 4]>]);
impl WithSimd for MulAdd<'_> {
    type Output = f32;
    #[inline(always)]
    fn with_simd<S: pulp::Simd>(self, s: S) -> f32 {
        let (a, mut sum) = (s.splat_f32s(self.0), s.splat_f32s(0.0));
        for (&x, to) in self.1.iter().zip(self.2) {
            let mut y = *to;
            for (x, y) in x.as_simd::<S>().iter().zip(y.as_mut_simd::<S>()) {
                sum = s.mul_add_e_f32s(*x, *y, sum);
                *y = s.mul_add_e_f32s(*x, a, *y);
            }
            *to = y;
        }
        s.reduce_sum_f32s(sum)
    }
}

/// Whole numbers again, in two buffers of temporary memory of `n` vectors.
fn aligned(random: &mut Random, n: usize) -> Result<(), String> {
    let buffer = || TempBuffer::new(n * 16).ok_or("no temporary memory");
    let (mut x, mut y) = (buffer()?, buffer()?);
    let x: &mut [Aligned16<[f32; 4]>] = bytemuck::try_cast_slice_mut(&mut x).map_err(|e| format!("x: {e:?}"))?;
    let y: &mut [Aligned16<[f32; 4]>] = bytemuck::try_cast_slice_mut(&mut y).map_err(|e| format!("y: {e:?}"))?;
    for number in x.iter_mut().chain(y.iter_mut()).flat_map(|v| &mut v.0) {
        *number = (random.next() % 31) as f32 - 15.0;
    }
    let pairs = || x.iter().flat_map(|v| v.0).zip(y.iter().flat_map(|v| v.0));
    let want_sum: f32 = pairs().map(|(x, y)| x * y).sum();
    let want: Vec<f32> = pairs().map(|(x, y)| 3.0 * x + y).collect();
    let sum = mac_toolbox_altivec::dispatch(MulAdd(3.0, x, y));
    if sum == want_sum && y.iter().flat_map(|v| v.0).eq(want) {
        Ok(())
    } else {
        Err(format!("aligned loop of {n} vectors: sum {sum}, not {want_sum}, or wrong numbers"))
    }
}

/// Pixels at a multiple of 16 bytes: what `Mix` computes depends on how the
/// row is divided into vectors.
#[derive(Clone, PartialEq)]
#[repr(align(16))]
struct Aligned([u32; 256]);

/// A long kernel that keeps many vector registers in use, so that a task
/// switch in the middle is likely.
struct Mix<'a>(&'a mut [u32]);
impl Kernel for Mix<'_> {
    type Output = [u32; 4];
    #[inline(always)]
    fn run<S: Simd>(self, s: S) -> [u32; 4] {
        let mut state: [S::U32; 8] = [1u32, 2, 3, 4, 5, 6, 7, 8]
            .map(#[inline(always)] |i| s.splat_u32(i.wrapping_mul(0x9E37_79B9)));
        for _ in 0..64 {
            s.update_u32(self.0, #[inline(always)] |v| {
                state[0] = s.add_u32(state[0], v);
                state[1] = s.xor(state[1], state[0]);
                state[2] = s.add_u32(state[2], s.shl_u32::<5>(state[1]));
                state[3] = s.xor(state[3], s.shr_u32::<7>(state[2]));
                state[4] = s.add_u32(state[4], state[3]);
                state[5] = s.xor(state[5], s.shl_u32::<9>(state[4]));
                state[6] = s.add_u32(state[6], state[5]);
                state[7] = s.xor(state[7], s.shr_u32::<11>(state[6]));
                state[7]
            });
        }
        s.to_array_u32(state.into_iter().reduce(#[inline(always)] |a, b| s.xor(a, b)).unwrap_or(state[0]))
    }
}

/// One thread's share of the third part; gives the rounds done.
fn busy(seed: u32, time: Duration) -> Result<u32, String> {
    let mut random = Random(seed);
    let start = Instant::now();
    let (mut rounds, mut wrong, mut first) = (0, 0, String::new());
    let row = Aligned([0; 256].map(|_| random.next()));
    let mut plain = row.clone();
    let want = Mix(&mut plain.0).run(Scalar);
    while start.elapsed() < time {
        for _ in 0..20 {
            let mut fast = row.clone();
            let got = dispatch(Mix(&mut fast.0));
            rounds += 1;
            if got != want || fast != plain {
                wrong += 1;
                if first.is_empty() {
                    first = format!("{got:08x?}, not {want:08x?}");
                }
            }
        }
        let n = random.next() as usize % 200;
        loops(&mut random, n % 8, n % 7, n)?;
        dots(&mut random, n % 5, 4 * n)?;
    }
    if wrong == 0 { Ok(rounds) } else { Err(format!("{wrong} of {rounds} rounds wrong, the first {first}")) }
}

fn check() -> Result<(), String> {
    let mut random = Random(0x1D87_2B41);
    for _ in 0..2000 {
        operations(&mut random)?;
    }
    println!("operations ok");
    for start in 0..8 {
        for other in 0..8 {
            for n in [0, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 64, 100] {
                loops(&mut random, start, other, n)?;
            }
        }
    }
    // Rows longer than a 16-bit offset reaches (32 KB): CodeWarrior Pro 5 is
    // said to go wrong from about 3500 bytes.
    for n in [875, 1024, 5000, 9000] {
        for (start, other) in [(0, 0), (1, 0), (3, 2)] {
            loops(&mut random, start, other, n)?;
        }
    }
    println!("loops ok");
    for n in (0..70).chain([896, 4864, 9000]) {
        for start in 0..4 {
            dots(&mut random, start, n)?;
        }
    }
    println!("pulp ok");
    for n in (0..40).chain([224, 1216, 9000]) {
        aligned(&mut random, n)?;
    }
    println!("aligned ok");
    let time = Duration::from_secs(8);
    let threads: Vec<_> = (1..=3u32).map(|i| std::thread::spawn(move || busy(i * 0x0101_4567, time))).collect();
    let mut results = vec![("main".to_string(), busy(77, time))];
    for (i, thread) in threads.into_iter().enumerate() {
        results.push((format!("thread {}", i + 1), thread.join().unwrap_or_else(|_| Err("panicked".into()))));
    }
    let mut all = Ok(());
    for (who, result) in results {
        match result {
            Ok(rounds) => println!("{who}: {rounds} rounds ok"),
            Err(e) => {
                println!("{who}: {e}");
                all = Err("threads".into());
            }
        }
    }
    all
}

fn main() {
    // Asked on a thread first: any thread may be the first to ask.
    let on_thread = std::thread::spawn(is_available).join().unwrap_or(false);
    println!("AltiVec: {} (on a thread: {on_thread})", is_available());
    let unit = if is_available() { "AltiVec" } else { "no AltiVec" };
    let result = if on_thread == is_available() { check() } else { Err("the threads disagree".into()) };
    match result {
        Ok(()) => println!("altivec_check: ok ({unit})"),
        Err(e) => {
            println!("{e}");
            println!("altivec_check: FAILED");
            std::process::exit(1);
        }
    }
}
