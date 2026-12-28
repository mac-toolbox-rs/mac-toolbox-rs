//! The Toolbox base layer: safe wrappers for classic Mac OS that need nothing
//! but `core` and the raw bindings in `mac-toolbox-sys`.
//!
//! This crate holds the parts of mac-toolbox-rs that the standard library port
//! builds on: windows, QuickDraw, events, files, Pascal and MacRoman strings
//! (with the Mac OS Roman table), the handle-based collections, Open Transport
//! and MacTCP networking (`net`, only without std: see below), and the small
//! Toolbox services those need (start-up and exit, low-level OS utilities, memory).
//!
//! It has no procedural-macro dependency, no panic handler and no global
//! allocator, so it can be built as a dependency of `std` (feature
//! `rustc-dep-of-std`). Programs normally use it through `mac_toolbox_core`,
//! which re-exports every module here under the same path
//! (`mac_toolbox_core::windows::Window` is `mac_toolbox_base::windows::Window`)
//! and adds the rest: menus, dialogs, controls, TextEdit, resources, sound,
//! the `p!` and `m!` literals and the prelude.
//!
//! # Features
//!
//! - `utf8`: MacRoman <-> UTF-8 conversion (the `encoding` module, `Display`
//!   and `chars()` on the string types).
//! - `alloc`: reserved, and does nothing yet, as in `mac_toolbox_core`. Nothing
//!   here uses the `alloc` crate: the collections are built on Memory Manager
//!   handles. (Linking `alloc` would make every program supply a global
//!   allocator.)
//! - `std`: the program uses Rust's standard library too (see `console`,
//!   `main_thread`, `processes::at_exit`, and below).
//!
//! # With std, std's API where std has one
//!
//! With the feature `std` a program uses std for what std does, from any
//! thread (the C library marshals what needs the main thread), and the
//! framework's version of it is not public:
//!
//! | Without std | With std |
//! |---|---|
//! | `processes::exit_to_shell()` | `std::process::exit(0)`, or return from `main` |
//! | `os::get_date_time()` | `std::time::SystemTime::now()` |
//! | `os::tick_count()`, `AppContext::tick_count()` (mac-toolbox-app) | `std::time::Instant` |
//! | `os::delay(ticks)` | `std::thread::sleep(duration)` |
//! | `files::default_volume()`, `files::volume_on_drive()`, `files::VolumeInfo` | `std::env::current_dir()` (the application's folder) and `std::fs` (a relative path starts there) |
//! | `net` (below) | `std::net` |
//! | `MacAllocator` as `#[global_allocator]`, `#[mac_main(with_alloc)]` (mac-toolbox-core) | std's allocator (the C library's `malloc`) |
//!
//! A program that names one of them does not compile: ``function `exit_to_shell` is
//! private``, with a "use of deprecated function" warning beside it that names
//! the std API (`processes::exit_to_shell` and the others are compiled
//! `pub(crate)` and `#[deprecated]` with std: see `__std_replaces!`; the
//! framework's own code still calls them). A method (`AppContext::tick_count`)
//! gives ``method `tick_count` is private`` without the note: rustc reports a
//! private method that way.
//!
//! **On 68k `Instant` and `thread::sleep` need a C library with the monotonic
//! clock** (clang-retro-mac-sdk 70e2201, "a 68k clock that cannot go back"). On 68k
//! they read the `Microseconds` trap, which on a Quadra (seen in QEMU, System
//! 7.6.1) now and then gives one reading 83.3 ms ahead and the next back; that
//! C library's `__mac_microseconds` never goes back, so an `Instant` is
//! monotonic and a sleep is never short. A 68k program linked against an
//! older C library (the toolchain's bundled one, before that commit) still has
//! the jumping clock, and with std the framework no longer offers
//! `tick_count`/`delay` instead. PowerPC (`UpTime`) never jumped. The
//! Toolbox's own tick values stay public: an event's `when()`,
//! `double_click_time()` and `caret_time()` are ticks and compare with each
//! other (a double click is two clicks whose `when()`s are at most
//! `double_click_time()` apart); the framework's own timing (the event loop's
//! idle cadence, mac-toolbox-gui's `wake_every`, the caret) reads `TickCount`
//! as before.
//!
//! Where the std API is not the same thing:
//!
//! - **The end of the program.** `exit_to_shell` never left the console
//!   window waiting; `std::process::exit` and a return from `main` do, with
//!   "[Finished: press a key or click]", when the program printed after it
//!   last asked for an event (see `console`). A program that prints its last
//!   line and wants to end at once calls `console::mark_seen()` before
//!   `std::process::exit(0)`. The framework's own ends (`Command::Quit`,
//!   `ui.quit()`, the panic alert) never wait.
//! - **The time.** `os::get_date_time` is the Mac's clock, which is local
//!   time; `SystemTime::now()` is UTC, worked out from the clock and the time
//!   zone of the Map (or Date & Time) control panel, and right only when
//!   that is set. std has no local time: `os::local_date_time(time)` gives
//!   a `SystemTime`'s local calendar reading (`os::DateTime`), and
//!   `os::gmt_offset()` the zone's offset in seconds, daylight saving
//!   included (both from any thread; the zone the C library made
//!   `SystemTime` UTC with, read at start-up, so `local_date_time(SystemTime::now())`
//!   is what the clock says). `os::location()` reads the control panel's
//!   setting now (main thread), with the daylight saving flag; `None` on a
//!   system without `ReadLocation` (the 64K ROM; a Macintosh Plus with
//!   System 3 has it), where the offset is 0.
//! - **The current folder.** `std::env::current_dir()` and relative paths
//!   are the File Manager's default directory at the time of the call: the
//!   application's folder when the program starts, and after that what
//!   `std::env::set_current_dir` made it (a file dialog of the framework that
//!   is cancelled does not change it). The volume's name is the first part of the path
//!   (`/Macintosh HD/...`). A volume's free space and size have no std call:
//!   `files::volume_stats_of(path)` gives them (and the volume's name) for
//!   the volume a path is on, `files::volume_stats(ref_num)` by reference
//!   number (both from any thread, on the same basis as `std::fs`: the call is
//!   made on the main thread; the whole sizes where the system has
//!   `PBXGetVolInfo`, System 7.5.2 and later).
//! - **Timing.** `Instant` counts microseconds, `TickCount` 1/60 s; the two
//!   are not interchangeable, and an `Instant` is not an event's `when()`.
//!   `thread::sleep` on the main thread lets the program's other threads run
//!   (the C library's `nanosleep` yields); `os::delay` (the `Delay` trap)
//!   stopped them all.
//! - **Line ends.** Rust's `"\n"` is not the Toolbox's `"\r"`, and no
//!   conversion changes it by itself: `strings::to_mac_line_ends` before text
//!   goes to TextEdit or a dialog, `strings::from_mac_line_ends` for text
//!   that comes back (std).
//!
//! What stays with std: `processes::at_exit` (std has no exit hooks; they run
//! at `std::process::exit` and at the return from `main` too), `os::sys_environs`
//! and the other machine queries (`os::location`, `os::gmt_offset`,
//! `files::volume_stats`), the Memory Manager (`handle`, `collections`,
//! `mem`), Pascal and MacRoman strings, `encoding`, and every Toolbox call.
//! Those are the main thread's, as the Toolbox is (`main_thread`): a worker
//! makes std data and sends it to the main thread, which converts it. The
//! exceptions are pure or std-like: `os::gmt_offset`, `os::local_date_time`,
//! `os::DateTime`, `files::volume_stats(_of)` and the text conversions work
//! on any thread.
//!
//! # Toolbox interop
//!
//! One rule: std types on any thread, Toolbox types on the main thread,
//! convert on the main thread. The conversions (`TryFrom<&str>` for
//! `Pstr255`, `String::from(&pstr)`, `HVec::try_from(&[T])`, ...) are listed
//! in [`strings::toolbox_interop`].
//!
//! # Networking: `std::net` with std, `net` without
//!
//! With the feature `std` a program's networking is `std::net` (it works
//! from any thread). The framework's own networking, the module `net` (Open
//! Transport and MacTCP: `OpenTransport`, `TcpStream`, `UdpSocket`,
//! `DnsResolver`, `mactcp`, ...), is then not there at all: not exported,
//! never started, not linked. A program without std uses `net` (main thread
//! only; it waits by polling, `net::idle`). The feature decides for the
//! whole build: when any crate turns on `std` here, `net` is gone for every
//! crate above as well (they write their networking inside `__with_net!`).

#![no_std]
// `main_thread::MainThreadOnly`: neither `Send` nor `Sync`, said in so many words.
#![feature(negative_impls)]
// `serial`: the SCC's local loop-back is set with interrupts off (68k inline assembly).
#![cfg_attr(target_arch = "m68k", feature(asm_experimental_arch))]
// With std: the weak fallback of `main_thread::threads_running` (the C
// library's count of threads, when it has one).
#![cfg_attr(all(feature = "std", not(target_os = "aux")), feature(linkage))]
// With std: the modal dialogs' filter while threads run (`main_thread`).
// `aio`: the Open Transport notifier is an `extern "pascal"` function.
// 68k without std: the grow-zone function of the memory reserve (`mem`).
// PowerPC: what Navigation Services gives its events to (`files`).
// (One attribute: a feature named twice does not compile.)
#![cfg_attr(
    any(all(feature = "std", not(target_os = "aux")), feature = "aio", target_arch = "m68k", target_arch = "powerpc"),
    feature(abi_pascal)
)]

// With the feature `std` the program also uses Rust's standard library (see
// `console` and `processes::exit_to_shell`).
#[cfg(feature = "std")]
extern crate std;

#[cfg(all(feature = "aio", feature = "alloc", not(feature = "std")))]
extern crate alloc;
#[cfg(all(feature = "aio", feature = "std"))]
extern crate alloc;

pub extern crate mac_toolbox_sys;

// Raw FFI bindings, as `crate::sys` (and `mac_toolbox_base::sys`).
pub use mac_toolbox_sys as sys;

// Error types
pub mod error;

// Handle-based memory management (core types)
pub mod handle;

// Handle-based collections
pub mod collections;

// MacRoman encoding support (behind utf8 feature)
#[cfg(feature = "utf8")]
pub mod encoding;

// String types (Pascal and MacRoman)
pub mod strings;
pub use strings::{mstr, pstr, Pstr15, Pstr255, Pstr27, Pstr31, Pstr32, Pstr63};

// OSUtils toolbox functions
pub mod os;

// Process management functions
pub mod compat;
pub mod processes;

// MacMemory memory management
pub mod mem;

// The C library's memory plan (mac_memory!) and temporary buffers.
pub mod memplan;

// Volumes
pub mod files;

// QuickDraw graphics
pub mod quickdraw;

// Window Manager
pub mod windows;

// Standalone Toolbox initialization
pub mod init;

// Which thread may call the Toolbox, and how other threads reach it
pub mod main_thread;

pub use quickdraw::QuickDraw;

// Event Manager
pub mod events;

// Open Transport and MacTCP networking: programs without std only (with std, std::net)
#[cfg(not(feature = "std"))]
pub mod net;

/// `__with_net! { items }`: the items when this crate has its networking
/// (`net`, that is without the feature `std`), nothing otherwise. The crates
/// above write their networking items inside it, so that they follow this
/// crate's feature and not their own: `std` turned on here by any crate of the
/// build hides the framework's networking everywhere (cargo unifies features
/// per crate, so a crate above may itself be built without `std`).
#[cfg(not(feature = "std"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __with_net {
    ($($item:tt)*) => { $($item)* };
}

/// See the other definition: with `std` the items are left out.
#[cfg(feature = "std")]
#[doc(hidden)]
#[macro_export]
macro_rules! __with_net {
    ($($item:tt)*) => {};
}

/// `__without_std! { items }`: the items when this crate is built without
/// the feature `std`, nothing otherwise. As `__with_net!`, it lets the crates
/// above follow this crate's feature rather than their own.
#[cfg(not(feature = "std"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __without_std {
    ($($item:tt)*) => { $($item)* };
}

/// See the other definition: with `std` the items are left out.
#[cfg(feature = "std")]
#[doc(hidden)]
#[macro_export]
macro_rules! __without_std {
    ($($item:tt)*) => {};
}

/// `__with_std! { items }`: the items when this crate is built with the
/// feature `std`, nothing otherwise (the opposite of `__without_std!`).
#[cfg(not(feature = "std"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __with_std {
    ($($item:tt)*) => {};
}

/// See the other definition: with `std` the items are there.
#[cfg(feature = "std")]
#[doc(hidden)]
#[macro_export]
macro_rules! __with_std {
    ($($item:tt)*) => { $($item)* };
}

/// `__std_replaces! { "the std API"; pub item }`: an API that std replaces.
/// Without the feature `std` (of this crate) the item is as written. With it
/// the item is `pub(crate)` and `#[deprecated]` with the note: a program that
/// names it gets ``function `...` is private`` and, beside it, the note,
/// which names the std API to use; the framework's own code (in the crate
/// that defines it) still calls it. Works for a free item and for a method
/// in an `impl` block.
#[cfg(not(feature = "std"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __std_replaces {
    ($std:literal; $(#[$attr:meta])* pub $($item:tt)*) => {
        $(#[$attr])*
        pub $($item)*
    };
}

/// See the other definition: with `std` the item is not public.
#[cfg(feature = "std")]
#[doc(hidden)]
#[macro_export]
macro_rules! __std_replaces {
    ($std:literal; $(#[$attr:meta])* pub $($item:tt)*) => {
        $(#[$attr])*
        #[allow(dead_code)]
        #[deprecated(note = $std)]
        pub(crate) $($item)*
    };
}

// Where `println!` goes (std only)
#[cfg(all(feature = "std", not(target_os = "aux")))]
pub mod console;

// The panic hook of a program that uses std: the panic alert, when the
// program has its resources (mac-toolbox-core's feature `panic_alert`)
#[cfg(feature = "std")]
pub mod panic_alert;

// The serial ports (the Serial Driver), with and without std
pub mod serial;

// Futures over the Mac's own asynchronous calls: the interrupt-level half of
// mac-toolbox-async and its I/O sources (feature `aio`; with and without std).
#[cfg(feature = "aio")]
pub mod aio;

// The Notification Manager
pub mod notification;

// Calls of the shared libraries that not every Mac has
#[doc(hidden)]
pub mod shared;

// Pages of HTML in a window (Apple's HTML Rendering Library)
pub mod html;

// Scripts (the Open Scripting Architecture)
pub mod script;

// The pointer and the keys, in the user's place
pub mod input;

// What is on the screen
pub mod screen;

// The Finder's requests: open documents, quit
pub mod apple_events;

// Terminals and the folder "/" for UNIX programs
#[cfg(all(feature = "std", target_arch = "powerpc"))]
pub mod unix;

/// The part of a panic's source path that the panic alert shows: what
/// follows the last `src/` (`handle/raw.rs` for a file of this crate, whose
/// path is absolute when it is a path dependency), else the file name, so
/// that `file:line:column` fits on one line of the alert. At the end (see the
/// note on panic locations in `CLAUDE.md`).
#[doc(hidden)]
#[inline]
pub fn __short_source_file(file: &str) -> &str {
    // `get`, not indexing: nothing here can panic (a panic path would bring
    // in `core`'s formatting of strings, kilobytes on 68k).
    let bytes = file.as_bytes();
    let mut end = bytes.len();
    while end >= 4 {
        if bytes.get(end - 4..end) == Some(b"src/".as_slice()) {
            return file.get(end..).unwrap_or(file);
        }
        end -= 1;
    }
    match bytes.iter().rposition(|&b| b == b'/') {
        Some(slash) => file.get(slash + 1..).unwrap_or(file),
        None => file,
    }
}
