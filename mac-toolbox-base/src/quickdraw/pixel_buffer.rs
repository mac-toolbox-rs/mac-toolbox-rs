//! Pixels in memory that the program writes itself: a picture off the screen
//! (a `GWorld`) of 32 or 16 bits, whatever the screen has, as rows of numbers.

use super::{GraphicsPen, Rect};
use crate::sys;
use core::marker::PhantomData;
use core::{ptr, slice};

mod sealed {
    pub trait Sealed {}
    impl Sealed for u32 {}
    impl Sealed for u16 {}
}

/// How a [`PixelBuffer`] keeps its pixels: `u32` or `u16`.
pub trait Pixel: Copy + sealed::Sealed {
    /// Bits of a pixel, as `NewGWorld` takes them.
    #[doc(hidden)]
    const DEPTH: i16;
}

/// `0x00RRGGBB`: millions of colors.
impl Pixel for u32 {
    const DEPTH: i16 = 32;
}

/// Five bits each of red, green and blue, below an unused top bit: thousands
/// of colors.
impl Pixel for u16 {
    const DEPTH: i16 = 16;
}

/// A picture off the screen whose pixels the program computes: `u32` pixels
/// (`0x00RRGGBB`) or `u16` ones, on any screen. For a picture drawn with
/// QuickDraw calls use [`Offscreen`](super::Offscreen).
///
/// ```rust,ignore
/// let mut buffer = PixelBuffer::<u32>::new(320, 200)?;      // black
/// buffer.with_pixels(|pixels| {
///     for (y, row) in pixels.rows_mut().enumerate() {
///         row.fill((y as u32) << 16);                       // red, brighter downwards
///     }
/// });
/// buffer.copy_to(&quickdraw::set_port(&window), 0, 0);      // in the screen's colors
/// ```
///
/// The loops of the crate `mac-toolbox-altivec` work on such rows.
///
/// Its memory is temporary memory where the system has any left, else the
/// application heap's.
pub struct PixelBuffer<P: Pixel> {
    world: sys::GWorldPtr,
    bounds: Rect,
    pixel: PhantomData<P>,
}

impl<P: Pixel> PixelBuffer<P> {
    /// A black picture of `width` by `height` pixels (at least 1 by 1).
    /// `None` when there is no memory for it, in the low-space state, when it
    /// is too wide for QuickDraw (from 4,096 `u32` or 8,192 `u16` pixels on),
    /// and on a Mac that has no such pixels: one without Color QuickDraw, or
    /// before 32-Bit QuickDraw and System 7.
    #[inline]
    pub fn new(width: i16, height: i16) -> Option<Self> {
        crate::main_thread::assert_main("quickdraw::PixelBuffer::new");
        if !super::Offscreen::is_available() || !crate::compat::has_color_quickdraw() {
            return None;
        }
        let bounds = Rect::from_size(width.max(1), height.max(1));
        for flags in [sys::consts::useTempMem as sys::GWorldFlags, 0] {
            let world = crate::mem::program_alloc(ptr::null_mut(), || {
                let mut world: sys::GWorldPtr = ptr::null_mut();
                let error = unsafe {
                    sys::NewGWorld(&mut world, P::DEPTH, bounds.as_ptr(), ptr::null_mut(), ptr::null_mut(), flags)
                };
                if error == 0 { world } else { ptr::null_mut() }
            });
            if world.is_null() {
                continue;
            }
            let buffer = Self { world, bounds, pixel: PhantomData };
            // Safety: a live GWorld, and nobody has a slice of its pixels.
            // They are any bytes until this.
            return unsafe {
                buffer.locked(|base, row_bytes| {
                    ptr::write_bytes(base.cast::<u8>(), 0, row_bytes * buffer.height());
                })
            }
            .map(|()| buffer);
        }
        None
    }

    /// Pixels in a row.
    #[inline]
    pub fn width(&self) -> usize {
        self.bounds.right() as usize
    }

    /// Rows.
    #[inline]
    pub fn height(&self) -> usize {
        self.bounds.bottom() as usize
    }

    /// The picture's rectangle, from (0, 0).
    #[inline]
    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    /// Lends the pixels to `f`. Their memory does not move meanwhile, so `f`
    /// may call the Toolbox. `None`, and `f` did not run, when the pixels
    /// cannot be had; that does not happen to a picture made by
    /// [`new`](Self::new).
    #[inline]
    pub fn with_pixels<R>(&mut self, f: impl FnOnce(&mut Pixels<'_, P>) -> R) -> Option<R> {
        let (width, height) = (self.width(), self.height());
        // Safety: a live GWorld, and `self` is borrowed mutably, so these are
        // the only slices of its pixels.
        unsafe {
            self.locked(|base, row_bytes| {
                let stride = row_bytes / size_of::<P>();
                let all = slice::from_raw_parts_mut(base, stride * height);
                f(&mut Pixels { all, width, stride })
            })
        }
    }

    /// Calls `f` with the first pixel's address and the bytes from a row to
    /// the next, while the pixels are locked.
    ///
    /// # Safety
    ///
    /// The `GWorld` is a live one. What `f` does with the pixels must be right
    /// for the borrow that the caller has.
    #[inline]
    unsafe fn locked<R>(&self, f: impl FnOnce(*mut P, usize) -> R) -> Option<R> {
        /// Unlocks the pixels, also when `f` unwinds.
        struct Unlock(sys::PixMapHandle);
        impl Drop for Unlock {
            #[inline]
            fn drop(&mut self) {
                // Safety: they were locked, and the GWorld is still there.
                unsafe { sys::UnlockPixels(self.0) }
            }
        }

        let pixels = sys::GetGWorldPixMap(self.world);
        if sys::LockPixels(pixels) == 0 {
            return None;
        }
        let unlock = Unlock(pixels);
        let base = sys::GetPixBaseAddr(pixels).cast::<P>();
        // The upper two bits are flags.
        let row_bytes = ((**pixels).rowBytes & 0x3FFF) as usize;
        let depth = (**pixels).pixelSize;
        if base.is_null() || depth != P::DEPTH || row_bytes < self.width() * size_of::<P>() {
            return None;
        }
        let result = f(base, row_bytes);
        drop(unlock);
        Some(result)
    }

    /// Copies the whole picture to where `pen` draws, with its top left corner
    /// at (`left`, `top`), in the screen's colors (`CopyBits`). The pen's
    /// clipping holds, and its colors do not tint the picture.
    #[inline]
    pub fn copy_to(&self, pen: &GraphicsPen<'_>, left: i16, top: i16) {
        // Safety: a live GWorld.
        unsafe { super::offscreen::copy_world(self.world, &self.bounds, pen, left, top) }
    }
}

impl<P: Pixel> Drop for PixelBuffer<P> {
    #[inline]
    fn drop(&mut self) {
        crate::mem::__before_dispose();
        // Safety: made by NewGWorld, and never the current port.
        unsafe { sys::DisposeGWorld(self.world) };
    }
}

/// The pixels of a [`PixelBuffer`], row by row from the top.
pub struct Pixels<'a, P> {
    all: &'a mut [P],
    width: usize,
    /// Pixels from a row to the next: QuickDraw leaves room after each.
    stride: usize,
}

impl<P> Pixels<'_, P> {
    /// Pixels in a row.
    #[inline]
    pub fn width(&self) -> usize {
        self.width
    }

    /// Rows.
    #[inline]
    pub fn height(&self) -> usize {
        self.all.len() / self.stride
    }

    /// The row `y`, 0 being the top one.
    ///
    /// # Panics
    ///
    /// When there is no such row.
    #[inline]
    pub fn row(&self, y: usize) -> &[P] {
        &self.all[y * self.stride..][..self.width]
    }

    /// The row `y`, to write to.
    ///
    /// # Panics
    ///
    /// When there is no such row.
    #[inline]
    pub fn row_mut(&mut self, y: usize) -> &mut [P] {
        &mut self.all[y * self.stride..][..self.width]
    }

    /// All rows from the top.
    #[inline]
    pub fn rows(&self) -> impl Iterator<Item = &[P]> {
        let width = self.width;
        self.all.chunks_exact(self.stride).map(move |row| &row[..width])
    }

    /// All rows from the top, to write to. They are separate slices, so
    /// threads can share them out (`std::thread::scope`).
    #[inline]
    pub fn rows_mut(&mut self) -> impl Iterator<Item = &mut [P]> {
        let width = self.width;
        self.all.chunks_exact_mut(self.stride).map(move |row| &mut row[..width])
    }
}
