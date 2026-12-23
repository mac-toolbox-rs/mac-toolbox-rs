//! altivec_fade: one picture fades into another in a window, with a translucent
//! disc moving over them (std; no `unsafe`).
//!
//! Each frame is made in a `PixelBuffer` with the loops of
//! `mac_toolbox_altivec::pixels`, and copied to the window. At the end it says how
//! long the pixels of a frame took, and how long the same blend takes written
//! as an ordinary loop. The last line is `altivec_fade: ok` when the window
//! shows the second picture. (In an emulator the times say little about a real Mac:
//! AltiVec is emulated in software there.)
#![forbid(unsafe_code)]

use mac_toolbox_altivec::{is_available, pixels};
use mac_toolbox_core::p;
use mac_toolbox_core::quickdraw::{pixel_color, set_port, PixelBuffer, Rect};
use mac_toolbox_core::windows::{close_window, new_color_window};
use std::hint::black_box;
use std::time::{Duration, Instant};

const WIDTH: usize = 320;
const HEIGHT: usize = 240;
const DISC: usize = 96;
const FRAMES: usize = 120;

type Picture = Vec<u32>;

/// Bars of color, brighter to the right.
fn bars() -> Picture {
    let color = |x: usize, y: usize| {
        let level = (x * 255 / (WIDTH - 1)) as u32;
        level * [0x01_0000, 0x01_0100, 0x00_0100, 0x00_0101, 0x00_0001, 0x01_0101][y * 6 / HEIGHT]
    };
    (0..WIDTH * HEIGHT).map(|i| color(i % WIDTH, i / WIDTH)).collect()
}

/// Rings around the middle.
fn rings() -> Picture {
    let color = |x: usize, y: usize| {
        let (dx, dy) = (x.abs_diff(WIDTH / 2), y.abs_diff(HEIGHT / 2));
        let d = ((dx * dx + dy * dy) / 64) as u32;
        (d & 0xFF) << 16 | (255 - (d & 0xFF)) << 8 | 0x80
    };
    (0..WIDTH * HEIGHT).map(|i| color(i % WIDTH, i / WIDTH)).collect()
}

/// A white disc, denser in the middle, for `over32`.
fn disc() -> Picture {
    let color = |x: usize, y: usize| {
        let (dx, dy) = (x.abs_diff(DISC / 2), y.abs_diff(DISC / 2));
        let edge = (DISC / 2) * (DISC / 2);
        let d = (dx * dx + dy * dy).min(edge);
        pixels::premultiply(0x00FF_FFFF, ((edge - d) * 230 / edge) as u8)
    };
    (0..DISC * DISC).map(|i| color(i % DISC, i / DISC)).collect()
}

/// `pixels::blend32` as one would write it without this crate.
#[inline(never)]
fn ordinary_blend(row: &mut [u32], from: &[u32], opacity: u8) {
    let opacity = opacity as u32;
    for (d, &s) in row.iter_mut().zip(from) {
        let mix = |shift: u32| {
            let t = (*d >> shift & 0xFF) * (255 - opacity) + (s >> shift & 0xFF) * opacity;
            ((t + 127) / 255) << shift
        };
        *d = mix(16) | mix(8) | mix(0);
    }
}

fn main() {
    mac_toolbox_core::init::init_all();
    let place = Rect::new(60, 40, 60 + HEIGHT as i16, 40 + WIDTH as i16);
    let Some(window) = new_color_window(&place, p!("AltiVec Fade"), true) else {
        println!("altivec_fade: no color window on this Mac");
        return;
    };
    window.show();
    let Some(mut buffer) = PixelBuffer::<u32>::new(WIDTH as i16, HEIGHT as i16) else {
        println!("altivec_fade: no 32-bit pixels on this Mac");
        return;
    };
    let (first, second, disc) = (bars(), rings(), disc());

    let mut making = Duration::ZERO;
    for frame in 0..FRAMES {
        let start = Instant::now();
        buffer.with_pixels(|buffer| {
            let opacity = (frame * 255 / (FRAMES - 1)) as u8;
            let pictures = first.chunks_exact(WIDTH).zip(second.chunks_exact(WIDTH));
            for (row, (a, b)) in buffer.rows_mut().zip(pictures) {
                row.copy_from_slice(a);
                pixels::blend32(row, b, opacity);
            }
            let left = frame * (WIDTH - DISC) / (FRAMES - 1);
            for (y, line) in disc.chunks_exact(DISC).enumerate() {
                pixels::over32(&mut buffer.row_mut((HEIGHT - DISC) / 2 + y)[left..left + DISC], line);
            }
        });
        making += start.elapsed();
        buffer.copy_to(&set_port(&window), 0, 0);
    }

    // The last frame is the second picture. The window has to show it, as well
    // as the screen's depth allows: read some pixels above the disc.
    let _pen = set_port(&window);
    let shown = (0..60).step_by(7).flat_map(|y| (0..WIDTH).step_by(11).map(move |x| (x, y))).all(|(x, y)| {
        let (want, got) = (second[y * WIDTH + x], pixel_color(x as i16, y as i16));
        let near = |shift: u32, got: u16| ((want >> shift & 0xFF) as u16 * 0x0101).abs_diff(got) < 0x2000;
        near(16, got.red()) && near(8, got.green()) && near(0, got.blue())
    });

    let mut row = first[..WIDTH].to_vec();
    let mut time = |blend: &dyn Fn(&mut [u32], &[u32])| {
        let start = Instant::now();
        for _ in 0..HEIGHT * 10 {
            blend(black_box(&mut row), &second[..WIDTH]);
        }
        start.elapsed().as_micros() / 10
    };
    let crate_time = time(&|row, from| pixels::blend32(row, from, black_box(100)));
    let ordinary_time = time(&|row, from| ordinary_blend(row, from, black_box(100)));
    println!("AltiVec: {}", is_available());
    println!("a frame's pixels: {} us", making.as_micros() / FRAMES as u128);
    println!("blending {WIDTH} by {HEIGHT}: blend32 {crate_time} us, an ordinary loop {ordinary_time} us");

    println!("altivec_fade: {}", if shown { "ok" } else { "FAILED" });
    close_window(window);
}
