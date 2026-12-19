//! TCP, asynchronously, over the Mac's own stacks: Open Transport where the
//! system has it, else MacTCP's `.IPP` driver. The stack is chosen once, at
//! the first call; the program never names it. With neither, calls fail
//! with `NetworkDown`.
//!
//! This is not `std::net`: with std, `std::net` stays the blocking
//! networking API (the framework's rule), and these async types stand beside
//! it, with no conversion either way.
//!
//! | Stack | How | Dropped in flight |
//! |---|---|---|
//! | Open Transport | synchronous nonblocking endpoint + notifier (readiness) | nothing is in flight between two polls |
//! | MacTCP | `PBControlAsync` with MacTCP's completion routine | a read stays with the stream (the next read gets its data); a stream dropped releases itself (`TCPRelease`), which ends its calls |

pub(crate) mod mactcp;
pub(crate) mod ot;

use core::task::{Context, Poll};

pub use core::net::{Ipv4Addr, SocketAddrV4};

use super::cell::MainCell;
use super::io::{Error, ErrorKind, Result};

/// The stack in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stack {
    OpenTransport,
    MacTcp,
}

struct Choice {
    decided: bool,
    stack: Option<Stack>,
    /// Open Transport was opened here (closed at exit, without std).
    ot_open: bool,
    ot_tried: bool,
    /// MacTCP's driver reference number, 0 when not open.
    ipp: i16,
    ipp_tried: bool,
}

static CHOICE: MainCell<Choice> =
    MainCell::new(Choice { decided: false, stack: None, ot_open: false, ot_tried: false, ipp: 0, ipp_tried: false });

fn open_ot() -> bool {
    let (tried, open) = CHOICE.with(|c| (c.ot_tried, c.ot_open));
    if tried {
        return open;
    }
    CHOICE.with(|c| c.ot_tried = true);
    let ok = ot::init();
    CHOICE.with(|c| c.ot_open = ok);
    ok
}

pub(crate) fn ipp() -> Option<i16> {
    let (tried, ipp) = CHOICE.with(|c| (c.ipp_tried, c.ipp));
    if tried {
        return if ipp != 0 { Some(ipp) } else { None };
    }
    let r = mactcp::open_driver();
    CHOICE.with(|c| {
        c.ipp_tried = true;
        c.ipp = r.unwrap_or(0);
    });
    r
}

/// The stack this program uses (chosen at the first call: Open Transport,
/// else MacTCP), `None` without TCP/IP.
pub fn stack() -> Option<Stack> {
    super::init();
    hook();
    let decided = CHOICE.with(|c| c.decided.then_some(c.stack));
    if let Some(s) = decided {
        return s;
    }
    let s = if open_ot() {
        Some(Stack::OpenTransport)
    } else if ipp().is_some() {
        Some(Stack::MacTcp)
    } else {
        None
    };
    CHOICE.with(|c| {
        c.decided = true;
        c.stack = s;
    });
    s
}

/// Whether the Mac has TCP/IP (Open Transport or MacTCP).
pub fn available() -> bool {
    stack().is_some()
}

/// Makes the next connections use `stack` (tests of both stacks on one
/// Mac); `None`: choose again. Gives whether that stack is there.
#[doc(hidden)]
pub fn __use_stack(stack: Option<Stack>) -> bool {
    super::init();
    hook();
    let ok = match stack {
        Some(Stack::OpenTransport) => open_ot(),
        Some(Stack::MacTcp) => ipp().is_some(),
        None => true,
    };
    CHOICE.with(|c| {
        c.decided = stack.is_some() && ok;
        c.stack = if ok { stack } else { None };
    });
    ok
}

/// What [`TcpStream::connect`] takes: a `SocketAddrV4`, `(Ipv4Addr, port)`,
/// or `"a.b.c.d:port"`.
pub trait ToSocketAddr {
    fn to_socket_addr(&self) -> Result<SocketAddrV4>;
}

impl ToSocketAddr for SocketAddrV4 {
    fn to_socket_addr(&self) -> Result<SocketAddrV4> {
        Ok(*self)
    }
}

impl ToSocketAddr for (Ipv4Addr, u16) {
    fn to_socket_addr(&self) -> Result<SocketAddrV4> {
        Ok(SocketAddrV4::new(self.0, self.1))
    }
}

impl ToSocketAddr for &str {
    fn to_socket_addr(&self) -> Result<SocketAddrV4> {
        let (host, port) = self.rsplit_once(':').ok_or(Error::new(ErrorKind::InvalidInput))?;
        let ip = parse_ipv4(host).ok_or(Error::new(ErrorKind::InvalidInput))?;
        let port = parse_u16(port).ok_or(Error::new(ErrorKind::InvalidInput))?;
        Ok(SocketAddrV4::new(ip, port))
    }
}

fn parse_u16(s: &str) -> Option<u16> {
    if s.is_empty() || s.len() > 5 {
        return None;
    }
    let mut v: u32 = 0;
    for b in s.bytes() {
        if !b.is_ascii_digit() {
            return None;
        }
        v = v * 10 + (b - b'0') as u32;
    }
    u16::try_from(v).ok()
}

/// A dotted quad (no names: they need a resolver; not yet).
fn parse_ipv4(s: &str) -> Option<Ipv4Addr> {
    let mut parts = [0u8; 4];
    let mut n = 0;
    for p in s.split('.') {
        if n == 4 || p.is_empty() || p.len() > 3 {
            return None;
        }
        let v = parse_u16(p)?;
        parts[n] = u8::try_from(v).ok()?;
        n += 1;
    }
    if n == 4 {
        Some(Ipv4Addr::new(parts[0], parts[1], parts[2], parts[3]))
    } else {
        None
    }
}

/// The address of `host`: a dotted quad only, for now (looking a name up
/// needs a resolver the emulators can reach; not built yet: `Unsupported`).
pub async fn lookup_host(host: &str) -> Result<Ipv4Addr> {
    parse_ipv4(host).ok_or(Error::new(ErrorKind::Unsupported))
}

enum Inner {
    Ot(ot::Stream),
    Tcp(mactcp::Stream),
}

/// A TCP connection. Not `Send`: main thread only. Dropping it ends the
/// connection at once (Open Transport: the endpoint is closed; MacTCP: the
/// stream released); [`TcpStream::shutdown`] first for an orderly end.
pub struct TcpStream {
    inner: Inner,
    peer: SocketAddrV4,
}

impl TcpStream {
    /// Connects to `addr`. Without a time limit of its own beyond the
    /// stack's (wrap it in a timeout; dropping the future gives up cleanly).
    pub async fn connect(addr: impl ToSocketAddr) -> Result<TcpStream> {
        let peer = addr.to_socket_addr()?;
        let inner = match stack() {
            Some(Stack::OpenTransport) => Inner::Ot(ot::Stream::connect(peer).await?),
            Some(Stack::MacTcp) => {
                let ipp = ipp().ok_or(Error::new(ErrorKind::NetworkDown))?;
                Inner::Tcp(mactcp::Stream::connect(ipp, peer).await?)
            }
            None => return Err(Error::new(ErrorKind::NetworkDown)),
        };
        Ok(TcpStream { inner, peer })
    }

    /// Receives up to `buf.len()` bytes: the count, 0 once the other side
    /// has closed.
    pub async fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        core::future::poll_fn(|cx| self.poll_read(cx, buf)).await
    }

    /// Sends some of `data`: the count.
    pub async fn write(&mut self, data: &[u8]) -> Result<usize> {
        // Dropped while its send is in flight: that send is never taken for
        // a later write of the same length from the same buffer.
        struct Abandon<'a>(&'a mut TcpStream);
        impl Drop for Abandon<'_> {
            fn drop(&mut self) {
                if let Inner::Tcp(s) = &mut self.0.inner {
                    s.abandon_write();
                }
            }
        }
        let g = Abandon(self);
        core::future::poll_fn(|cx| g.0.poll_write(cx, data)).await
    }

    /// Sends all of `data`.
    pub async fn write_all(&mut self, mut data: &[u8]) -> Result<()> {
        while !data.is_empty() {
            let n = self.write(data).await?;
            data = &data[n..];
        }
        Ok(())
    }

    /// Says that nothing more will be sent (an orderly close of the sending
    /// half); reads go on until the other side closes.
    pub async fn shutdown(&mut self) -> Result<()> {
        core::future::poll_fn(|cx| self.poll_close(cx)).await
    }

    pub fn poll_read(&mut self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
        match &mut self.inner {
            Inner::Ot(s) => s.poll_read(cx, buf),
            Inner::Tcp(s) => s.poll_read(cx, buf),
        }
    }

    pub fn poll_write(&mut self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        match &mut self.inner {
            Inner::Ot(s) => s.poll_write(cx, data),
            Inner::Tcp(s) => s.poll_write(cx, data),
        }
    }

    /// Waits until what was written has been handed over (MacTCP: the send
    /// in flight has completed; Open Transport: at once).
    pub fn poll_flush(&mut self, cx: &mut Context<'_>) -> Poll<Result<()>> {
        match &mut self.inner {
            Inner::Ot(_) => Poll::Ready(Ok(())),
            Inner::Tcp(s) => s.poll_flush(cx),
        }
    }

    pub fn poll_close(&mut self, cx: &mut Context<'_>) -> Poll<Result<()>> {
        match &mut self.inner {
            Inner::Ot(s) => s.poll_close(cx),
            Inner::Tcp(s) => s.poll_close(cx),
        }
    }

    /// The address connected to.
    pub fn peer_addr(&self) -> SocketAddrV4 {
        self.peer
    }

    /// Which stack carries this connection.
    pub fn stack(&self) -> Stack {
        match self.inner {
            Inner::Ot(_) => Stack::OpenTransport,
            Inner::Tcp(_) => Stack::MacTcp,
        }
    }

    /// True while a receive is in flight on the stream (MacTCP; Open
    /// Transport never has one). For tests.
    #[doc(hidden)]
    pub fn __read_in_flight(&self) -> bool {
        match &self.inner {
            Inner::Ot(_) => false,
            Inner::Tcp(s) => s.read_in_flight(),
        }
    }
}

/// Wakes the futures waiting on Open Transport endpoints that had events.
/// Puts this module's parts of the reactor in place (see `aio::Hooks`).
fn hook() {
    super::HOOKS.with(|h| {
        h.net_turn = Some(turn_endpoints);
        h.net_waiting = Some(waiting);
        h.net_shutdown = Some(shutdown_streams);
    });
}

pub(crate) fn turn_endpoints() {
    ot::turn();
}

/// Futures waiting on Open Transport endpoints.
pub(crate) fn waiting() -> u32 {
    ot::waiting()
}

/// At exit: MacTCP streams released, Open Transport endpoints closed (and
/// Open Transport itself, when this layer opened it, without std).
pub(crate) fn shutdown_streams() {
    mactcp::shutdown();
    ot::shutdown();
    let close = CHOICE.with(|c| core::mem::replace(&mut c.ot_open, false));
    if close {
        ot::close();
    }
}
