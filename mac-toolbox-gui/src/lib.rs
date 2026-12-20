//! Mac Toolbox GUI: windows and menus for the classic Macintosh, written as
//! for egui and turned into Toolbox resources when the program is compiled.
//!
//! ```rust,ignore
//! use mac_toolbox_gui::*;
//!
//! struct Counter { clicks: u32 }
//!
//! #[window(id = 128, title = "Counter")]
//! impl Counter {
//!     fn ui(&mut self, ui: &mut Ui<Self>) {
//!         ui.horizontal(|ui| {
//!             ui.label("Clicks so far:");
//!             ui.label(self.clicks);
//!         });
//!         if ui.button("Click Me").clicked() {
//!             self.clicks += 1;
//!         }
//!     }
//! }
//! ```
//!
//! The function reads as an egui function does, but it does not run as one. A
//! 68000 cannot lay a window out and draw it for every event, so `#[window]`
//! does the fixed part when the program is compiled:
//!
//! - Every widget is placed, and the window becomes a `DLOG` with its `DITL`
//!   (and a `CNTL` for each slider) in the program's resource fork. The Dialog
//!   Manager makes, draws and tracks the window from those.
//! - In the program, a widget is its item number and the value it is about.
//!   `ui` runs once for an event: a click is acted on where its widget is
//!   written, and afterwards each value is compared with what its item last
//!   showed. The Toolbox is called only for an item whose value has changed.
//!
//! So widgets cannot be made or left out when the program runs: a widget
//! inside an `if`, a loop or a closure of the program's own is a compile
//! error. What changes is what the widgets show. For screens that replace one
//! another, write a `match` whose arms hold the widgets of each.
//!
//! The crate stacks on the other Toolbox crates (`mac-toolbox-sys` for the
//! calls, `mac-toolbox-core` for start-up) and does not need
//! `mac-toolbox-app`. A program that uses it forbids `unsafe` like any other.
//!
//! # Building for the development computer
//!
//! Built for anything but a Mac, the crate calls a pretend Toolbox
//! ([`host`]) that keeps what a Mac would show, logs each Toolbox call and
//! takes the user's actions from a script. `tests/scripts.rs` runs the
//! examples that way.
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std)]
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), feature(abi_pascal))]

#[cfg(all(feature = "std", any(target_arch = "m68k", target_arch = "powerpc")))]
extern crate std;

/// What the macros' output calls. Not for programs to use by name.
#[doc(hidden)]
#[path = "runtime.rs"]
pub mod __rt;
mod text;
mod toolbox;
#[cfg(feature = "async")]
mod tasks;

/// `mac-toolbox-async` (feature `async`): futures over the Mac's own
/// asynchronous calls. `aio::fs`, `aio::net`, `aio::time`, `aio::io` ...
#[cfg(feature = "async")]
pub use mac_toolbox_async as aio;
#[cfg(feature = "async")]
pub use tasks::{Shared, Task};

pub use mac_toolbox_gui_macros::{menu_bar, p_rsrc, window};
pub use __rt::{App, Key, Menus, Port, Record, Response, Shell, Shows, Start, Titled, Ui, Window};
pub use text::{Picture, Rect, Str, Words};

/// The pretend Toolbox of the development computer, for tests.
#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
pub use toolbox::host;

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
#[doc(hidden)]
pub use mac_toolbox_macros::mac_main as __mac_main;

// The alerts of `ui.alert` and `ui.confirm`.
mac_toolbox_gui_macros::stock_resources!();

/// `fn main` for a program that is one modal dialog: `run_dialog!(State { .. })`.
///
/// On a Mac the entry point is `#[mac_main]` of `mac-toolbox-macros`, so the
/// program's crate also depends on `mac-toolbox-core`.
#[cfg(not(feature = "std"))]
#[macro_export]
macro_rules! run_dialog {
    ($dialog:expr) => {
        #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
        #[$crate::__mac_main]
        fn main() { $crate::__rt::run_one_dialog(&mut $dialog) }
        #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
        pub fn main() { $crate::__rt::run_one_dialog(&mut $dialog) }
    };
}

/// `fn main` for an application whose window is the type given: `run_app!(Counter)`.
///
/// On a Mac the entry point is `#[mac_main]` of `mac-toolbox-macros`, so the
/// program's crate also depends on `mac-toolbox-core`.
#[cfg(not(feature = "std"))]
#[macro_export]
macro_rules! run_app {
    ($app:ty, with_alloc) => {
        #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
        #[$crate::__mac_main(with_alloc)]
        fn main() { $crate::__rt::run::<$app>() }
        #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
        pub fn main() { $crate::__rt::run::<$app>() }
    };
    ($app:ty) => {
        #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
        #[$crate::__mac_main]
        fn main() { $crate::__rt::run::<$app>() }
        #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
        pub fn main() { $crate::__rt::run::<$app>() }
    };
}

/// `run_dialog!` for a program that uses std (feature `std`): an ordinary
/// `fn main`, which std's start-up calls (the program's crate needs no
/// `mac-toolbox-core` for it).
#[cfg(feature = "std")]
#[macro_export]
macro_rules! run_dialog {
    ($dialog:expr) => {
        pub fn main() { $crate::__rt::run_one_dialog(&mut $dialog) }
    };
}

/// `run_app!` for a program that uses std (feature `std`): an ordinary
/// `fn main`, which std's start-up calls.
#[cfg(feature = "std")]
#[macro_export]
macro_rules! run_app {
    ($app:ty, with_alloc) => {
        pub fn main() { $crate::__rt::run::<$app>() }
    };
    ($app:ty) => {
        pub fn main() { $crate::__rt::run::<$app>() }
    };
}
