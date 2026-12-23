//! The Macintosh Toolbox framework in one dependency.
//!
//! `mac-toolbox` re-exports the framework's crates, so a program needs no
//! other dependency:
//!
//! ```toml
//! [dependencies]
//! mac-toolbox = { path = "../mac-toolbox-rs/mac-toolbox" }   # features: std, gui, utf8, panic_alert
//! ```
//!
//! What is where:
//!
//! - **The root** is `mac-toolbox-core`'s: `windows`, `quickdraw`, `events`,
//!   `menus`, `dialogs`, `controls`, `textedit`, `resources`, `files`, `net`
//!   (without std only, see "Networking" below),
//!   `strings`, `collections`, `handle`, `init`, `os`, `processes`, `sound`,
//!   `sys` (the raw bindings), `main_thread` (what only the main thread may
//!   do, and the threads' side of the event loop), `console` (feature `std`), `encoding` (`utf8`),
//!   `panic` (`panic_alert`), and the macros `p!`, `m!`, `hvec!` and
//!   `#[mac_main]` (the entry point of a program without std; with the
//!   feature `std` the program's `main` is an ordinary `fn main`), and
//!   `#[manager]` with the feature `app`. A path
//!   `mac_toolbox_core::x` is `mac_toolbox::x`, and `mac_toolbox_macros::x`
//!   is `mac_toolbox::x`, with one exception: `mac_toolbox::prelude` is this
//!   crate's prelude (below), which with the feature `app` is the app
//!   framework's. Core's prelude, `mac_toolbox_core::prelude`, is
//!   [`core_prelude`] (its sub-preludes too: `mac_toolbox_core::prelude::quickdraw`
//!   is `mac_toolbox::core_prelude::quickdraw`).
//! - [`app`] (feature `app`, a default): `mac-toolbox-app`, the application
//!   framework (`Application`, `AppBuilder`, the managers, `#[manager]`).
//!   `mac_toolbox_app::x` is `mac_toolbox::app::x`.
//! - [`rsrc`]: `mac-toolbox-rsrc`, resources defined in Rust
//!   (`#[menu_rsrc]`, `#[modal_dialog_rsrc]`, `#[resource]`, `menu_def!`, ...).
//! - `gui` (feature `gui`): `mac-toolbox-gui`, windows and menus written as
//!   for egui (`#[window]`, `#[menu_bar]`, `run_app!`, `run_dialog!`, `p_rsrc!`).
//!   Its names clash with the others' (`Window`, `Menus`, `Rect`), so a gui
//!   program imports `use mac_toolbox::gui::*;` and not the prelude.
//! - `altivec` (feature `altivec`): `mac-toolbox-altivec`, fast loops over
//!   pixels on a G4 that give the same results on every other Mac.
//! - [`prelude`]: `use mac_toolbox::prelude::*;` for a program written on
//!   `app` (or on core alone without the feature `app`): the app prelude,
//!   `#[mac_main]`, `p!`, `m!`, `init` and the resource attributes.
//!   [`core_prelude`] is core's prelude with the same macros, for a core-style
//!   program built with `app` on.
//!
//! The macros work in a program whose only dependency is this crate: each
//! one re-exported here writes paths into this crate. With the dependency
//! renamed (`mtb = { package = "mac-toolbox", ... }`) the function-like macros
//! still work, and an attribute needs `crate = mtb` as its first argument
//! (`#[mac_main(crate = mtb)]`, `#[menu_rsrc(crate = mtb, id = 129, ...)]`),
//! or `extern crate mtb as mac_toolbox;` at the program's root.
//!
//! The panic alert follows this crate's feature `panic_alert`; the program
//! declares no feature of its own.
//!
//! A program with the feature `std` is an ordinary Rust program: no
//! `#![no_std]`, no `#![no_main]`, no attribute on `fn main`:
//!
//! ```rust,ignore
//! use mac_toolbox::prelude::*;
//!
//! fn main() {
//!     println!("hello");                          // the console window
//!     AppBuilder::new().standard().run::<MyApp>();
//! }
//! ```
//!
//! The framework does by itself what `#[mac_main]` does for a program
//! without std: with `panic_alert` a panic shows the alert (the hook is
//! installed before `main`), on A/UX the first start of the Toolbox enters
//! its environment, and the `processes::at_exit` hooks run when `main`
//! returns or the program calls `std::process::exit`. `run_app!` and
//! `run_dialog!` write a plain `fn main`.
//!
//! Threads (`std::thread`) never touch the Toolbox: the types that reach it
//! cannot be moved into one, and the functions panic when a thread calls
//! them. A worker sends its results through a plain `std::sync::mpsc`
//! channel, and the program reads them in `Application::idle` (or in a gui
//! window's `ui`); see `main_thread` and `examples/threads_window.rs`.
//!
//! # Toolbox interop
//!
//! One rule: **std types on any thread, Toolbox types on the main thread,
//! convert on the main thread.** A worker's `String` becomes a Pascal string
//! with `Pstr255::try_from(&str)` (or `from_str_lossy`), TextEdit text with
//! `strings::to_macroman`, a `Vec<u8>` a handle with `HVec::try_from(&[u8])`
//! or `RawHandle::try_from_bytes`, and back with `String::from(&pstr)` and
//! `Vec::from(&hvec)`; the list is in [`strings::toolbox_interop`], and
//! `examples/interop_window.rs` uses each one. With `std` the framework's
//! `processes::exit_to_shell`, `os::get_date_time`, `os::tick_count`,
//! `os::delay`, `AppContext::tick_count`, `files` and the global
//! `MacAllocator` are not public: std's API replaces them (see
//! mac-toolbox-base's docs, "With std, std's API where std has one").
//!
//! # Networking
//!
//! **With `std`, use `std::net`** (it works from any thread: a worker
//! connects, reads and writes with plain blocking calls and sends the result
//! to the window through a `std::sync::mpsc` channel; see
//! `examples/net_window.rs`). **Without `std`, use `mac_toolbox::net`**
//! (Open Transport and MacTCP, main thread only, waiting by polling
//! `net::idle`), with `app::manager::OpenTransport`, `NetworkManagers` and
//! `AppBuilder::network()` in the app framework. The feature `std` takes the
//! second away entirely: `net`, `prelude::net`, the `OpenTransport` manager,
//! `NetworkManagers`, `NetCtx`, `.network()` and the `Network` subsystem are
//! not there (a program naming one does not compile: "cannot find `net`
//! in `mac_toolbox`"), nothing of it starts or is closed at exit, and none of
//! its code is linked. It goes by `mac-toolbox-base`'s feature, so `std`
//! turned on by any crate of the build hides it for all of them.
//!
//! On the development computer (anything but the two Mac CPUs) only `rsrc`,
//! the macros and `gui` (with its pretend Toolbox) are there.
#![no_std]

// So that `::mac_toolbox` names this crate inside it too.
extern crate self as mac_toolbox;

// ---------------------------------------------------------------------------
// The root: mac-toolbox-core's modules and items
// ---------------------------------------------------------------------------

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
pub use mac_toolbox_core::*;

/// Marks a function as the `main` of a program without std (`#![no_std]`,
/// `#![no_main]`): `#[mac_main]`, or `#[mac_main(with_alloc)]` (a global
/// allocator over the Memory Manager). See `mac_toolbox_macros::mac_main`. A
/// renamed dependency writes `#[mac_main(crate = new_name)]`.
///
/// A program with the feature `std` does not need it: its entry point is an
/// ordinary `fn main`. (`#[mac_main(std)]` is still accepted and changes
/// nothing.)
pub use mac_toolbox_macros::__facade_mac_main as mac_main;

/// `#[manager(depends_on = StandardManagers)]`: a manager of the program's
/// own (feature `app`); also `mac_toolbox::app::manager`. See
/// `mac_toolbox_macros::manager`.
#[cfg(all(feature = "app", any(target_arch = "m68k", target_arch = "powerpc")))]
pub use mac_toolbox_macros::__facade_manager as manager;

/// `p!("text")`: a Pascal string (`&'static pstr`) made at compile time,
/// MacRoman, at most 255 characters.
#[doc(inline)]
pub use crate::__mac_toolbox_p as p;

/// `m!("text")`: a MacRoman string (`&'static mstr`) made at compile time.
#[doc(inline)]
pub use crate::__mac_toolbox_m as m;

#[doc(hidden)]
#[macro_export]
macro_rules! __mac_toolbox_p {
    ($($t:tt)*) => { $crate::__private::macros::__facade_p!(($crate::__private) $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __mac_toolbox_m {
    ($($t:tt)*) => { $crate::__private::macros::__facade_m!(($crate::__private) $($t)*) };
}

// ---------------------------------------------------------------------------
// The application framework
// ---------------------------------------------------------------------------

/// The application framework (`mac-toolbox-app`): `Application`,
/// `AppBuilder`, the managers and their context. Feature `app`.
#[cfg(all(feature = "app", any(target_arch = "m68k", target_arch = "powerpc")))]
pub mod app {
    pub use mac_toolbox_app::*;

    /// `#[manager(depends_on = StandardManagers)]`: a manager of the
    /// program's own. See `mac_toolbox_macros::manager`.
    pub use crate::manager;

    /// The app framework's prelude, with the facade's macros.
    pub mod prelude {
        pub use mac_toolbox_app::prelude::*;
        pub use crate::{m, mac_main, p};
        pub use super::manager;

        /// Core's `prelude::strings` with the facade's `p!` and `m!`.
        pub mod strings {
            pub use crate::core_prelude::strings::*;
        }
    }
}

// ---------------------------------------------------------------------------
// Resources
// ---------------------------------------------------------------------------

/// Resources defined in Rust (`mac-toolbox-rsrc`): the attribute macros
/// that make a resource of an enum or a constant, the value macros of
/// `#[resource]` (`menu_def!`, `dialog!`, `button!`, ...), `ResourceId` and
/// the ID markers.
pub mod rsrc {
    pub use mac_toolbox_rsrc::*;

    pub use mac_toolbox_rsrc_macros::__facade_alert as alert_rsrc;
    pub use mac_toolbox_rsrc_macros::__facade_dialog_items as dialog_items_rsrc;
    pub use mac_toolbox_rsrc_macros::__facade_menu as menu_rsrc;
    pub use mac_toolbox_rsrc_macros::__facade_menu_bar as menu_bar_rsrc;
    pub use mac_toolbox_rsrc_macros::__facade_modal_dialog as modal_dialog_rsrc;
    pub use mac_toolbox_rsrc_macros::__facade_resource as resource;
    pub use mac_toolbox_rsrc_macros::__facade_string_list as string_list_rsrc;
    pub use mac_toolbox_rsrc_macros::__facade_window as window_rsrc;

    // The old names of four of them, which `mac_toolbox_rsrc::*` also has.
    #[doc(hidden)]
    pub use mac_toolbox_rsrc_macros::__facade_dialog_items as dialog_items;
    #[doc(hidden)]
    pub use mac_toolbox_rsrc_macros::__facade_menu as menu;
    #[doc(hidden)]
    pub use mac_toolbox_rsrc_macros::__facade_menu_bar as menu_bar;
    #[doc(hidden)]
    pub use mac_toolbox_rsrc_macros::__facade_modal_dialog as modal_dialog;
}

// ---------------------------------------------------------------------------
// mac-toolbox-async
// ---------------------------------------------------------------------------

/// async/await over the Mac's own asynchronous calls (`mac-toolbox-async`).
/// Feature `async`: `aio::spawn_local`, `aio::block_on`, `aio::time`,
/// `aio::fs`, `aio::net`, `aio::serial`, `aio::io`, `aio::sync`, and with
/// `std` the thread pool, `aio::pool`.
#[cfg(feature = "async")]
pub use mac_toolbox_async as aio;

/// AltiVec (`mac-toolbox-altivec`): loops over pixels, and `pulp` for
/// loops of the program's own, that use the G4's vector unit where there is one. Feature
/// `altivec`. For the rows of a `quickdraw::PixelBuffer`.
#[cfg(feature = "altivec")]
pub use mac_toolbox_altivec as altivec;

// ---------------------------------------------------------------------------
// mac-toolbox-gui
// ---------------------------------------------------------------------------

/// Windows and menus written as for egui (`mac-toolbox-gui`). Feature `gui`.
/// A program imports `use mac_toolbox::gui::*;`.
#[cfg(feature = "gui")]
pub mod gui {
    pub use mac_toolbox_gui::*;

    pub use mac_toolbox_gui_macros::__facade_menu_bar as menu_bar;
    pub use mac_toolbox_gui_macros::__facade_window as window;

    /// `p_rsrc!("text")`: text kept in a `STR ` resource; a `Words`.
    #[doc(inline)]
    pub use crate::__mac_toolbox_p_rsrc as p_rsrc;
    /// `run_app!(App)`: the program's `main` for an application whose window is `App`.
    #[doc(inline)]
    pub use crate::__mac_toolbox_run_app as run_app;
    /// `run_dialog!(Dialog { .. })`: the program's `main` for a program that is one modal dialog.
    #[doc(inline)]
    pub use crate::__mac_toolbox_run_dialog as run_dialog;
}

#[cfg(feature = "gui")]
#[doc(hidden)]
#[macro_export]
macro_rules! __mac_toolbox_p_rsrc {
    ($($t:tt)*) => { $crate::__private::gui_macros::__facade_p_rsrc!(($crate::__private) $($t)*) };
}

#[cfg(all(feature = "gui", not(feature = "std")))]
#[doc(hidden)]
#[macro_export]
macro_rules! __mac_toolbox_run_app {
    ($app:ty, with_alloc) => {
        #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
        #[$crate::__private::macros::__facade_mac_main(crate = $crate, with_alloc)]
        fn main() { $crate::__private::gui::__rt::run::<$app>() }
        #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
        pub fn main() { $crate::__private::gui::__rt::run::<$app>() }
    };
    ($app:ty) => {
        #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
        #[$crate::__private::macros::__facade_mac_main(crate = $crate)]
        fn main() { $crate::__private::gui::__rt::run::<$app>() }
        #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
        pub fn main() { $crate::__private::gui::__rt::run::<$app>() }
    };
}

#[cfg(all(feature = "gui", not(feature = "std")))]
#[doc(hidden)]
#[macro_export]
macro_rules! __mac_toolbox_run_dialog {
    ($dialog:expr) => {
        #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
        #[$crate::__private::macros::__facade_mac_main(crate = $crate)]
        fn main() { $crate::__private::gui::__rt::run_one_dialog(&mut $dialog) }
        #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
        pub fn main() { $crate::__private::gui::__rt::run_one_dialog(&mut $dialog) }
    };
}

// With std the program's `main` is an ordinary one, on a Mac as on the
// development computer: std's start-up calls it, and the framework does the
// rest (see `mac_toolbox_base::panic_alert` and `processes::at_exit`).

#[cfg(all(feature = "gui", feature = "std"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __mac_toolbox_run_app {
    ($app:ty, with_alloc) => {
        pub fn main() { $crate::__private::gui::__rt::run::<$app>() }
    };
    ($app:ty) => {
        pub fn main() { $crate::__private::gui::__rt::run::<$app>() }
    };
}

#[cfg(all(feature = "gui", feature = "std"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __mac_toolbox_run_dialog {
    ($dialog:expr) => {
        pub fn main() { $crate::__private::gui::__rt::run_one_dialog(&mut $dialog) }
    };
}

// ---------------------------------------------------------------------------
// Preludes
// ---------------------------------------------------------------------------

/// `use mac_toolbox::prelude::*;`: the app framework's prelude (core's
/// without the feature `app`), `#[mac_main]`, `p!`, `m!`, `init`, and the
/// resource attributes (`#[menu_rsrc]`, `#[menu_bar_rsrc]`, ...). Not for gui
/// programs, which import `mac_toolbox::gui::*`.
pub mod prelude {
    #[cfg(all(feature = "app", any(target_arch = "m68k", target_arch = "powerpc")))]
    pub use crate::app::prelude::*;
    #[cfg(all(not(feature = "app"), any(target_arch = "m68k", target_arch = "powerpc")))]
    pub use crate::core_prelude::*;

    #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
    pub use crate::init;
    pub use crate::rsrc::{
        alert_rsrc, dialog_items_rsrc, menu_bar_rsrc, menu_rsrc, modal_dialog_rsrc, resource,
        string_list_rsrc, window_rsrc, ResourceId,
    };
    pub use crate::{m, mac_main, p};
}

/// `mac-toolbox-core`'s prelude with the facade's `#[mac_main]`, `p!` and
/// `m!`: for a program written on core alone. (The app prelude binds
/// `QuickDraw` to the app framework's manager; this one to core's type.)
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
pub mod core_prelude {
    pub use mac_toolbox_core::prelude::*;
    pub use crate::{m, mac_main, p};

    /// The string types and the facade's `p!` and `m!` (core's
    /// `prelude::strings` would bring its own `p!` and `m!`, whose output
    /// names `mac_toolbox_core`, a crate a program on the facade alone does
    /// not have).
    pub mod strings {
        pub use mac_toolbox_core::prelude::strings::*;
        pub use crate::{m, p};
    }
}

// ---------------------------------------------------------------------------
// What the macros' output names
// ---------------------------------------------------------------------------

/// The paths the macros write (`<this crate>::__private::core::...`). Not for
/// programs to use by name.
#[doc(hidden)]
pub mod __private {
    #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
    pub use mac_toolbox_core as core;
    #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
    pub use mac_toolbox_sys as sys;
    pub use mac_toolbox_rsrc as rsrc;
    #[cfg(all(feature = "app", any(target_arch = "m68k", target_arch = "powerpc")))]
    pub use mac_toolbox_app as app;
    #[cfg(feature = "gui")]
    pub use mac_toolbox_gui as gui;

    pub use mac_toolbox_macros as macros;
    pub use mac_toolbox_rsrc_macros as rsrc_macros;
    #[cfg(feature = "gui")]
    pub use mac_toolbox_gui_macros as gui_macros;

    pub use crate::__mac_toolbox_panic_handler as panic_handler;
}

// The panic handler `#[mac_main]` writes into a program without std, chosen
// by this crate's `panic_alert`. (With std there is nothing to write: the
// framework installs the panic alert's hook itself.)

#[cfg(feature = "panic_alert")]
#[doc(hidden)]
#[macro_export]
macro_rules! __mac_toolbox_panic_handler {
    () => {
        #[panic_handler]
        fn _panic(info: &::core::panic::PanicInfo) -> ! {
            let message = info.message();
            if let ::core::option::Option::Some(loc) = info.location() {
                $crate::__private::core::panic::show_panic_alert_with_message(
                    &message,
                    loc.file(),
                    loc.line(),
                    loc.column(),
                )
            } else {
                $crate::__private::core::panic::show_panic_alert_with_message(&message, "<unknown>", 0, 0)
            }
        }
    };
}

#[cfg(not(feature = "panic_alert"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __mac_toolbox_panic_handler {
    () => {
        #[panic_handler]
        fn _panic(_: &::core::panic::PanicInfo) -> ! {
            $crate::__private::core::processes::__panic_exit()
        }
    };
}
