//! On the development computer: the plain loops against the vector code run by
//! `Scalar`, and both against the arithmetic they are meant to do. (AltiVec
//! itself is checked on the Mac, by `examples/altivec_check.rs`.)

use mac_toolbox_altivec::pixels::{self, __test as vector};
use mac_toolbox_altivec::is_available;
use mac_toolbox_altivec::lanes::{dispatch, Kernel, Scalar, Simd};

struct Random(u32);
impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    fn row(&mut self, n: usize) -> Vec<u32> {
        (0..n).map(|_| self.next()).collect()
    }
}

fn channels(p: u32) -> [u32; 4] {
    p.to_be_bytes().map(u32::from)
}
fn pixel(c: [u32; 4]) -> u32 {
    u32::from_be_bytes(c.map(|c| u8::try_from(c).unwrap()))
}
fn div_255(x: u32) -> u32 {
    (2 * x + 255) / 510
}

/// Runs `test` for rows that start at each place in a block, of each length.
fn every_shape(mut test: impl FnMut(&mut Random, usize, usize, usize)) {
    let mut random = Random(0x2F6E_2B1D);
    for start in 0..8 {
        for other in 0..8 {
            for n in (0..40).chain([255]) {
                test(&mut random, start, other, n);
            }
        }
    }
}

#[test]
fn one_row() {
    every_shape(|r, start, _, n| {
        let row = r.row(start + n + 3);
        let level = r.next() as u8;
        let check = |plain: &dyn Fn(&mut [u32]), vector: &dyn Fn(&mut [u32]), want: &dyn Fn(u32) -> u32| {
            let (mut a, mut b, mut c) = (row.clone(), row.clone(), row.clone());
            plain(&mut a[start..start + n]);
            vector(&mut b[start..start + n]);
            c[start..start + n].iter_mut().for_each(|p| *p = want(*p));
            assert_eq!(a, c);
            assert_eq!(b, c);
        };
        check(&|r| pixels::fill32(r, 0x123456), &|r| vector::fill32(r, 0x123456), &|_| 0x123456);
        check(&|r| pixels::scale32(r, level), &|r| vector::scale32(r, level), &|p| {
            pixel(channels(p).map(|c| div_255(c * level as u32)))
        });
        let narrow: Vec<u16> = row.iter().map(|&p| p as u16).collect();
        let (mut a, mut b, mut c) = (narrow.clone(), narrow.clone(), narrow);
        pixels::fill16(&mut a[start..start + n], 0x7ABC);
        vector::fill16(&mut b[start..start + n], 0x7ABC);
        c[start..start + n].fill(0x7ABC);
        assert_eq!((&a, &b), (&c, &c));
    });
}

#[test]
fn two_rows() {
    every_shape(|r, start, other, n| {
        let row = r.row(start + n + 3);
        let mut from = r.row(other + n);
        for p in from.iter_mut().step_by(3) {
            *p = *p & 0xFF00_0000 | 0x00FF_00FF; // the transparent color
        }
        let from = &from[other..];
        let opacity = r.next() as u8;
        type Two<'a> = &'a dyn Fn(&mut [u32], &[u32]);
        let check = |plain: Two, vector: Two, want: &dyn Fn(u32, u32) -> u32| {
            let (mut a, mut b, mut c) = (row.clone(), row.clone(), row.clone());
            plain(&mut a[start..start + n], from);
            vector(&mut b[start..start + n], from);
            c[start..start + n].iter_mut().zip(from).for_each(|(d, &s)| *d = want(*d, s));
            assert_eq!(a, c);
            assert_eq!(b, c);
        };
        let zip = |d: u32, s: u32, f: &dyn Fn(u32, u32) -> u32| {
            let (d, s) = (channels(d), channels(s));
            pixel(std::array::from_fn(|i| f(d[i], s[i])))
        };
        let o = opacity as u32;
        check(&|r, f| pixels::blend32(r, f, opacity), &|r, f| vector::blend32(r, f, opacity), &|d, s| {
            zip(d, s, &|d, s| div_255(d * (255 - o) + s * o))
        });
        check(&pixels::over32, &vector::over32, &|d, s| {
            zip(d, s, &|d, c| (div_255(d * (255 - (s >> 24))) + c).min(255))
        });
        check(&pixels::add32, &vector::add32, &|d, s| zip(d, s, &|d, s| (d + s).min(255)));
        check(
            &|r, f| pixels::copy_keyed32(r, f, 0xFF00FF),
            &|r, f| vector::copy_keyed32(r, f, 0xFF00FF),
            &|d, s| if s & 0xFFFFFF == 0xFF00FF { d } else { s },
        );
    });
}

#[test]
fn depths() {
    every_shape(|r, start, other, n| {
        let wide = r.row(other + n);
        let narrow: Vec<u16> = wide.iter().map(|&p| (p >> 7) as u16).collect();
        let (mut a, mut b) = (vec![9u32; start + n + 3], vec![9u32; start + n + 3]);
        pixels::widen16(&mut a[start..start + n], &narrow[other..]);
        vector::widen16(&mut b[start..start + n], &narrow[other..]);
        assert_eq!(a, b);
        for (&p, &c) in a[start..].iter().zip(&narrow[other..]) {
            let five = [c >> 10 & 31, c >> 5 & 31, c & 31].map(|c| (c << 3 | c >> 2) as u32);
            assert_eq!(p, pixel([0, five[0], five[1], five[2]]));
        }
        assert!(a[..start].iter().chain(&a[start + n..]).all(|&p| p == 9));

        let (mut a, mut b) = (vec![9u16; start + n + 3], vec![9u16; start + n + 3]);
        pixels::narrow32(&mut a[start..start + n], &wide[other..]);
        vector::narrow32(&mut b[start..start + n], &wide[other..]);
        assert_eq!(a, b);
        for (&p, &c) in a[start..].iter().zip(&wide[other..]) {
            let [_, r, g, b] = channels(c);
            assert_eq!(p as u32, (r >> 3) << 10 | (g >> 3) << 5 | b >> 3);
        }
    });
}

#[test]
fn blend_ends() {
    let (old, new) = ([0x0012_3456; 5], [0x00FE_DCBA; 5]);
    for (opacity, want) in [(0, old), (255, new)] {
        let mut row = old;
        pixels::blend32(&mut row, &new, opacity);
        assert_eq!(row, want);
    }
}

#[test]
fn premultiplied() {
    assert_eq!(pixels::premultiply(0x00FF_8000, 255), 0xFFFF_8000);
    assert_eq!(pixels::premultiply(0x00FF_8000, 128), 0x8080_4000);
    assert_eq!(pixels::premultiply(0x00FF_8000, 0), 0);
}

#[test]
#[should_panic(expected = "the rows differ in length")]
fn lengths() {
    pixels::add32(&mut [0; 4], &[0; 5]);
}

#[test]
fn bytes_are_in_the_macs_order() {
    let s = Scalar;
    let v = s.load_u32(&[0x0011_2233, 1, 2, 3]);
    assert_eq!(s.bytes(v)[..4], [0x00, 0x11, 0x22, 0x33]);
    assert_eq!(s.words(s.bytes(v)), v);
    let v = [0x0102, 3, 4, 5, 6, 7, 8, 9];
    assert_eq!(s.bytes_of_u16(v)[..2], [1, 2]);
    assert_eq!(s.u16_of_bytes(s.bytes_of_u16(v)), v);
}

#[test]
fn a_kernel_returns_a_value() {
    struct Sum<'a>(&'a mut [u32]);
    impl Kernel for Sum<'_> {
        type Output = u32;
        #[inline(always)]
        fn run<S: Simd>(self, s: S) -> u32 {
            let mut sum = s.splat_u32(0);
            s.update_u32(self.0, #[inline(always)] |v| {
                sum = s.add_u32(sum, v);
                v
            });
            s.to_array_u32(sum).iter().sum()
        }
    }
    assert!(!is_available());
    assert_eq!(dispatch(Sum(&mut (1..=101).collect::<Vec<_>>())), 5151);
}
