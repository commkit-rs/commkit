//! Non-blocking byte streams. A zero count means no progress this poll.
mod buffered;
mod ring;

pub use buffered::BufferedStream;
pub use ring::Ring;

pub trait ReadStream {
    type Error;

    /// Refresh the readable window without waiting for more bytes.
    fn poll_rx(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Bytes currently buffered. Call poll_rx first on polled devices.
    fn available(&self) -> usize;
    /// Read up to out.len() bytes. Report a partial prefix before a later fault.
    fn read(&mut self, out: &mut [u8]) -> Result<usize, Self::Error>;

    /// The contiguous prefix, which can be shorter than available().
    fn peek(&self) -> &[u8];
    /// Release up to count staged bytes and return the number removed.
    fn consume(&mut self, count: usize) -> usize;
}

pub trait WriteStream {
    type Error;

    /// Current capacity estimate. Only the count returned by write is committed.
    fn writable(&self) -> usize;
    fn write(&mut self, bytes: &[u8]) -> Result<usize, Self::Error>;
    fn drained(&self) -> bool;

    /// Advance queued writes and check completion at the device.
    fn poll_drain(&mut self) -> Result<bool, Self::Error> {
        Ok(self.drained())
    }

    /// Discard bytes still held in software. Already submitted bytes must drain.
    fn discard_tx(&mut self) -> usize {
        0
    }
}

pub trait Stream: ReadStream + WriteStream<Error = <Self as ReadStream>::Error> {}
impl<S: ReadStream + WriteStream<Error = <S as ReadStream>::Error> + ?Sized> Stream for S {}

impl<S: ReadStream + ?Sized> ReadStream for &mut S {
    type Error = S::Error;
    fn poll_rx(&mut self) -> Result<(), Self::Error> {
        (**self).poll_rx()
    }
    fn available(&self) -> usize {
        (**self).available()
    }
    fn read(&mut self, out: &mut [u8]) -> Result<usize, Self::Error> {
        (**self).read(out)
    }
    fn peek(&self) -> &[u8] {
        (**self).peek()
    }
    fn consume(&mut self, count: usize) -> usize {
        (**self).consume(count)
    }
}

impl<S: WriteStream + ?Sized> WriteStream for &mut S {
    type Error = S::Error;
    fn writable(&self) -> usize {
        (**self).writable()
    }
    fn write(&mut self, bytes: &[u8]) -> Result<usize, Self::Error> {
        (**self).write(bytes)
    }
    fn drained(&self) -> bool {
        (**self).drained()
    }
    fn poll_drain(&mut self) -> Result<bool, Self::Error> {
        (**self).poll_drain()
    }
    fn discard_tx(&mut self) -> usize {
        (**self).discard_tx()
    }
}
