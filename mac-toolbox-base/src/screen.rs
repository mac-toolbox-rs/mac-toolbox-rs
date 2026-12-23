//! What is on the screen, for a picture of it.

use crate::sys;

/// Reads the main screen's dots, on any thread.
///
/// A preemptive thread (Mac OS 9) can read it while the main thread waits for
/// a program that has the Mac to itself: one that shows a menu, say. The
/// pointer is in the picture only on Macs that draw it into the screen's
/// memory.
///
/// ```rust,ignore
/// let screen = ScreenReader::new().ok_or("no screen it can read")?;
/// std::thread::spawn(move || {
///     let mut row = vec![[0; 3]; screen.width() as usize];
///     for y in 0..screen.height() {
///         screen.read_row(y, &mut row);
///         // ...
///     }
/// });
/// ```
#[derive(Clone)]
pub struct ScreenReader {
    from: From,
    width: u16,
    height: u16,
    depth: u8,
    /// The colors of a screen with 256 or fewer.
    colors: [[u8; 3]; 256],
}

#[derive(Clone, Copy)]
enum From {
    /// Where its record says, read again for each row: that changes with the
    /// number of colors.
    Device(sys::PixMapHandle),
    /// A Mac without Color QuickDraw.
    Bits(*const u8, u16),
}

// SAFETY: it holds the address of the screen's record, a Handle in the system
// heap that is there until the Mac is shut down, and reads through it.
unsafe impl Send for ScreenReader {}
unsafe impl Sync for ScreenReader {}

impl ScreenReader {
    /// Main thread. `None` for a screen whose memory a program cannot simply
    /// read. Make another one when the user has changed the number of colors
    /// or the size of the screen: [`read_row`](Self::read_row) says so.
    pub fn new() -> Option<Self> {
        crate::main_thread::assert_main("screen::ScreenReader::new");
        // gestaltQuickdrawVersion; 0x100: 8-bit Color QuickDraw
        if crate::os::gestalt(*b"qd  ").is_none_or(|version| version & 0xFFFF < 0x100) {
            // SAFETY: main thread; written when QuickDraw was started.
            let bits = unsafe { *(*crate::quickdraw::qd_globals_mut_ptr()).screen_bits() };
            if bits.baseAddr.is_null() {
                return None;
            }
            let bounds = bits.bounds;
            return Some(Self {
                from: From::Bits(bits.baseAddr.cast(), bits.rowBytes as u16 & 0x3FFF),
                width: (bounds.right - bounds.left) as u16,
                height: (bounds.bottom - bounds.top) as u16,
                depth: 1,
                colors: core::array::from_fn(|at| if at == 0 { [255; 3] } else { [0; 3] }),
            });
        }
        // With 24-bit addresses the screen of a Mac II is out of reach.
        // gestalt32BitAddressing
        #[cfg(target_arch = "m68k")]
        if crate::os::gestalt(*b"addr").is_none_or(|has| has & 1 == 0) {
            return None;
        }
        // SAFETY: Color QuickDraw has a main device, whose records are valid.
        unsafe {
            let device = sys::GetMainDevice();
            if device.is_null() || (*device).is_null() {
                return None;
            }
            let map = (**device).gdPMap;
            if map.is_null() || (*map).is_null() {
                return None;
            }
            let (bounds, depth, table) = ((**map).bounds, (**map).pixelSize, (**map).pmTable);
            let mut this = Self {
                from: From::Device(map),
                width: (bounds.right - bounds.left) as u16,
                height: (bounds.bottom - bounds.top) as u16,
                depth: depth as u8,
                colors: [[0; 3]; 256],
            };
            match depth {
                16 | 32 => return Some(this),
                1 | 2 | 4 | 8 if !table.is_null() && !(*table).is_null() => {}
                _ => return None,
            }
            // The first of the table's entries, which are in the order of
            // the dots' values in the table of a screen.
            let first = (&raw const (**table).ctTable).cast::<sys::ColorSpec>();
            let last = (**table).ctSize.clamp(0, 255) as usize;
            for (at, color) in this.colors.iter_mut().enumerate().take(last + 1) {
                let rgb = first.add(at).read_unaligned().rgb;
                *color = [(rgb.red >> 8) as u8, (rgb.green >> 8) as u8, (rgb.blue >> 8) as u8];
            }
            Some(this)
        }
    }

    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }

    /// The red, green and blue of row `y`, from the left; what `row` has room
    /// for. Any thread. `false`, and nothing is read, below the screen's end
    /// and when the screen is no longer as it was when this was made.
    pub fn read_row(&self, y: u16, row: &mut [[u8; 3]]) -> bool {
        if y >= self.height {
            return false;
        }
        let (base, row_bytes) = match self.from {
            From::Bits(base, row_bytes) => (base, row_bytes),
            // SAFETY: the record is there (see `Send`), and only read.
            From::Device(map) => unsafe {
                let map = map.read_volatile();
                let bounds = (&raw const (*map).bounds).read_volatile();
                let depth = (&raw const (*map).pixelSize).read_volatile();
                if depth != self.depth as i16
                    || (bounds.right - bounds.left) as u16 != self.width
                    || (bounds.bottom - bounds.top) as u16 != self.height
                {
                    return false;
                }
                let row_bytes = (&raw const (*map).rowBytes).read_volatile();
                ((&raw const (*map).baseAddr).read_volatile().cast_const().cast::<u8>(), row_bytes as u16 & 0x3FFF)
            },
        };
        let count = row.len().min(self.width as usize);
        // SAFETY: a row of the screen's memory, `row_bytes` long, of which
        // the first `width` dots are read.
        unsafe {
            let from = base.add(y as usize * row_bytes as usize);
            match self.depth {
                32 => {
                    for (x, dot) in row[..count].iter_mut().enumerate() {
                        let [_, red, green, blue] = from.cast::<u32>().add(x).read_volatile().to_be_bytes();
                        *dot = [red, green, blue];
                    }
                }
                16 => {
                    for (x, dot) in row[..count].iter_mut().enumerate() {
                        let color = from.cast::<u16>().add(x).read_volatile();
                        *dot = [10, 5, 0].map(|shift| {
                            let part = (color >> shift & 31) as u8;
                            part << 3 | part >> 2
                        });
                    }
                }
                depth => {
                    let depth = depth as usize;
                    let (each, mask) = (8 / depth, ((1u16 << depth) - 1) as u8);
                    for (x, dot) in row[..count].iter_mut().enumerate() {
                        let byte = from.add(x / each).read_volatile();
                        let value = byte >> (8 - depth - x % each * depth) & mask;
                        *dot = self.colors[value as usize];
                    }
                }
            }
        }
        true
    }
}
