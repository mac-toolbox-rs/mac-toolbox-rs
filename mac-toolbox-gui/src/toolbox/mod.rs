//! The Toolbox as the run-time side sees it: the calls it makes, by plain names.
//!
//! Built for a Mac these are the Toolbox's own calls (`mac.rs`). Built for the
//! development computer they go to a pretend Toolbox (`host.rs`) that keeps a
//! model of the windows and menus, logs every call, and takes its events from
//! a script, which is how the examples are tested without an emulator.

/// A dialog window (a `DialogPtr` on a Mac).
pub type Dialog = u32;

/// One item of a dialog, and the place where its handle is kept once it has
/// been looked up (0 until then), so that the item list is searched once.
pub struct Item<'a> { pub dialog: Dialog, pub number: i16, pub handle: &'a mut usize }

pub enum Event {
    /// The user used an item of the front window (numbered from 1). For a text
    /// field this is a key typed into it.
    Hit(i16),
    /// A key, when no text field takes it.
    Key(u8),
    /// The time the program asked to be woken after has passed.
    Tick,
    /// With std: a pass of the event loop with nothing to do (each one while
    /// threads the program made are running or after `main_thread::wake`, a
    /// quarter of a second apart otherwise): `ui` runs, so that it can read
    /// what the threads sent.
    #[cfg(feature = "std")]
    #[cfg_attr(not(any(target_arch = "m68k", target_arch = "powerpc")), allow(dead_code))]
    Pass,
    /// With the feature `async`: a pass of the event loop polled a task, so
    /// `ui` runs to show what it changed.
    #[cfg(feature = "async")]
    #[cfg_attr(not(any(target_arch = "m68k", target_arch = "powerpc")), allow(dead_code))]
    Tasks,
    /// The window has been drawn again; what the program draws itself has to follow.
    Update,
    /// The user went to the menus: with the mouse in the menu bar or with a
    /// Command key. What it holds is for `menu_select`.
    MenuDown(u32),
    /// The script of the pretend Toolbox is over. (A Mac program ends when it asks to.)
    #[cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), allow(dead_code))]
    Quit,
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod mac;
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
pub use mac::*;

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
pub mod host;
#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
pub use host::*;
