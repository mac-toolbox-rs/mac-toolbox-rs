//! The values a window's state is made of: text, pictures, rectangles.

/// A rectangle in a window's own coordinates.
#[derive(Clone, Copy, PartialEq)]
pub struct Rect { pub top: i16, pub left: i16, pub bottom: i16, pub right: i16 }

/// A `PICT` resource, by its ID.
#[derive(Clone, Copy, PartialEq)]
pub struct Picture(pub i16);
impl Picture {
    pub const fn id(self) -> i16 { self.0 }
}

/// Text the program holds itself: at most `N` characters (MacRoman bytes). It
/// is laid out as the Toolbox wants a string (a length, then the characters),
/// so showing it copies nothing.
///
/// Every change gives it a new `stamp`. A field shows the text again only when
/// the stamp is not the one it last showed, so an event that leaves the text
/// alone costs one comparison, whatever the text's length. A copy keeps its
/// stamp: same stamp, same text.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Str<const N: usize> { stamp: u32, len: u8, bytes: [u8; N] }

// One thread on a Mac without std; a test of the development computer has a
// thread of its own.
#[cfg(all(any(target_arch = "m68k", target_arch = "powerpc"), not(feature = "std")))]
#[inline(always)]
fn new_stamp() -> u32 {
    static mut LAST_STAMP: u32 = 0;
    unsafe { LAST_STAMP += 1; LAST_STAMP }
}
// With std a `Str` may be made on any thread (it is plain data, and `Send`).
// PowerPC: preemptive threads, an atomic add. 68k: the threads are
// cooperative and none runs between the load and the store, and the 68000 has
// no atomic add.
#[cfg(all(target_arch = "powerpc", feature = "std"))]
#[inline(always)]
fn new_stamp() -> u32 {
    use core::sync::atomic::{AtomicU32, Ordering};
    static LAST_STAMP: AtomicU32 = AtomicU32::new(0);
    LAST_STAMP.fetch_add(1, Ordering::Relaxed).wrapping_add(1)
}
#[cfg(all(target_arch = "m68k", feature = "std"))]
#[inline(always)]
fn new_stamp() -> u32 {
    use core::sync::atomic::{AtomicU32, Ordering};
    static LAST_STAMP: AtomicU32 = AtomicU32::new(0);
    let stamp = LAST_STAMP.load(Ordering::Relaxed).wrapping_add(1);
    LAST_STAMP.store(stamp, Ordering::Relaxed);
    stamp
}
#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn new_stamp() -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static LAST_STAMP: AtomicU32 = AtomicU32::new(0);
    LAST_STAMP.fetch_add(1, Ordering::Relaxed) + 1
}

impl<const N: usize> Str<N> {
    /// `N` is at most 255: a Toolbox string's length is one byte.
    const FITS: () = assert!(N <= 255, "a Str holds 255 characters at most");

    /// No text. Every empty `Str` made this way has stamp 0.
    pub const fn new() -> Self {
        let () = Self::FITS;
        Str { stamp: 0, len: 0, bytes: [0; N] }
    }
    /// Text to start with. Characters past `N` are left out.
    pub fn from_str(text: &str) -> Self {
        let mut made = Self::new();
        made.set(text.as_bytes());
        made
    }
    #[inline(always)] pub fn is_empty(&self) -> bool { self.len == 0 }
    #[inline(always)] pub fn len(&self) -> usize { self.len as usize }
    #[inline(always)] pub fn stamp(&self) -> u32 { self.stamp }
    pub fn as_bytes(&self) -> &[u8] { self.bytes.get(..self.len as usize).unwrap_or(&[]) }
    /// Replace the text. Characters past `N` are left out.
    pub fn set(&mut self, text: &[u8]) {
        let mut len = 0;
        for (to, from) in self.bytes.iter_mut().zip(text) { *to = *from; len += 1 }
        self.len = len;
        self.stamp = new_stamp();
    }
    /// For the Toolbox: the length byte, with the characters after it.
    #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
    #[inline(always)] pub(crate) fn as_pascal(&self) -> *const u8 { &self.len }
    /// Let `fill` write the characters and say how many there are.
    #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
    #[inline(always)] pub(crate) fn fill(&mut self, fill: impl FnOnce(&mut [u8; N]) -> u8) {
        self.len = fill(&mut self.bytes);
        self.stamp = new_stamp();
    }
}
impl<const N: usize> Default for Str<N> {
    fn default() -> Self { Self::new() }
}
impl<const N: usize> PartialEq for Str<N> {
    fn eq(&self, other: &Self) -> bool { self.as_bytes() == other.as_bytes() }
}

/// Text kept in a `STR ` resource: its ID. `p_rsrc!("text")` makes these.
/// The default is [`Words::EMPTY`] (no text).
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
#[derive(Clone, Copy, PartialEq)]
pub struct Words(i16);
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
impl Words {
    pub const EMPTY: Words = Words(0);
    /// The text is only kept when building for the development computer.
    pub const fn new(id: i16, _text: &'static str) -> Words { Words(id) }
    pub const fn id(self) -> i16 { self.0 }
}

/// Text kept in a `STR ` resource: its ID. `p_rsrc!("text")` makes these.
/// (The development computer has no resource fork, so here the text comes too.)
#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
#[derive(Clone, Copy)]
pub struct Words { id: i16, pub(crate) text: &'static str }
#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
impl PartialEq for Words { fn eq(&self, other: &Self) -> bool { self.id == other.id } }
#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
impl Words {
    pub const EMPTY: Words = Words { id: 0, text: "" };
    pub const fn new(id: i16, text: &'static str) -> Words { Words { id, text } }
    pub const fn id(self) -> i16 { self.id }
}

impl Default for Words {
    fn default() -> Self { Words::EMPTY }
}
