//! Open Transport: a TCP endpoint in synchronous, nonblocking mode with a
//! notifier. The notifier (deferred-task level) only counts events, sets
//! `PENDING` and wakes the process; the futures make the nonblocking calls
//! on the main thread and wait while they say `kOTNoDataErr` / `kOTFlowErr`.
//! So nothing is in flight between two polls: a dropped future leaves no
//! call behind, and a read fills the caller's own buffer.

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{addr_of_mut, null_mut};
use core::sync::atomic::{AtomicU32, Ordering};
use core::task::{Context, Poll, Waker};

use super::super::cell::MainCell;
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
}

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
    /// `T_ORDREL` received: reads give 0.
    eof: bool,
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
            Ok(Stream { block, eof: false, closed: false })
        }
    }

    /// Tries `attempt`; `None` means "not yet": wait for the next event.
    fn poll_ready<T>(&mut self, cx: &mut Context<'_>, mut attempt: impl FnMut(&mut Self) -> Option<T>) -> Poll<T> {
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
        if self.ep().is_null() {
            Err(Error::new(ErrorKind::NotConnected))
        } else {
            Ok(())
        }
    }

    fn look_error(&self) -> Error {
        // SAFETY: our endpoint.
        unsafe {
            let look = sys::OTLook(self.ep());
            if look == T_DISCONNECT {
                sys::OTRcvDisconnect(self.ep(), null_mut());
                Error::from_os(CONN_REFUSED)
            } else {
                Error::from_os(LOOK)
            }
        }
    }

    pub(crate) async fn connect(addr: SocketAddrV4) -> Result<Stream> {
        let mut s = Self::open()?;
        let mut inet = InetAddress { family: 2, port: addr.port(), host: addr.ip().to_bits(), unused: [0; 8] };
        // SAFETY: a zeroed TCall whose address buffer is `inet`, alive across
        // the call (nonblocking: Open Transport copies it before returning).
        let r = unsafe {
            let mut call: sys::TCall = core::mem::zeroed();
            call.addr = sys::TNetbuf {
                maxlen: size_of::<InetAddress>() as sys::OTByteCount,
                len: size_of::<InetAddress>() as sys::OTByteCount,
                buf: addr_of_mut!(inet) as *mut u8,
            };
            sys::OTConnect(s.ep(), &mut call, null_mut())
        };
        if r == 0 {
            return Ok(s);
        }
        if r == LOOK {
            return Err(s.look_error());
        }
        if r != NO_DATA {
            return Err(Error::from_os(r));
        }
        core::future::poll_fn(|cx| {
            s.poll_ready(cx, |s| {
                if let Err(e) = s.check_open() {
                    return Some(Err(e));
                }
                // SAFETY: our endpoint.
                let look = unsafe { sys::OTLook(s.ep()) };
                if look == T_CONNECT {
                    // SAFETY: as above; no call information wanted.
                    let r = unsafe { sys::OTRcvConnect(s.ep(), null_mut()) };
                    Some(if r == 0 { Ok(()) } else { Err(Error::from_os(r)) })
                } else if look == T_DISCONNECT {
                    Some(Err(s.look_error()))
                } else {
                    None
                }
            })
        })
        .await?;
        Ok(s)
    }

    pub(crate) fn poll_read(&mut self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
        if buf.is_empty() || self.eof {
            return Poll::Ready(Ok(0));
        }
        self.poll_ready(cx, |s| {
            if let Err(e) = s.check_open() {
                return Some(Err(e));
            }
            let mut flags: sys::OTFlags = 0;
            // SAFETY: nonblocking: Open Transport copies into `buf` before
            // returning, at most `buf.len()` bytes.
            let r = unsafe { sys::OTRcv(s.ep(), buf.as_mut_ptr() as *mut c_void, buf.len() as sys::OTByteCount, &mut flags) };
            if r >= 0 {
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
                    // SAFETY: as above.
                    unsafe { sys::OTRcvDisconnect(s.ep(), null_mut()) };
                    Some(Err(Error::from_os(CONN_RESET)))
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
                Some(Err(s.look_error()))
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
