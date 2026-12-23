//! Drawing off the screen: a picture in memory with the screen's colors
//! (a `GWorld`), drawn with the ordinary calls and then copied to a window
//! at once, so that the user never sees it half drawn.

use super::{GraphicsPen, Rect};
use crate::sys;
use core::ptr;

/// The trap of the off-screen calls (`_QDExtensions`): in 32-Bit QuickDraw
/// and System 7, also on a Macintosh without Color QuickDraw.
const QD_EXTENSIONS: u16 = 0xAB1D;

/// `NewGWorld`'s flags: the screen's own device stays the current one while
/// the program draws in the picture. With a device of the picture's own
/// (the default), a window hidden or closed meanwhile has the desktop's
/// pattern painted for the wrong device, and System 7.5.3 then stops the
/// program with system error 25 (Quadra 800 in QEMU).
const NO_NEW_DEVICE: sys::GWorldFlags = sys::consts::noNewDevice as sys::GWorldFlags;

/// A picture in memory to draw in without flicker, as deep as the screen.
///
/// ```rust,ignore
/// // Once, and again when the window's size changes:
/// let mut canvas = Offscreen::new(300, 200);
/// // For each redraw:
/// let pen = quickdraw::set_port(&window);
/// match &mut canvas {
///     Some(canvas) => {
///         canvas.draw(|pen| scene.draw(pen));
///         canvas.copy_to(&pen, 0, 0);
///     }
///     None => scene.draw(&pen), // no memory, or an old System: it flickers
/// }
/// ```
///
/// Its memory is temporary memory where the system has any left, else the
/// application heap's: a 300 by 200 picture takes 60,000 bytes with 256
/// colors and 240,000 with millions.
pub struct Offscreen {
    world: sys::GWorldPtr,
    bounds: Rect,
}

/// `UpdateGWorld`'s result when it failed (`gwFlagErr`); the picture is then
/// as it was.
const ERROR: sys::GWorldFlags = 1 << 31;

/// Puts the port and the device back, also when the drawing unwinds.
struct Restore {
    port: sys::CGrafPtr,
    device: sys::GDHandle,
    pixels: sys::PixMapHandle,
    /// The port was an open window's: it may be closed meanwhile.
    window: bool,
}

impl Drop for Restore {
    #[inline]
    fn drop(&mut self) {
        // Safety: the port is one that was current before. A window's is
        // used only while the window is open; the Window Manager's port is
        // always there.
        unsafe {
            if self.window && !crate::windows::is_open(self.port as sys::WindowRef) {
                let mut desktop: sys::GrafPtr = ptr::null_mut();
                sys::GetWMgrPort(&mut desktop);
                self.port = desktop as sys::CGrafPtr;
            }
            sys::SetGWorld(self.port, self.device);
            sys::UnlockPixels(self.pixels);
        }
    }
}

impl Offscreen {
    /// Whether this Mac can draw off the screen at all: System 7, or 32-Bit
    /// QuickDraw before it.
    #[inline]
    pub fn is_available() -> bool {
        crate::compat::trap_available(QD_EXTENSIONS)
    }

    /// A white picture of `width` by `height` pixels (at least 1 by 1).
    /// `None` when there is no memory for it, in the low-space state, or
    /// where it is not [available](Self::is_available).
    #[inline]
    pub fn new(width: i16, height: i16) -> Option<Self> {
        crate::main_thread::assert_main("quickdraw::Offscreen::new");
        if !Self::is_available() {
            return None;
        }
        let bounds = Rect::from_size(width.max(1), height.max(1));
        for flags in [sys::consts::useTempMem as sys::GWorldFlags | NO_NEW_DEVICE, NO_NEW_DEVICE] {
            let world = crate::mem::program_alloc(ptr::null_mut(), || {
                let mut world: sys::GWorldPtr = ptr::null_mut();
                // Depth 0: the screen's, with its colors.
                let error = unsafe {
                    sys::NewGWorld(&mut world, 0, bounds.as_ptr(), ptr::null_mut(), ptr::null_mut(), flags)
                };
                if error == 0 { world } else { ptr::null_mut() }
            });
            if !world.is_null() {
                let mut offscreen = Self { world, bounds };
                offscreen.draw(|pen| pen.erase_rect(&bounds));
                return Some(offscreen);
            }
        }
        None
    }

    /// The picture's rectangle, from (0, 0).
    #[inline]
    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    /// Draws in the picture: `draw` gets a pen for it, in the picture's own
    /// coordinates. Afterwards the port that was current is so again. What
    /// was drawn stays, as do the pen's font and colors, until the next
    /// `draw`. When the user has changed the screen's colors since the last
    /// time, the picture is converted first; `None`, and `draw` did not run,
    /// when there is no memory for that.
    #[inline]
    pub fn draw<R>(&mut self, draw: impl FnOnce(&GraphicsPen<'_>) -> R) -> Option<R> {
        // Safety: a live GWorld; its pixels are locked while it is the port.
        unsafe {
            // Does nothing while the screen's depth and colors are those the
            // picture was made with (Apple's advice: before each drawing).
            let flags = crate::mem::program_alloc(ERROR, || {
                let keep = sys::consts::clipPix as sys::GWorldFlags;
                sys::UpdateGWorld(&mut self.world, 0, self.bounds.as_ptr(), ptr::null_mut(), ptr::null_mut(), keep)
            });
            if flags & ERROR != 0 {
                return None;
            }
            let pixels = sys::GetGWorldPixMap(self.world);
            if sys::LockPixels(pixels) == 0 {
                return None;
            }
            let mut restore = Restore { port: ptr::null_mut(), device: ptr::null_mut(), pixels, window: false };
            sys::GetGWorld(&mut restore.port, &mut restore.device);
            restore.window = crate::windows::is_open(restore.port as sys::WindowRef);
            sys::SetGWorld(self.world, ptr::null_mut());
            Some(draw(&GraphicsPen::new()))
        }
    }

    /// Copies the whole picture to where `pen` draws, with its top left
    /// corner at (`left`, `top`) (`CopyBits`). The pen's clipping holds, and
    /// its colors do not tint the picture.
    #[inline]
    pub fn copy_to(&self, pen: &GraphicsPen<'_>, left: i16, top: i16) {
        // Safety: a live GWorld.
        unsafe { copy_world(self.world, &self.bounds, pen, left, top) }
    }
}

/// Copies all of a `GWorld` to where `pen` draws, its top left corner at
/// (`left`, `top`).
///
/// # Safety
///
/// `world` is a live one, and `bounds` its rectangle.
#[inline]
pub(super) unsafe fn copy_world(world: sys::GWorldPtr, bounds: &Rect, _pen: &GraphicsPen<'_>, left: i16, top: i16) {
    let to = bounds.offset_by(left, top);
    // Safety: a live GWorld, locked for the copy, and the current port,
    // which the pen stands for.
    unsafe {
        let pixels = sys::GetGWorldPixMap(world);
        if sys::LockPixels(pixels) == 0 {
            return;
        }
        let mut port: sys::GrafPtr = ptr::null_mut();
        sys::GetPort(&mut port);
        // CopyBits mixes the port's colors into the picture unless they
        // are black and white.
        let colors = super::port::has_rgb_color();
        let (mut fore, mut back) = (sys::RGBColor::default(), sys::RGBColor::default());
        if colors {
            sys::GetForeColor(&mut fore);
            sys::GetBackColor(&mut back);
        }
        sys::ForeColor(33); // blackColor
        sys::BackColor(30); // whiteColor
        // A color port's portPixMap stands where portBits is, and CopyBits
        // knows by the field after it which of the two it was given.
        let to_bits = &raw const (*port).portBits;
        sys::CopyBits(*pixels as *const sys::BitMap, to_bits, bounds.as_ptr(), to.as_ptr(), 0, ptr::null_mut());
        if colors {
            sys::RGBForeColor(&mut fore);
            sys::RGBBackColor(&mut back);
        }
        sys::UnlockPixels(pixels);
    }
}

impl Drop for Offscreen {
    #[inline]
    fn drop(&mut self) {
        crate::mem::__before_dispose();
        // Safety: made by NewGWorld, and not the current port (`draw`).
        unsafe { sys::DisposeGWorld(self.world) };
    }
}
