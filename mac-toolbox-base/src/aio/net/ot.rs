//! Open Transport: a TCP endpoint in synchronous, nonblocking mode with a
//! notifier. The notifier (deferred-task level) only counts events, sets
//! `PENDING` and wakes the process; the futures make the nonblocking calls
//! on the main thread and wait while they say `kOTNoDataErr` / `kOTFlowErr`.
//! So nothing is in flight between two polls: a dropped future leaves no
//! call behind, and a read fills the caller's own buffer.
//!
//! The connect is the exception: a synchronous `OTConnect` waits for the
//! connection whatever the blocking mode (measured on Mac OS 9: 75 to 108 s
//! for an address that does not answer, with every task and the event loop
//! stopped). So the endpoint is asynchronous while it connects: `OTConnect`
//! returns at once, the notifier counts `T_CONNECT` or `T_DISCONNECT`, and
//! the future takes the result (`OTRcvConnect`) and makes the endpoint
//! synchronous again. A connect dropped meanwhile closes the endpoint.
//!
//! A call that finds its data (or room) at once takes a unit of the
//! cooperative budget, as the File Manager's calls do (see `coop`): a task
//! reading what has arrived byte by byte gives the loop a turn every 8
//! reads or every tick.

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{addr_of_mut, null_mut};
use core::sync::atomic::{AtomicU32, Ordering};
use core::task::{Context, Poll, Waker};

use super::super::cell::MainCell;
use super::super::coop;
use super::super::io::{Error, ErrorKind, Result};
use super::super::irq;
use super::SocketAddrV4;
use crate::sys;

const NO_DATA: i32 = -3162;
const FLOW: i32 = -3161;
const LOOK: i32 = -3158;
const OUT_STATE: i32 = -3155;
const T_CONNECT: i32 = 0x0002;
const T_DISCONNECT: i32 = 0x0010;
const T_ORDREL: i32 = 0x0080;
const CONN_REFUSED: i32 = -3260;
const CONN_RESET: i32 = -3253;

/// What the notifier writes, and what the main thread keeps beside it. A
/// nonrelocatable block, freed after the endpoint is closed (no notifier
/// runs after `OTCloseProvider`).
#[repr(C)]
struct Notify {
    /// notifier: counts every event (one writer: the notifier).
    events: AtomicU32,
    /// main: the count when the waiting future last looked, and its waker.
    seen: u32,
    waker: Option<Waker>,
    next: *mut Notify,
}

struct Endpoints {
    head: *mut Notify,
}

static ENDPOINTS: MainCell<Endpoints> = MainCell::new(Endpoints { head: null_mut() });

/// The notifier. Deferred-task level: one counter store, `PENDING`, and
/// `WakeUpProcess` (interrupt safe). Touches only its context block (alive
/// until the endpoint is closed, after which it is not called) and statics.
#[no_mangle]
pub unsafe extern "pascal" fn mtb_aio_ot_notifier(context: *mut c_void, _code: sys::OTEventCode, _result: sys::OTResult, _cookie: *mut c_void) {
    // SAFETY: `context` is the endpoint's Notify block (see above).
    unsafe {
        let n = context as *mut Notify;
        let p = (*n).events.as_ptr();
        // One writer (this notifier, not re-entered for one endpoint); a
        // volatile load and store keep their order on 68k.
        core::ptr::write_volatile(p, core::ptr::read_volatile(p).wrapping_add(1));
    }
    irq::signal();
}

/// `InitOpenTransport`, where the system has Open Transport (Gestalt
/// `'otan'`). With std the C library may have opened it already for
/// `std::net`; a second `InitOpenTransport` of the same client is counted
/// by Open Transport.
pub(crate) fn init() -> bool {
    #[cfg(target_arch = "m68k")]
    {
        if !crate::compat::trap_available(0xA1AD) {
            return false;
        }
        let mut r: i32 = 0;
        // SAFETY: Gestalt exists (checked above).
        if unsafe { sys::Gestalt(u32::from_be_bytes(*b"otan"), &mut r) } != 0 || r & 1 == 0 {
            return false;
        }
    }
    // SAFETY: main thread; Open Transport's own initialization.
    unsafe { sys::InitOpenTransport() == 0 }
}

/// `CloseOpenTransport` at exit, when `init` opened it. With std too: Open
/// Transport counts the opens of one client, so this ends only this layer's
/// (the C library closes its own for `std::net`); a std program on Mac OS 9
/// that left this one open hung at its end (measured: the menu bar stayed
/// the program's, with no window, and the Finder never came back).
pub(crate) fn close() {
    // SAFETY: main thread, at exit; every endpoint of ours is closed.
    unsafe {
        sys::CloseOpenTransport()
    };
}

/// Wakes the futures waiting on endpoints that had an event since they
/// last looked.
pub(crate) fn turn() {
    loop {
        let w = ENDPOINTS.with(|e| {
            let mut n = e.head;
            // SAFETY: main thread; the list holds live blocks.
            unsafe {
                while !n.is_null() {
                    if (*n).events.load(Ordering::SeqCst) != (*n).seen {
                        if let Some(w) = (*n).waker.take() {
                            return Some(w);
                        }
                    }
                    n = (*n).next;
                }
            }
            None
        });
        match w {
            Some(w) => w.wake(),
            None => break,
        }
    }
}

/// Endpoints with a future waiting.
pub(crate) fn waiting() -> u32 {
    ENDPOINTS.with(|e| {
        let mut count = 0;
        let mut n = e.head;
        // SAFETY: main thread; live blocks.
        unsafe {
            while !n.is_null() {
                if (*n).waker.is_some() {
                    count += 1;
                }
                n = (*n).next;
            }
        }
        count
    })
}

/// At exit: closes the endpoints still open (their streams never drop in a
/// program that is ending). The blocks stay, with `ep` null, so a stream
/// that does drop later neither closes nor frees anything twice.
pub(crate) fn shutdown() {
    ENDPOINTS.with(|e| {
        let mut n = e.head;
        // SAFETY: main thread; live blocks. Each block records its endpoint
        // right after the Notify (see `Stream::open`).
        unsafe {
            while !n.is_null() {
                let ep = (*(n as *mut Block)).ep;
                if !ep.is_null() {
                    sys::OTCloseProvider(ep);
                    (*(n as *mut Block)).ep = null_mut();
                }
                n = (*n).next;
            }
        }
    });
}

/// The block of one endpoint: the notifier's part first.
#[repr(C)]
struct Block {
    notify: Notify,
    /// main: the endpoint; null once `shutdown` closed it.
    ep: sys::EndpointRef,
    /// main: read-ahead for small reads (`Stream::rx_at..rx_len`).
    rx: [u8; RX_AHEAD],
}

/// A read for fewer bytes than this takes up to this many from Open
/// Transport into the stream's block and is served from there: an `OTRcv`
/// per byte made a byte-at-a-time reader (`read_until` without a
/// `BufReader`) 8 to 9 times slower than on MacTCP, whose stream keeps the
/// rest of each receive (atk_net: 49,152 bytes one at a time, 447 ms on OT
/// against 51 ms on MacTCP).
const RX_AHEAD: usize = 256;

/// `InetAddress` (AF_INET).
#[repr(C)]
struct InetAddress {
    family: u16,
    port: u16,
    host: u32,
    unused: [u8; 8],
}

pub(crate) struct Stream {
    block: *mut Block,
    /// What of the block's read-ahead is not read yet.
    rx_at: u16,
    rx_len: u16,
    /// `T_ORDREL` received: reads give 0.
    eof: bool,
    /// `T_DISCONNECT` received (a reset): reads and writes give
    /// `NotConnected` after the one `ConnectionReset`.
    reset: bool,
    closed: bool,
}

impl Stream {
    fn ep(&self) -> sys::EndpointRef {
        // SAFETY: our live block.
        unsafe { (*self.block).ep }
    }

    fn open() -> Result<Stream> {
        crate::main_thread::assert_main("aio::net::TcpStream::connect");
        // SAFETY: Open Transport calls on the main thread; the block is
        // zeroed, nonrelocatable, written whole before the notifier is
        // installed.
        unsafe {
            let block = sys::NewPtrClear(size_of::<Block>() as sys::Size) as *mut Block;
            if block.is_null() {
                return Err(Error::out_of_memory());
            }
            block.write(Block {
                notify: Notify { events: AtomicU32::new(0), seen: 0, waker: None, next: null_mut() },
                ep: null_mut(),
                rx: [0; RX_AHEAD],
            });
            let config = sys::OTCreateConfiguration(b"tcp\0".as_ptr() as *const i8);
            let mut err: sys::OSStatus = 0;
            let ep = sys::OTOpenEndpoint(config, 0, null_mut(), &mut err);
            if ep.is_null() || err != 0 {
                sys::DisposePtr(block as sys::Ptr);
                return Err(Error::from_os(if err != 0 { err } else { -3211 }));
            }
            let r = sys::OTBind(ep, null_mut(), null_mut());
            if r != 0 {
                sys::OTCloseProvider(ep);
                sys::DisposePtr(block as sys::Ptr);
                return Err(Error::from_os(r));
            }
            (*block).ep = ep;
            ENDPOINTS.with(|e| {
                (*block).notify.next = e.head;
                e.head = block as *mut Notify;
            });
            sys::OTInstallNotifier(ep, Some(mtb_aio_ot_notifier), block as *mut c_void);
            sys::OTSetNonBlocking(ep);
            Ok(Stream { block, rx_at: 0, rx_len: 0, eof: false, reset: false, closed: false })
        }
    }

    /// Tries `attempt`; `None` means "not yet": wait for the next event.
    /// Each attempt is held to the cooperative budget's tick limit (Open
    /// Transport's calls are cheap, so units are not counted); past it, this
    /// yields once (before the attempt, so nothing taken from the endpoint
    /// is held back).
    fn poll_ready<T>(&mut self, cx: &mut Context<'_>, mut attempt: impl FnMut(&mut Self) -> Option<T>) -> Poll<T> {
        if !coop::consume_cheap() {
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        // SAFETY: main thread; our live block. The count is read before the
        // attempt, so an event during it shows as a difference.
        unsafe {
            let n = addr_of_mut!((*self.block).notify);
            let seen = (*n).events.load(Ordering::SeqCst);
            if let Some(v) = attempt(self) {
                (*n).waker = None;
                return Poll::Ready(v);
            }
            (*n).seen = seen;
            match &(*n).waker {
                Some(w) if w.will_wake(cx.waker()) => {}
                _ => (*n).waker = Some(cx.waker().clone()),
            }
            if (*n).events.load(Ordering::SeqCst) != seen {
                cx.waker().wake_by_ref();
            }
            Poll::Pending
        }
    }

    fn check_open(&self) -> Result<()> {
        if self.ep().is_null() || self.reset {
            Err(Error::new(ErrorKind::NotConnected))
        } else {
            Ok(())
        }
    }

    /// Takes a `T_DISCONNECT` and gives its reason as an error: the TCP
    /// module's reason is a UNIX error number (`ECONNREFUSED`, `ETIMEDOUT`,
    /// `ECONNRESET`, ...), which Open Transport's errors spell -3199 - errno.
    fn take_disconnect(&mut self, default: i32) -> Error {
        self.reset = true;
        // SAFETY: our endpoint; `discon` is a zeroed TDiscon with no buffer
        // for data (maxlen 0), alive across the call.
        let reason = unsafe {
            let mut discon: sys::TDiscon = core::mem::zeroed();
            if sys::OTRcvDisconnect(self.ep(), &mut discon) == 0 {
                discon.reason as i32
            } else {
                0
            }
        };
        let code = match reason {
            r if r > 0 && r < 200 => -3199 - r,
            r if r < 0 => r,
            _ => default,
        };
        Error::from_os(code)
    }

    fn look_error(&mut self, default: i32) -> Error {
        // SAFETY: our endpoint.
        let look = unsafe { sys::OTLook(self.ep()) };
        if look == T_DISCONNECT {
            self.take_disconnect(default)
        } else {
            Error::from_os(LOOK)
        }
    }

    pub(crate) async fn connect(addr: SocketAddrV4) -> Result<Stream> {
        let mut s = Self::open()?;
        let mut inet = InetAddress { family: 2, port: addr.port(), host: addr.ip().to_bits(), unused: [0; 8] };
        // Asynchronous for the connect (see the module): OTConnect returns
        // at once, and the notifier counts the connection's event.
        // SAFETY: our endpoint, on the main thread.
        unsafe { sys::OTSetAsynchronous(s.ep()) };
        // SAFETY: a zeroed TCall whose address buffer is `inet`, alive across
        // the call (Open Transport copies the address before returning, in
        // either mode).
        let r = unsafe {
            let mut call: sys::TCall = core::mem::zeroed();
            call.addr = sys::TNetbuf {
                maxlen: size_of::<InetAddress>() as sys::OTByteCount,
                len: size_of::<InetAddress>() as sys::OTByteCount,
                buf: addr_of_mut!(inet) as *mut u8,
            };
            sys::OTConnect(s.ep(), &mut call, null_mut())
        };
        if r != 0 && r != NO_DATA {
            return Err(if r == LOOK { s.look_error(CONN_REFUSED) } else { Error::from_os(r) });
        }
        // Waits for T_CONNECT (or T_DISCONNECT). The connect asks for no
        // budget: it completes once.
        core::future::poll_fn(|cx| {
            // SAFETY: main thread; our live block (as in `poll_ready`).
            unsafe {
                let n = addr_of_mut!((*s.block).notify);
                let seen = (*n).events.load(Ordering::SeqCst);
                if let Err(e) = s.check_open() {
                    return Poll::Ready(Err(e));
                }
                let look = sys::OTLook(s.ep());
                if look == T_CONNECT {
                    (*n).waker = None;
                    // No call information wanted.
                    let r = sys::OTRcvConnect(s.ep(), null_mut());
                    return Poll::Ready(if r == 0 { Ok(()) } else { Err(Error::from_os(r)) });
                }
                if look == T_DISCONNECT {
                    (*n).waker = None;
                    return Poll::Ready(Err(s.take_disconnect(CONN_REFUSED)));
                }
                (*n).seen = seen;
                match &(*n).waker {
                    Some(w) if w.will_wake(cx.waker()) => {}
                    _ => (*n).waker = Some(cx.waker().clone()),
                }
                if (*n).events.load(Ordering::SeqCst) != seen {
                    cx.waker().wake_by_ref();
                }
                Poll::Pending
            }
        })
        .await?;
        // Synchronous (and nonblocking) again for reads and writes.
        // SAFETY: our endpoint, connected; main thread.
        unsafe { sys::OTSetSynchronous(s.ep()) };
        Ok(s)
    }

    /// Copies what is left of the read-ahead into `buf`.
    fn take_ahead(&mut self, buf: &mut [u8]) -> usize {
        let (at, len) = (self.rx_at as usize, self.rx_len as usize);
        let n = buf.len().min(len - at);
        // SAFETY: our live block; `at + n <= len <= RX_AHEAD`.
        let ahead = unsafe { &(*self.block).rx };
        buf[..n].copy_from_slice(&ahead[at..at + n]);
        self.rx_at = (at + n) as u16;
        n
    }

    pub(crate) fn poll_read(&mut self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }
        // What a small read took ahead comes first (before an end or a reset
        // that came after it), under the same tick limit as a read from the
        // endpoint: without it a byte-at-a-time reader served from here
        // never yielded (the porter's chat: 2000 lines read in one poll, its
        // 17 ms pulse task 4 wakes in 316 ms).
        if self.rx_at < self.rx_len {
            if !coop::consume_cheap() {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
            return Poll::Ready(Ok(self.take_ahead(buf)));
        }
        if self.reset {
            return Poll::Ready(Err(Error::new(ErrorKind::NotConnected)));
        }
        if self.eof {
            return Poll::Ready(Ok(0));
        }
        self.poll_ready(cx, |s| {
            if let Err(e) = s.check_open() {
                return Some(Err(e));
            }
            let mut flags: sys::OTFlags = 0;
            let ahead = buf.len() < RX_AHEAD;
            let (to, room) = if ahead {
                // SAFETY: our live block, not borrowed elsewhere now.
                (unsafe { addr_of_mut!((*s.block).rx) } as *mut u8, RX_AHEAD)
            } else {
                (buf.as_mut_ptr(), buf.len())
            };
            // SAFETY: nonblocking: Open Transport copies into `to` before
            // returning, at most `room` bytes (the caller's buffer or the
            // block's read-ahead).
            let r = unsafe { sys::OTRcv(s.ep(), to as *mut c_void, room as sys::OTByteCount, &mut flags) };
            if r >= 0 && ahead {
                s.rx_at = 0;
                s.rx_len = r as u16;
                Some(Ok(s.take_ahead(buf)))
            } else if r >= 0 {
                Some(Ok(r as usize))
            } else if r == NO_DATA {
                None
            } else if r == LOOK {
                // SAFETY: our endpoint.
                let look = unsafe { sys::OTLook(s.ep()) };
                if look == T_ORDREL {
                    // SAFETY: as above.
                    unsafe { sys::OTRcvOrderlyDisconnect(s.ep()) };
                    s.eof = true;
                    Some(Ok(0))
                } else if look == T_DISCONNECT {
                    Some(Err(s.take_disconnect(CONN_RESET)))
                } else {
                    None
                }
            } else if r == OUT_STATE {
                s.eof = true;
                Some(Ok(0))
            } else {
                Some(Err(Error::from_os(r)))
            }
        })
    }

    pub(crate) fn poll_write(&mut self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        if data.is_empty() {
            return Poll::Ready(Ok(0));
        }
        self.poll_ready(cx, |s| {
            if let Err(e) = s.check_open() {
                return Some(Err(e));
            }
            // SAFETY: nonblocking: Open Transport copies the data before
            // returning.
            let r = unsafe { sys::OTSnd(s.ep(), data.as_ptr() as *mut c_void, data.len() as sys::OTByteCount, 0) };
            if r >= 0 {
                Some(Ok(r as usize))
            } else if r == FLOW || r == NO_DATA {
                None
            } else if r == LOOK {
                Some(Err(s.look_error(CONN_RESET)))
            } else {
                Some(Err(Error::from_os(r)))
            }
        })
    }

    pub(crate) fn poll_close(&mut self, _cx: &mut Context<'_>) -> Poll<Result<()>> {
        if self.closed {
            return Poll::Ready(Ok(()));
        }
        self.check_open()?;
        self.closed = true;
        // SAFETY: our endpoint; a local call that only queues the release.
        let r = unsafe { sys::OTSndOrderlyDisconnect(self.ep()) };
        Poll::Ready(if r == 0 { Ok(()) } else { Err(Error::from_os(r)) })
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let block = self.block;
        // SAFETY: main thread. After OTCloseProvider the notifier is not
        // called again, so the block can be unlinked and freed.
        unsafe {
            let ep = (*block).ep;
            if !ep.is_null() {
                sys::OTCloseProvider(ep);
            }
            ENDPOINTS.with(|e| {
                let mut link: *mut *mut Notify = &mut e.head;
                while !(*link).is_null() {
                    if *link == block as *mut Notify {
                        *link = (*block).notify.next;
                        break;
                    }
                    link = addr_of_mut!((**link).next);
                }
            });
            core::ptr::drop_in_place(addr_of_mut!((*block).notify.waker));
            sys::DisposePtr(block as sys::Ptr);
        }
    }
}
