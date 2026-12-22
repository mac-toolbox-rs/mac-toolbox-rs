//! # mac-toolbox-async
//!
//! `async`/`await` on the classic Mac OS, over the Mac's own asynchronous
//! calls: the File Manager's and the Device Manager's `PB...Async` calls with
//! a completion routine (from the 64K ROM on), MacTCP's asynchronous control
//! calls, Open Transport's notifiers, the Serial Driver, and the Time
//! Manager. A completion routine wakes the future that waits for it; a small
//! executor runs the futures on the main thread. No threads are needed, so
//! the same code runs on a Macintosh 128K and on Mac OS 9.
//!
//! ```ignore
//! use mac_toolbox_async::{block_on, fs::File, time::{sleep, timeout}, join};
//! use core::time::Duration;
//!
//! block_on(async {
//!     let ticker = async { for _ in 0..5 { sleep(Duration::from_millis(100)).await } };
//!     let saver = async {
//!         let mut f = File::create("Log").await?;
//!         f.write_all_at(0, b"hello").await?;
//!         f.close().await
//!     };
//!     let ((), saved) = join(ticker, saver).await;
//!     saved
//! });
//! ```
//!
//! ## Running futures
//!
//! | | Needs | Tasks |
//! |---|---|---|
//! | [`block_on`] | nothing | one future (and the `spawn_local` tasks) |
//! | [`Executor`] | nothing: tasks pinned on the stack (`core::pin::pin!`) | up to `N` (at most 31 without `alloc`) |
//! | [`spawn_local`] | `alloc` (an allocator, or std) | any number; a [`JoinHandle`] each |
//! | an event loop | [`runtime::poll`] each pass, [`runtime::sleep_ticks`] as the sleep | the `spawn_local` tasks |
//!
//! Tasks run on the main thread only (none of this is `Send`), between
//! events: they may use the Toolbox between two awaits. A task that blocks
//! (a long computation, a synchronous call) blocks every task: with std,
//! a computation goes to the thread pool (`pool::run`, `pool::map`: one
//! closure per processor under Multiprocessing Services), and a call that
//! waits to `spawn_blocking`.
//!
//! ## I/O
//!
//! [`fs`] (files), [`net`] (TCP over Open Transport or MacTCP) and
//! [`serial`] are mac-toolbox-base's `aio` sources. They stand beside std's
//! `std::fs` and `std::net`: with std, `std::net` stays the blocking
//! networking API and `aio::net` is the asynchronous one, with no
//! conversion between them. What dropping a future in flight does is
//! documented per source; it never leaves the system writing into memory
//! that has been freed.
//!
//! Calls that complete inside their trap (the File Manager on SCSI disks
//! before SCSI Manager 4.3, and in the emulators) take from a cooperative
//! budget: after 8 such completions, or a tick, in one poll the future
//! yields once, so a long copy does not freeze the event loop.
//!
//! ## Time
//!
//! [`time`]: `Instant`, `sleep`, `timeout`, `interval` on
//! `core::time::Duration`. The Time Manager wakes a sleep where the system
//! has the revised Time Manager (System 6.0.3 on); elsewhere the executor
//! polls the clock, to a tick (1/60 s).

#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;
// (The host stand-in of `platform` uses it too.)
#[cfg(any(feature = "std", test, not(any(target_arch = "m68k", target_arch = "powerpc"))))]
extern crate std;

mod combinators;
mod executor;
mod platform;
mod timer;
mod waker;

pub mod io;
pub mod runtime;
pub mod time;

#[cfg(feature = "alloc")]
mod group;
#[cfg(feature = "alloc")]
mod local;
#[cfg(feature = "alloc")]
pub mod sync;
#[cfg(feature = "alloc")]
mod task;
#[cfg(feature = "std")]
pub mod pool;

pub use combinators::{join, join3, race, select, yield_now, Either, Join, Select, YieldNow};
#[cfg(feature = "alloc")]
pub use group::{join_all, select_all, JoinAll, SelectAll};
pub use executor::{block_on, Executor, Full};
#[cfg(feature = "alloc")]
pub use local::{spawn_local, tasks, tasks_ended, try_spawn_local, Cancelled, JoinHandle, SpawnError};
#[cfg(feature = "alloc")]
pub use task::Task;
#[cfg(feature = "std")]
pub use pool::{spawn_blocking, BLOCKING_THREADS};

/// Files: the File Manager's calls, asynchronously (see
/// `mac_toolbox_base::aio::fs`).
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
pub mod fs {
    pub use mac_toolbox_base::aio::fs::*;

    /// The whole data fork.
    #[cfg(feature = "alloc")]
    pub async fn read(path: impl AsMacPath) -> crate::io::Result<alloc::vec::Vec<u8>> {
        let mut f = File::open_read(path).await?;
        let len = f.len().await? as usize;
        let mut v = alloc::vec::Vec::with_capacity(len);
        let mut chunk = [0u8; 1024];
        let mut pos = 0u32;
        loop {
            let n = f.read_at(pos, &mut chunk).await?;
            if n == 0 {
                break;
            }
            v.extend_from_slice(&chunk[..n]);
            pos += n as u32;
        }
        f.close().await?;
        Ok(v)
    }
}

/// TCP over Open Transport or MacTCP (see `mac_toolbox_base::aio::net`).
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
pub mod net {
    pub use mac_toolbox_base::aio::net::*;
}

/// The serial ports (see `mac_toolbox_base::aio::serial`).
#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
pub mod serial {
    pub use mac_toolbox_base::aio::serial::*;
}

#[cfg(all(test, not(any(target_arch = "m68k", target_arch = "powerpc"))))]
mod tests;
