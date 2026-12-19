//! MacTCP: the `.IPP` driver's control calls made with `PBControlAsync` and
//! MacTCP's completion routine (a C function with the parameter block as
//! its one stack argument).
//!
//! The stream keeps its receive operation: a read future dropped before its
//! data came leaves the `TCPRcv` in flight on the stream, and the next read
//! takes its data, so nothing is lost. Dropping the stream releases it
//! (`TCPRelease`, which ends every call still in flight on it) before its
//! buffer is freed; the reactor frees the calls' blocks after their
//! completions. Live streams are on a list that [`shutdown`] releases at exit
//! (a stream left open keeps receiving into memory that is no longer the
//! program's).

use core::future::poll_fn;
use core::mem::size_of;
use core::ptr::null_mut;
use core::task::{Context, Poll};

use super::super::cell::MainCell;
use super::super::io::ErrorKind;
use super::super::coop;
use super::super::io::{Error, Result};
use super::super::op::{Convention, Kind, OpBox};
use super::SocketAddrV4;
use crate::sys;

const TCP_CREATE: i16 = 30;
const TCP_ACTIVE_OPEN: i16 = 32;
const TCP_SEND: i16 = 34;
const TCP_RCV: i16 = 37;
const TCP_CLOSE: i16 = 38;
const TCP_RELEASE: i16 = 42;
const CONNECTION_CLOSING: i16 = -23005;
const CONNECTION_TERMINATED: i16 = -23012;
const CONNECTION_DOESNT_EXIST: i16 = -23008;
const OPEN_FAILED: i16 = -23015;
const TIMEOUT_VALID: u8 = 0xC0;
const TIMEOUT_ABORT: u8 = 1;
/// The stream's own receive buffer (MacTCP wants at least 4 KB).
const STREAM_BUFFER: usize = 8192;
/// One receive's buffer.
const RX_CHUNK: usize = 1024;
/// The largest send of one call.
const TX_CHUNK: usize = 8192;
/// The open's time limit (seconds): a refused or unanswered connect ends.
const OPEN_TIMEOUT: u8 = 30;

/// Opens `.IPP` (it stays open; a program does not close it).
pub(crate) fn open_driver() -> Option<i16> {
    let mut refnum: i16 = 0;
    // SAFETY: OpenDriver with a Pascal string and a valid place for the result.
    let err = unsafe { sys::OpenDriver(b"\x04.IPP".as_ptr() as sys::ConstStringPtr, &mut refnum) };
    if err == 0 {
        Some(refnum)
    } else {
        None
    }
}

/// A live stream, in a block of its own so that the list can point at it
/// however the `Stream` value moves.
#[repr(C)]
struct Node {
    next: *mut Node,
    refnum: i16,
    stream: sys::StreamPtr,
}

struct Live {
    head: *mut Node,
}

static LIVE: MainCell<Live> = MainCell::new(Live { head: null_mut() });

/// A synchronous `TCPRelease` (main thread): ends the connection and every
/// call in flight on the stream (their completion routines run).
fn release_sync(refnum: i16, stream: sys::StreamPtr) {
    // SAFETY: a parameter block on this stack for a synchronous call on a
    // stream this module created.
    unsafe {
        let mut pb: sys::TCPiopb = core::mem::zeroed();
        pb.ioCRefNum = refnum;
        pb.csCode = TCP_RELEASE;
        pb.tcpStream = stream;
        sys::PBControlSync(&mut pb as *mut sys::TCPiopb as sys::ParmBlkPtr);
    }
}

/// At exit: releases every live stream (their buffers stay: the streams'
/// own drops, if they ever run, find the node emptied).
pub(crate) fn shutdown() {
    loop {
        let found = LIVE.with(|l| {
            let mut n = l.head;
            // SAFETY: main thread; live nodes.
            unsafe {
                while !n.is_null() {
                    if !(*n).stream.is_null() {
                        let s = ((*n).refnum, (*n).stream);
                        (*n).stream = null_mut();
                        return Some(s);
                    }
                    n = (*n).next;
                }
            }
            None
        });
        match found {
            Some((refnum, stream)) => release_sync(refnum, stream),
            None => break,
        }
    }
}

fn track(refnum: i16, stream: sys::StreamPtr) -> *mut Node {
    // SAFETY: NewPtr gives a nonrelocatable block or null.
    let node = unsafe { sys::NewPtr(size_of::<Node>() as sys::Size) } as *mut Node;
    if node.is_null() {
        return node;
    }
    LIVE.with(|l| {
        // SAFETY: our new block, written whole, then linked.
        unsafe { node.write(Node { next: l.head, refnum, stream }) };
        l.head = node;
    });
    node
}

/// Takes the node off the list and frees it; gives whether the stream was
/// still to be released (not done by `shutdown`).
fn untrack(node: *mut Node) -> bool {
    if node.is_null() {
        return true;
    }
    let live = LIVE.with(|l| {
        // SAFETY: main thread; `node` is on the list.
        unsafe {
            let mut link: *mut *mut Node = &mut l.head;
            while !(*link).is_null() {
                if *link == node {
                    *link = (*node).next;
                    break;
                }
                link = &mut (**link).next;
            }
            !(*node).stream.is_null()
        }
    });
    // SAFETY: off the list: nothing refers to it.
    unsafe { sys::DisposePtr(node as sys::Ptr) };
    live
}

pub(crate) struct Stream {
    refnum: i16,
    stream: sys::StreamPtr,
    buffer: *mut u8,
    node: *mut Node,
    /// The receive in flight, or ended with data not yet all given out.
    rx: Option<OpBox>,
    /// Bytes of the last receive not yet given out: (from, to).
    rx_left: (usize, usize),
    /// The send in flight: its op and length (kept so a dropped write's
    /// call is waited for before the next).
    tx: Option<(OpBox, usize, usize)>,
    /// The `TCPCreate` while it is in flight (it names `buffer`).
    create: Option<OpBox>,
    closed: bool,
}

/// Makes a control call on `op` and waits for it; gives `ioResult`.
async fn control(op: &mut OpBox, refnum: i16, stream: sys::StreamPtr, code: i16) -> i16 {
    // SAFETY: the operation's own block, not in flight.
    unsafe {
        let pb = op.tcp();
        (*pb).ioCRefNum = refnum;
        (*pb).csCode = code;
        (*pb).tcpStream = stream;
        // Everything the call refers to is in the operation's block or the
        // stream's buffer, which is freed only after the stream is released
        // (which ends every call on it).
        op.start(Convention::CStack, |pb| sys::PBControlAsync(pb as sys::ParmBlkPtr));
    }
    poll_fn(|cx| op.poll_done(cx)).await
}

impl Stream {
    /// `TCPCreate`, then `TCPActiveOpen`.
    pub(crate) async fn connect(refnum: i16, addr: SocketAddrV4) -> Result<Stream> {
        crate::main_thread::assert_main("aio::net::TcpStream::connect");
        // SAFETY: NewPtr: a nonrelocatable block, or null.
        let buffer = unsafe { sys::NewPtr(STREAM_BUFFER as sys::Size) } as *mut u8;
        if buffer.is_null() {
            return Err(Error::out_of_memory());
        }
        let mut s = Stream {
            refnum,
            stream: null_mut(),
            buffer,
            node: null_mut(),
            rx: None,
            rx_left: (0, 0),
            tx: None,
            create: None,
            closed: false,
        };
        let mut op = OpBox::new(Kind::Device, 0)?;
        // SAFETY: the operation's own block.
        unsafe {
            (*op.tcp()).csParam.create = sys::TCPCreatePB {
                rcvBuff: buffer as sys::Ptr,
                rcvBuffLen: STREAM_BUFFER as u32,
                notifyProc: core::mem::zeroed(),
                userDataPtr: null_mut(),
            };
        }
        // The create names the stream's buffer, so the stream keeps the call
        // while it is in flight (its drop waits for it).
        s.create = Some(op);
        let r = {
            let op = s.create.as_mut().unwrap();
            control(op, refnum, null_mut(), TCP_CREATE).await
        };
        let mut op = s.create.take().unwrap();
        Error::check(r)?;
        // SAFETY: the call has ended.
        s.stream = unsafe { (*op.tcp()).tcpStream };
        s.node = track(refnum, s.stream);
        op.clear_pb();
        // SAFETY: the operation's own block, its call ended.
        unsafe {
            let mut open: sys::TCPOpenPB = core::mem::zeroed();
            open.ulpTimeoutValue = OPEN_TIMEOUT;
            open.ulpTimeoutAction = TIMEOUT_ABORT;
            open.validityFlags = TIMEOUT_VALID;
            open.remoteHost = addr.ip().to_bits();
            open.remotePort = addr.port();
            (*op.tcp()).csParam.open = open;
        }
        // Dropped here: `op` (in flight) becomes an orphan and `s`'s drop
        // releases the stream, which ends the open.
        match control(&mut op, refnum, s.stream, TCP_ACTIVE_OPEN).await {
            0 => Ok(s),
            // The other side answered the SYN with a reset (a closed port):
            // MacTCP ends the open with connectionTerminated.
            e @ (CONNECTION_TERMINATED | OPEN_FAILED) => Err(Error::from_kind_os(ErrorKind::ConnectionRefused, e as i32)),
            e => Err(Error::from_os(e as i32)),
        }
    }

    fn take_left(&mut self, buf: &mut [u8]) -> usize {
        let (from, to) = self.rx_left;
        let Some(op) = self.rx.as_mut() else { return 0 };
        let m = (to - from).min(buf.len());
        buf[..m].copy_from_slice(&op.buf()[from..from + m]);
        self.rx_left = (from + m, to);
        if from + m == to {
            self.rx = None;
            self.rx_left = (0, 0);
        }
        m
    }

    pub(crate) fn poll_read(&mut self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }
        if self.rx_left.0 < self.rx_left.1 {
            // The tick limit, as for Open Transport's reads (a byte-at-a-time
            // reader served from what a receive left must still yield).
            if !coop::consume_cheap() {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
            return Poll::Ready(Ok(self.take_left(buf)));
        }
        if self.rx.is_none() {
            let mut op = match OpBox::new(Kind::Device, RX_CHUNK) {
                Ok(op) => op,
                Err(e) => return Poll::Ready(Err(e)),
            };
            let rbuf = op.buf_ptr();
            // SAFETY: the operation's own block; rcvBuff is its own buffer.
            unsafe {
                let pb = op.tcp();
                (*pb).ioCRefNum = self.refnum;
                (*pb).csCode = TCP_RCV;
                (*pb).tcpStream = self.stream;
                let mut receive: sys::TCPReceivePB = core::mem::zeroed();
                receive.commandTimeoutValue = 0;
                receive.rcvBuff = rbuf as sys::Ptr;
                receive.rcvBuffLen = RX_CHUNK as u16;
                (*pb).csParam.receive = receive;
                op.start(Convention::CStack, |pb| sys::PBControlAsync(pb as sys::ParmBlkPtr));
            }
            let inline = op.was_inline();
            self.rx = Some(op);
            if inline && !coop::consume() {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
        }
        let r = match self.rx.as_mut().unwrap().poll_done(cx) {
            Poll::Pending => return Poll::Pending,
            Poll::Ready(r) => r,
        };
        match r {
            0 => {
                let op = self.rx.as_mut().unwrap();
                // SAFETY: the call has ended.
                let n = (unsafe { (*op.tcp()).csParam.receive.rcvBuffLen } as usize).min(RX_CHUNK);
                self.rx_left = (0, n);
                Poll::Ready(Ok(self.take_left(buf)))
            }
            CONNECTION_CLOSING => {
                self.rx = None;
                Poll::Ready(Ok(0))
            }
            // After our close, once the other side has closed too, MacTCP
            // drops the connection: the end of the stream.
            CONNECTION_DOESNT_EXIST if self.closed => {
                self.rx = None;
                Poll::Ready(Ok(0))
            }
            e => {
                self.rx = None;
                Poll::Ready(Err(Error::from_os(e as i32)))
            }
        }
    }

    pub(crate) fn read_in_flight(&self) -> bool {
        self.rx.as_ref().is_some_and(|op| op.in_flight())
    }

    /// The send in flight (not a close) matches no later write.
    pub(crate) fn abandon_write(&mut self) {
        if let Some((_, l, a)) = &mut self.tx {
            if *l != 0 {
                *a = usize::MAX;
            }
        }
    }

    pub(crate) fn poll_write(&mut self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        let len = data.len().min(TX_CHUNK);
        if len == 0 {
            return Poll::Ready(Ok(0));
        }
        if let Some((op, l, p)) = &mut self.tx {
            // The same send re-polled: the same bytes (a send in flight is
            // only read, so they can be compared), and no future dropped it.
            if *l != len || *p == usize::MAX || !op.buf_starts_with(&data[..len]) {
                // A send of a dropped future (or other bytes): let it end
                // first; the stream then carries both, in order.
                if op.poll_done(cx).is_pending() {
                    return Poll::Pending;
                }
                self.tx = None;
            }
        }
        if self.tx.is_none() {
            let wds_at = (len + 3) & !3;
            let mut op = match OpBox::new(Kind::Device, wds_at + 2 * size_of::<sys::wdsEntry>()) {
                Ok(op) => op,
                Err(e) => return Poll::Ready(Err(e)),
            };
            op.buf()[..len].copy_from_slice(&data[..len]);
            let base = op.buf_ptr();
            // SAFETY: the data and its list are in the operation's own buffer.
            unsafe {
                let wds = base.add(wds_at) as *mut sys::wdsEntry;
                wds.write_unaligned(sys::wdsEntry { length: len as u16, ptr: base as sys::Ptr });
                wds.add(1).write_unaligned(sys::wdsEntry { length: 0, ptr: null_mut() });
                let pb = op.tcp();
                (*pb).ioCRefNum = self.refnum;
                (*pb).csCode = TCP_SEND;
                (*pb).tcpStream = self.stream;
                let mut send: sys::TCPSendPB = core::mem::zeroed();
                send.ulpTimeoutValue = 60;
                send.ulpTimeoutAction = TIMEOUT_ABORT;
                send.validityFlags = TIMEOUT_VALID;
                send.pushFlag = 1;
                send.wdsPtr = wds as sys::Ptr;
                (*pb).csParam.send = send;
                op.start(Convention::CStack, |pb| sys::PBControlAsync(pb as sys::ParmBlkPtr));
            }
            let inline = op.was_inline();
            self.tx = Some((op, len, data.as_ptr() as usize));
            if inline && !coop::consume() {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
        }
        let r = match self.tx.as_mut().unwrap().0.poll_done(cx) {
            Poll::Pending => return Poll::Pending,
            Poll::Ready(r) => r,
        };
        self.tx = None;
        Poll::Ready(if r == 0 { Ok(len) } else { Err(Error::from_os(r as i32)) })
    }

    pub(crate) fn poll_flush(&mut self, cx: &mut Context<'_>) -> Poll<Result<()>> {
        if matches!(self.tx, Some((_, 0, _))) {
            // A close in flight: `poll_close` takes its result.
            return self.poll_close(cx);
        }
        if let Some((op, _, _)) = &mut self.tx {
            let r = match op.poll_done(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(r) => r,
            };
            self.tx = None;
            return Poll::Ready(Error::check(r));
        }
        Poll::Ready(Ok(()))
    }

    /// `TCPClose`: an orderly end of sending.
    pub(crate) fn poll_close(&mut self, cx: &mut Context<'_>) -> Poll<Result<()>> {
        if self.closed {
            return Poll::Ready(Ok(()));
        }
        // A close already in flight (length 0 marks it) is waited for below;
        // only a send is flushed first.
        let closing = matches!(self.tx, Some((_, 0, _)));
        if !closing {
            match self.poll_flush(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
                Poll::Ready(Ok(())) => {}
            }
        }
        if self.tx.is_none() {
            let mut op = match OpBox::new(Kind::Device, 0) {
                Ok(op) => op,
                Err(e) => return Poll::Ready(Err(e)),
            };
            // SAFETY: the operation's own block.
            unsafe {
                let pb = op.tcp();
                (*pb).ioCRefNum = self.refnum;
                (*pb).csCode = TCP_CLOSE;
                (*pb).tcpStream = self.stream;
                let mut close: sys::TCPClosePB = core::mem::zeroed();
                close.ulpTimeoutValue = 30;
                close.ulpTimeoutAction = TIMEOUT_ABORT;
                close.validityFlags = TIMEOUT_VALID;
                (*pb).csParam.close = close;
                op.start(Convention::CStack, |pb| sys::PBControlAsync(pb as sys::ParmBlkPtr));
            }
            // Kept as the stream's "send in flight" (length 0 marks it).
            self.tx = Some((op, 0, 0));
        }
        let r = match self.tx.as_mut().unwrap().0.poll_done(cx) {
            Poll::Pending => return Poll::Pending,
            Poll::Ready(r) => r,
        };
        self.tx = None;
        self.closed = true;
        Poll::Ready(match r {
            0 | CONNECTION_CLOSING | CONNECTION_TERMINATED | CONNECTION_DOESNT_EXIST => Ok(()),
            e => Err(Error::from_os(e as i32)),
        })
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        if let Some(mut op) = self.create.take() {
            // Dropped while TCPCreate runs (a local call that ends at once):
            // wait for it, so the stream it made can be released and its
            // buffer is no longer named by a call in flight.
            // SAFETY: TickCount and SystemTask are plain main-thread calls.
            let start = unsafe { sys::TickCount() };
            while op.check_done().is_none() {
                if unsafe { sys::TickCount() }.wrapping_sub(start) > 600 {
                    // Never seen. Leak the buffer rather than free memory a
                    // call may still name; the op becomes an orphan.
                    self.buffer = null_mut();
                    return;
                }
                unsafe { sys::SystemTask() };
            }
            // SAFETY: the call has ended (refused: tcpStream is null).
            let made = unsafe { (*op.tcp()).tcpStream };
            if !made.is_null() && self.stream.is_null() {
                release_sync(self.refnum, made);
            }
        }
        if !self.stream.is_null() && untrack(self.node) {
            // Ends the connection and every call in flight on the stream.
            release_sync(self.refnum, self.stream);
        }
        // Their calls are ended now (or end soon): freed, or orphans.
        self.rx = None;
        self.tx = None;
        if !self.buffer.is_null() {
            // SAFETY: the stream is released (or never made), so MacTCP no
            // longer writes into its buffer.
            unsafe { sys::DisposePtr(self.buffer as sys::Ptr) };
        }
    }
}

