//! The serial ports, asynchronously: `PBReadAsync` / `PBWriteAsync` on the
//! Serial Driver's input and output drivers (`.AIn`/`.AOut` for the modem
//! port, `.BIn`/`.BOut` for the printer port), with the same completion
//! routine as the File Manager's calls.
//!
//! A read takes what the driver has buffered at once; when there is
//! nothing, it asks the driver for one byte asynchronously and waits. A read
//! future dropped while that byte is awaited ends the request with `KillIO`
//! (it completes with `abortErr` and is freed). A write dropped in flight is
//! still sent. Dropping the port (or the program's exit) kills what is in
//! flight and closes the drivers.

use core::future::poll_fn;
use core::task::{Context, Poll};

use super::cell::MainCell;
use super::coop;
use super::io::{Error, Result};
use super::op::{Convention, Kind, OpBox};
use crate::serial::SerialPort;
use crate::sys;

pub use crate::serial::{Config, Parity, Port};

/// The input and output drivers of the open ports, for the exit hook.
static OPEN: MainCell<[(i16, i16); 2]> = MainCell::new([(0, 0); 2]);

/// At exit: `KillIO` on every open port's drivers (their requests complete
/// with `abortErr`).
pub(crate) fn shutdown_ports() {
    let ports = OPEN.with(|o| *o);
    for (input, output) in ports {
        if input != 0 {
            // SAFETY: main thread; drivers this module opened, still open.
            unsafe {
                sys::KillIO(input);
                sys::KillIO(output);
            }
        }
    }
}

const MAX_WRITE: usize = 4096;

/// An open serial port. Not `Send`: main thread only.
pub struct Serial {
    port: SerialPort,
    /// The one-byte read in flight (or done and not yet taken).
    rx: Option<OpBox>,
    /// The write in flight: (op, length, the caller's buffer's address).
    tx: Option<(OpBox, usize, usize)>,
    slot: usize,
}

impl Serial {
    /// Opens the port's drivers and sets speed and format (`SerReset`).
    pub async fn open(port: Port, config: Config) -> Result<Serial> {
        super::init();
        super::HOOKS.with(|h| h.serial_shutdown = Some(shutdown_ports));
        let slot = match port {
            Port::Modem => 0,
            Port::Printer => 1,
        };
        if OPEN.with(|o| o[slot] != (0, 0)) {
            // Open already (by another `Serial`): the two would share one
            // driver, and the first one's drop would close it under the
            // second's calls. `portInUse`.
            return Err(Error::from_os(-97));
        }
        let mut p = SerialPort::open(port).map_err(|e| Error::from_os(e.code() as i32))?;
        p.configure(config).map_err(|e| Error::from_os(e.code() as i32))?;
        let (input, output) = p.ref_nums();
        OPEN.with(|o| o[slot] = (input, output));
        Ok(Serial { port: p, rx: None, tx: None, slot })
    }

    /// The synchronous port underneath (its `available`, `status`,
    /// `set_local_loopback`, ...).
    pub fn port(&mut self) -> &mut SerialPort {
        &mut self.port
    }

    /// Reads what is there, at least one byte (waits for it).
    pub fn poll_read(&mut self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }
        let mut got = 0;
        if let Some(op) = &mut self.rx {
            let r = match op.poll_done(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(r) => r,
            };
            // SAFETY: the call has ended.
            let n = unsafe { (*op.io()).ioParam.ioActCount };
            let byte = op.buf()[0];
            self.rx = None;
            if r != 0 {
                return Poll::Ready(Err(Error::from_os(r as i32)));
            }
            if n == 1 {
                buf[0] = byte;
                got = 1;
            }
        }
        // What the driver has buffered, without waiting.
        match self.port.read(&mut buf[got..]) {
            Ok(n) => got += n,
            Err(e) => return Poll::Ready(Err(Error::from_os(e.code() as i32))),
        }
        if got > 0 {
            return Poll::Ready(Ok(got));
        }
        // Nothing yet: ask for one byte and wait for its completion.
        let mut op = match OpBox::new(Kind::Device, 1) {
            Ok(op) => op,
            Err(e) => return Poll::Ready(Err(e)),
        };
        let b = op.buf_ptr();
        let input = self.port.ref_nums().0;
        // SAFETY: the operation's own block and one-byte buffer.
        unsafe {
            let p = &mut (*op.io()).ioParam;
            p.ioRefNum = input;
            p.ioBuffer = b as sys::Ptr;
            p.ioReqCount = 1;
            op.start(Convention::Register, |pb| sys::PBReadAsync(pb as sys::ParmBlkPtr));
        }
        self.rx = Some(op);
        cx.waker().wake_by_ref();
        Poll::Pending
    }

    /// Reads what has come, at least one byte: waits for the first. Dropped
    /// while it waits, the driver's request is ended with `KillIO`.
    pub async fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        struct KillOnDrop<'a> {
            s: &'a mut Serial,
            armed: bool,
        }
        impl Drop for KillOnDrop<'_> {
            fn drop(&mut self) {
                if self.armed {
                    self.s.kill_read();
                }
            }
        }
        let mut g = KillOnDrop { s: self, armed: true };
        let r = poll_fn(|cx| g.s.poll_read(cx, buf)).await;
        g.armed = false;
        r
    }

    /// Ends a read in flight (`KillIO` on the input driver). A read that has
    /// already got its byte is kept: the next read returns it.
    fn kill_read(&mut self) {
        let Some(op) = &mut self.rx else { return };
        if op.check_done() == Some(0) {
            return;
        }
        if op.in_flight() {
            // SAFETY: main thread; our open input driver. Its pending request
            // completes (abortErr) through our completion routine.
            unsafe { sys::KillIO(self.port.ref_nums().0) };
            // The byte may have come just before the kill.
            if op.check_done() == Some(0) {
                return;
            }
        }
        // Done now (aborted), or an orphan the reactor frees after its
        // completion.
        self.rx = None;
    }

    pub fn poll_write(&mut self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        let len = data.len().min(MAX_WRITE);
        if len == 0 {
            return Poll::Ready(Ok(0));
        }
        if let Some((op, l, a)) = &mut self.tx {
            // The same write re-polled: the same bytes (a write in flight is
            // only read, so they can be compared), and no future dropped it.
            if *l != len || *a == usize::MAX || !op.buf_starts_with(&data[..len]) {
                if op.poll_done(cx).is_pending() {
                    return Poll::Pending;
                }
                self.tx = None;
            }
        }
        if self.tx.is_none() {
            let mut op = match OpBox::new(Kind::Device, len) {
                Ok(op) => op,
                Err(e) => return Poll::Ready(Err(e)),
            };
            op.buf()[..len].copy_from_slice(&data[..len]);
            let b = op.buf_ptr();
            let output = self.port.ref_nums().1;
            // SAFETY: the operation's own block and buffer.
            unsafe {
                let p = &mut (*op.io()).ioParam;
                p.ioRefNum = output;
                p.ioBuffer = b as sys::Ptr;
                p.ioReqCount = len as i32;
                op.start(Convention::Register, |pb| sys::PBWriteAsync(pb as sys::ParmBlkPtr));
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

    /// Writes some of `data`: the count.
    pub async fn write(&mut self, data: &[u8]) -> Result<usize> {
        // Dropped while its write is in flight: that write is never taken
        // for a later one of the same length from the same buffer.
        struct Abandon<'a>(&'a mut Serial);
        impl Drop for Abandon<'_> {
            fn drop(&mut self) {
                if let Some((_, _, a)) = &mut self.0.tx {
                    *a = usize::MAX;
                }
            }
        }
        let g = Abandon(self);
        poll_fn(|cx| g.0.poll_write(cx, data)).await
    }

    /// Writes all of `data`.
    pub async fn write_all(&mut self, mut data: &[u8]) -> Result<()> {
        while !data.is_empty() {
            let n = self.write(data).await?;
            data = &data[n..];
        }
        Ok(())
    }

    /// True while a read request is in flight (for tests).
    #[doc(hidden)]
    pub fn __read_in_flight(&self) -> bool {
        self.rx.as_ref().is_some_and(|op| op.in_flight())
    }
}

impl Drop for Serial {
    fn drop(&mut self) {
        let (input, output) = self.port.ref_nums();
        // SAFETY: main thread; our open drivers. Their pending requests
        // complete (abortErr) through our completion routine.
        unsafe {
            sys::KillIO(input);
            sys::KillIO(output);
        }
        if let Some(op) = &mut self.rx {
            let _ = op.check_done();
        }
        if let Some((op, _, _)) = &mut self.tx {
            let _ = op.check_done();
        }
        // Freed now, or orphans the reactor frees after their completions.
        self.rx = None;
        self.tx = None;
        let slot = self.slot;
        OPEN.with(|o| o[slot] = (0, 0));
        // `port` drops next: KillIO again and CloseDriver.
    }
}
