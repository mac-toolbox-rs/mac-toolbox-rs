//! I/O: errors, buffers, and the `AsyncRead` / `AsyncWrite` traits with
//! their `...Ext` methods (`read_exact`, `read_to_end`, `read_until`,
//! `write_all`, ...). With std, [`Compat`] gives any of the I/O types
//! futures-io's traits (for crates written against them), and an [`Error`]
//! converts into a `std::io::Error`.

use core::future::{poll_fn, Future};
use core::pin::Pin;
use core::task::{Context, Poll};

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
pub use mac_toolbox_base::aio::io::*;

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
pub use host::*;

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
mod host {
    //! The host's stand-in for mac-toolbox-base's `aio::io` (tests).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ErrorKind {
        NotFound,
        TimedOut,
        UnexpectedEof,
        Interrupted,
        WriteZero,
        Other,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Error {
        kind: ErrorKind,
    }
    impl Error {
        pub const fn new(kind: ErrorKind) -> Self {
            Error { kind }
        }
        pub fn kind(&self) -> ErrorKind {
            self.kind
        }
    }
    #[cfg(feature = "std")]
    impl From<Error> for std::io::Error {
        fn from(e: Error) -> Self {
            std::io::Error::other(std::format!("{:?}", e.kind))
        }
    }
    pub type Result<T> = core::result::Result<T, Error>;
}

/// Reads bytes asynchronously.
///
/// A read the Mac cannot cancel (a File Manager call) stays in flight when
/// the future that polled it is dropped. [`abandon_read`](Self::abandon_read)
/// says so: the futures of [`AsyncReadExt`] call it when they are dropped
/// after `Pending`, and a later read is then a new call, never the old
/// call's result (which may predate a write made since). A caller of
/// `poll_read` itself (futures-io's style, through [`Compat`]) that gives up
/// on a read calls it too; without it a re-poll with the same position,
/// length and buffer takes the call in flight for its own (as it must, to
/// make progress).
pub trait AsyncRead {
    /// Reads up to `buf.len()` bytes: the count, 0 at the end.
    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>>;

    /// The read last polled will not be polled again: the next read is a new
    /// one. Nothing for streams (TCP, serial), where the bytes a read in
    /// flight takes are the next ones anyway and go to the next read.
    fn abandon_read(self: Pin<&mut Self>) {}
}

/// Writes bytes asynchronously. As with [`AsyncRead`], a write in flight
/// when its future is dropped still happens;
/// [`abandon_write`](Self::abandon_write) makes the next write a new call
/// (after the old one), not the old one taken for it.
pub trait AsyncWrite {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>>;
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>>;
    /// Ends the writing half (TCP: an orderly close; files: a flush).
    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>>;

    /// The write last polled will not be polled again (see the trait).
    fn abandon_write(self: Pin<&mut Self>) {}
}

impl<T: AsyncRead + Unpin + ?Sized> AsyncRead for &mut T {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
        Pin::new(&mut **self).poll_read(cx, buf)
    }
    fn abandon_read(mut self: Pin<&mut Self>) {
        Pin::new(&mut **self).abandon_read()
    }
}

impl<T: AsyncWrite + Unpin + ?Sized> AsyncWrite for &mut T {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        Pin::new(&mut **self).poll_write(cx, data)
    }
    fn abandon_write(mut self: Pin<&mut Self>) {
        Pin::new(&mut **self).abandon_write()
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut **self).poll_flush(cx)
    }
    fn poll_close(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut **self).poll_close(cx)
    }
}

/// The future of [`AsyncReadExt::read`]: dropped after `Pending`, it
/// abandons the read ([`AsyncRead::abandon_read`]).
pub struct Read<'a, R: AsyncRead + Unpin + ?Sized> {
    r: &'a mut R,
    buf: &'a mut [u8],
    pending: bool,
}

impl<R: AsyncRead + Unpin + ?Sized> Future for Read<'_, R> {
    type Output = Result<usize>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<usize>> {
        let this = self.get_mut();
        let r = Pin::new(&mut *this.r).poll_read(cx, this.buf);
        this.pending = r.is_pending();
        r
    }
}

impl<R: AsyncRead + Unpin + ?Sized> Drop for Read<'_, R> {
    fn drop(&mut self) {
        if self.pending {
            Pin::new(&mut *self.r).abandon_read();
        }
    }
}

/// The future of [`AsyncWriteExt::write`]: dropped after `Pending`, it
/// abandons the write ([`AsyncWrite::abandon_write`]; the write itself may
/// still happen).
pub struct Write<'a, W: AsyncWrite + Unpin + ?Sized> {
    w: &'a mut W,
    data: &'a [u8],
    pending: bool,
}

impl<W: AsyncWrite + Unpin + ?Sized> Future for Write<'_, W> {
    type Output = Result<usize>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<usize>> {
        let this = self.get_mut();
        let r = Pin::new(&mut *this.w).poll_write(cx, this.data);
        this.pending = r.is_pending();
        r
    }
}

impl<W: AsyncWrite + Unpin + ?Sized> Drop for Write<'_, W> {
    fn drop(&mut self) {
        if self.pending {
            Pin::new(&mut *self.w).abandon_write();
        }
    }
}

/// The `async fn`s over [`AsyncRead`]. Each reads through [`Read`], so a
/// future dropped in flight (a `select`, a `timeout`) abandons its read: a
/// retry after a cancel never returns an older call's bytes.
pub trait AsyncReadExt: AsyncRead + Unpin {
    /// Reads up to `buf.len()` bytes.
    fn read<'a>(&'a mut self, buf: &'a mut [u8]) -> Read<'a, Self> {
        Read { r: self, buf, pending: false }
    }

    /// Reads exactly `buf.len()` bytes (`UnexpectedEof` if the end comes first).
    fn read_exact<'a>(&'a mut self, buf: &'a mut [u8]) -> impl Future<Output = Result<()>> + 'a {
        async move {
            let mut got = 0;
            while got < buf.len() {
                let n = self.read(&mut buf[got..]).await?;
                if n == 0 {
                    return Err(Error::new(ErrorKind::UnexpectedEof));
                }
                got += n;
            }
            Ok(())
        }
    }

    /// Reads to the end, appending to `v`; the count. Reads straight into
    /// `v`'s spare room (512 bytes at a time at least), not through a
    /// buffer in the future.
    #[cfg(feature = "alloc")]
    fn read_to_end<'a>(&'a mut self, v: &'a mut alloc::vec::Vec<u8>) -> impl Future<Output = Result<usize>> + 'a {
        /// Cuts `v` back to what was read, also when the future is dropped
        /// in the read.
        struct Keep<'v>(&'v mut alloc::vec::Vec<u8>, usize);
        impl Drop for Keep<'_> {
            fn drop(&mut self) {
                self.0.truncate(self.1);
            }
        }
        async move {
            let mut total = 0;
            loop {
                let at = v.len();
                v.resize(at + 512.max(v.capacity() - at), 0);
                let mut k = Keep(&mut *v, at);
                let r = self.read(&mut k.0[at..]).await;
                k.1 = at + *r.as_ref().unwrap_or(&0);
                drop(k);
                let n = r?;
                if n == 0 {
                    return Ok(total);
                }
                total += n;
            }
        }
    }

    /// Reads up to and including `byte` (or the end), appending to `v`; the
    /// count. Reads a byte at a time, so nothing past `byte` is taken.
    #[cfg(feature = "alloc")]
    fn read_until<'a>(&'a mut self, byte: u8, v: &'a mut alloc::vec::Vec<u8>) -> impl Future<Output = Result<usize>> + 'a {
        async move {
            let mut total = 0;
            let mut b = [0u8; 1];
            loop {
                let n = self.read(&mut b).await?;
                if n == 0 {
                    return Ok(total);
                }
                v.push(b[0]);
                total += 1;
                if b[0] == byte {
                    return Ok(total);
                }
            }
        }
    }
}

impl<T: AsyncRead + Unpin + ?Sized> AsyncReadExt for T {}

/// The `async fn`s over [`AsyncWrite`].
pub trait AsyncWriteExt: AsyncWrite + Unpin {
    /// Writes up to `data.len()` bytes (through [`Write`]: dropped in
    /// flight, the write is abandoned and the next one is a new call).
    fn write<'a>(&'a mut self, data: &'a [u8]) -> Write<'a, Self> {
        Write { w: self, data, pending: false }
    }

    /// Writes all of `data`.
    fn write_all<'a>(&'a mut self, data: &'a [u8]) -> impl Future<Output = Result<()>> + 'a {
        async move {
            let mut data = data;
            while !data.is_empty() {
                let n = self.write(data).await?;
                if n == 0 {
                    return Err(Error::new(ErrorKind::Other));
                }
                data = &data[n..];
            }
            Ok(())
        }
    }

    fn flush(&mut self) -> impl Future<Output = Result<()>> + '_ {
        poll_fn(move |cx| Pin::new(&mut *self).poll_flush(cx))
    }

    fn close(&mut self) -> impl Future<Output = Result<()>> + '_ {
        poll_fn(move |cx| Pin::new(&mut *self).poll_close(cx))
    }
}

impl<T: AsyncWrite + Unpin + ?Sized> AsyncWriteExt for T {}

// --- Buffered reading --------------------------------------------------------

/// Reads through a buffer of `N` bytes (512 by default; no allocator
/// needed): line protocols read a line with one call of the source per
/// buffer full instead of one per byte (`AsyncReadExt::read_until` reads a
/// byte at a time, so as to take nothing past the delimiter).
pub struct BufReader<R, const N: usize = 512> {
    inner: R,
    buf: [u8; N],
    pos: usize,
    len: usize,
}

impl<R: AsyncRead + Unpin, const N: usize> BufReader<R, N> {
    pub fn new(inner: R) -> Self {
        BufReader { inner, buf: [0; N], pos: 0, len: 0 }
    }

    pub fn get_ref(&self) -> &R {
        &self.inner
    }

    /// The source (reading from it directly skips what is buffered).
    pub fn get_mut(&mut self) -> &mut R {
        &mut self.inner
    }

    /// The source; what was buffered is lost.
    pub fn into_inner(self) -> R {
        self.inner
    }

    /// What is buffered and not yet taken.
    pub fn buffer(&self) -> &[u8] {
        &self.buf[self.pos..self.len]
    }

    /// The buffered bytes, reading more when there are none: empty at the end.
    pub fn poll_fill_buf(&mut self, cx: &mut Context<'_>) -> Poll<Result<&[u8]>> {
        if self.pos >= self.len {
            let n = match Pin::new(&mut self.inner).poll_read(cx, &mut self.buf) {
                Poll::Ready(Ok(n)) => n,
                Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
                Poll::Pending => return Poll::Pending,
            };
            self.pos = 0;
            self.len = n;
        }
        Poll::Ready(Ok(&self.buf[self.pos..self.len]))
    }

    /// Marks `n` buffered bytes taken.
    pub fn consume(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.len);
    }

    /// Fills the buffer when it is empty; dropped after `Pending`, abandons
    /// the source's read (see [`AsyncRead::abandon_read`]).
    fn fill(&mut self) -> Fill<'_, R, N> {
        Fill { b: self, pending: false }
    }

    /// Reads up to and including `byte` (or the end), appending to `v`; the
    /// count (0 at the end).
    #[cfg(feature = "alloc")]
    pub async fn read_until(&mut self, byte: u8, v: &mut alloc::vec::Vec<u8>) -> Result<usize> {
        let mut total = 0;
        loop {
            let (done, used) = {
                self.fill().await?;
                let avail = self.buffer();
                if avail.is_empty() {
                    return Ok(total);
                }
                match avail.iter().position(|b| *b == byte) {
                    Some(i) => {
                        v.extend_from_slice(&avail[..=i]);
                        (true, i + 1)
                    }
                    None => {
                        v.extend_from_slice(avail);
                        (false, avail.len())
                    }
                }
            };
            self.consume(used);
            total += used;
            if done {
                return Ok(total);
            }
        }
    }

    /// Reads a line (up to and including `\n`, or to the end), appending it
    /// to `s` (bytes that are not UTF-8 become U+FFFD); the count of bytes.
    #[cfg(feature = "alloc")]
    pub async fn read_line(&mut self, s: &mut alloc::string::String) -> Result<usize> {
        let mut v = alloc::vec::Vec::new();
        let n = self.read_until(b'\n', &mut v).await?;
        s.push_str(&alloc::string::String::from_utf8_lossy(&v));
        Ok(n)
    }
}

/// [`BufReader::fill`]'s future.
struct Fill<'a, R: AsyncRead + Unpin, const N: usize> {
    b: &'a mut BufReader<R, N>,
    pending: bool,
}

impl<R: AsyncRead + Unpin, const N: usize> Future for Fill<'_, R, N> {
    type Output = Result<()>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        let this = self.get_mut();
        let r = this.b.poll_fill_buf(cx).map(|r| r.map(|_| ()));
        this.pending = r.is_pending();
        r
    }
}

impl<R: AsyncRead + Unpin, const N: usize> Drop for Fill<'_, R, N> {
    fn drop(&mut self) {
        if self.pending {
            Pin::new(&mut self.b.inner).abandon_read();
        }
    }
}

impl<R: AsyncRead + Unpin, const N: usize> AsyncRead for BufReader<R, N> {
    fn abandon_read(self: Pin<&mut Self>) {
        Pin::new(&mut self.get_mut().inner).abandon_read()
    }

    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, out: &mut [u8]) -> Poll<Result<usize>> {
        let this = self.get_mut();
        // A read as large as the buffer with nothing buffered goes straight
        // to the source.
        if this.pos >= this.len && out.len() >= N {
            return Pin::new(&mut this.inner).poll_read(cx, out);
        }
        let n = match this.poll_fill_buf(cx) {
            Poll::Ready(Ok(b)) => {
                let n = b.len().min(out.len());
                out[..n].copy_from_slice(&b[..n]);
                n
            }
            Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
            Poll::Pending => return Poll::Pending,
        };
        this.consume(n);
        Poll::Ready(Ok(n))
    }
}

impl<R: AsyncRead + AsyncWrite + Unpin, const N: usize> AsyncWrite for BufReader<R, N> {
    fn abandon_write(self: Pin<&mut Self>) {
        Pin::new(&mut self.get_mut().inner).abandon_write()
    }
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        Pin::new(&mut self.get_mut().inner).poll_write(cx, data)
    }
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_flush(cx)
    }
    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_close(cx)
    }
}

// --- The Mac's I/O types --------------------------------------------------

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod impls {
    use super::*;
    use mac_toolbox_base::aio::{fs::File, net::TcpStream, serial::Serial};

    impl AsyncRead for File {
        fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
            File::poll_read(self.get_mut(), cx, buf)
        }
        fn abandon_read(self: Pin<&mut Self>) {
            self.get_mut().abandon_call()
        }
    }
    impl AsyncWrite for File {
        fn abandon_write(self: Pin<&mut Self>) {
            self.get_mut().abandon_call()
        }
        fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
            File::poll_write(self.get_mut(), cx, data)
        }
        fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
            File::poll_flush(self.get_mut(), cx)
        }
        fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
            File::poll_flush(self.get_mut(), cx)
        }
    }

    impl AsyncRead for TcpStream {
        fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
            TcpStream::poll_read(self.get_mut(), cx, buf)
        }
    }
    impl AsyncWrite for TcpStream {
        fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
            TcpStream::poll_write(self.get_mut(), cx, data)
        }
        fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
            TcpStream::poll_flush(self.get_mut(), cx)
        }
        fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
            TcpStream::poll_close(self.get_mut(), cx)
        }
    }

    impl AsyncRead for Serial {
        fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
            Serial::poll_read(self.get_mut(), cx, buf)
        }
    }
    impl AsyncWrite for Serial {
        fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
            Serial::poll_write(self.get_mut(), cx, data)
        }
        fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<()>> {
            Poll::Ready(Ok(()))
        }
        fn poll_close(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

}

/// An I/O type with futures-io's `AsyncRead` / `AsyncWrite` (std), for
/// crates written against them.
#[cfg(feature = "std")]
pub struct Compat<T>(pub T);

#[cfg(feature = "std")]
impl<T> Compat<T> {
    pub fn new(inner: T) -> Self {
        Compat(inner)
    }
    pub fn into_inner(self) -> T {
        self.0
    }
    pub fn get_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

#[cfg(feature = "std")]
impl<T: AsyncRead + Unpin> futures_io::AsyncRead for Compat<T> {
    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.get_mut().0).poll_read(cx, buf).map_err(to_std)
    }
}

#[cfg(feature = "std")]
impl<T: AsyncWrite + Unpin> futures_io::AsyncWrite for Compat<T> {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.get_mut().0).poll_write(cx, data).map_err(to_std)
    }
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().0).poll_flush(cx).map_err(to_std)
    }
    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().0).poll_close(cx).map_err(to_std)
    }
}

#[cfg(feature = "std")]
fn to_std(e: Error) -> std::io::Error {
    e.into()
}
