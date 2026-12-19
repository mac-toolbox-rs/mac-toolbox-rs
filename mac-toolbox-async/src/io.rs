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
    pub type Result<T> = core::result::Result<T, Error>;
}

/// Reads bytes asynchronously.
pub trait AsyncRead {
    /// Reads up to `buf.len()` bytes: the count, 0 at the end.
    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>>;
}

/// Writes bytes asynchronously.
pub trait AsyncWrite {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>>;
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>>;
    /// Ends the writing half (TCP: an orderly close; files: a flush).
    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>>;
}

impl<T: AsyncRead + Unpin + ?Sized> AsyncRead for &mut T {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<Result<usize>> {
        Pin::new(&mut **self).poll_read(cx, buf)
    }
}

impl<T: AsyncWrite + Unpin + ?Sized> AsyncWrite for &mut T {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        Pin::new(&mut **self).poll_write(cx, data)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut **self).poll_flush(cx)
    }
    fn poll_close(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut **self).poll_close(cx)
    }
}

/// The `async fn`s over [`AsyncRead`].
pub trait AsyncReadExt: AsyncRead + Unpin {
    /// Reads up to `buf.len()` bytes.
    fn read<'a>(&'a mut self, buf: &'a mut [u8]) -> impl Future<Output = Result<usize>> + 'a {
        poll_fn(move |cx| Pin::new(&mut *self).poll_read(cx, buf))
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

    /// Reads to the end, appending to `v`; the count.
    #[cfg(feature = "alloc")]
    fn read_to_end<'a>(&'a mut self, v: &'a mut alloc::vec::Vec<u8>) -> impl Future<Output = Result<usize>> + 'a {
        async move {
            let mut chunk = [0u8; 512];
            let mut total = 0;
            loop {
                let n = self.read(&mut chunk).await?;
                if n == 0 {
                    return Ok(total);
                }
                v.extend_from_slice(&chunk[..n]);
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
    fn write<'a>(&'a mut self, data: &'a [u8]) -> impl Future<Output = Result<usize>> + 'a {
        poll_fn(move |cx| Pin::new(&mut *self).poll_write(cx, data))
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

    /// Reads up to and including `byte` (or the end), appending to `v`; the
    /// count (0 at the end).
    #[cfg(feature = "alloc")]
    pub async fn read_until(&mut self, byte: u8, v: &mut alloc::vec::Vec<u8>) -> Result<usize> {
        let mut total = 0;
        loop {
            let (done, used) = {
                let avail = poll_fn(|cx| match self.poll_fill_buf(cx) {
                    Poll::Ready(Ok(_)) => Poll::Ready(Ok(())),
                    Poll::Ready(Err(e)) => Poll::Ready(Err(e)),
                    Poll::Pending => Poll::Pending,
                })
                .await;
                avail?;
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

impl<R: AsyncRead + Unpin, const N: usize> AsyncRead for BufReader<R, N> {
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
    }
    impl AsyncWrite for File {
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
