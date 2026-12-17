use super::{ReadStream, Stream, WriteStream, ring::Ring};

/// Caller-owned RX and TX rings. An empty slice passes that direction through.
pub struct BufferedStream<'a, S> {
    inner: S,
    rx: Ring<'a>,
    tx: Ring<'a>,
}

impl<'a, S> BufferedStream<'a, S> {
    pub const fn new(inner: S, rx: &'a mut [u8], tx: &'a mut [u8]) -> Self {
        Self {
            inner,
            rx: Ring::new(rx),
            tx: Ring::new(tx),
        }
    }

    pub fn inner(&self) -> &S {
        &self.inner
    }
    pub fn inner_mut(&mut self) -> &mut S {
        &mut self.inner
    }
    pub fn into_inner(self) -> S {
        self.inner
    }
}

impl<S: Stream> BufferedStream<'_, S> {
    pub fn poll(&mut self) -> Result<(), <S as ReadStream>::Error> {
        self.poll_drain()?;
        self.poll_rx()
    }
}

impl<S: ReadStream> ReadStream for BufferedStream<'_, S> {
    type Error = S::Error;

    fn poll_rx(&mut self) -> Result<(), Self::Error> {
        if self.rx.capacity() == 0 {
            return self.inner.poll_rx();
        }
        if self.rx.free() != 0 {
            let count = self.inner.read(self.rx.spare())?;
            self.rx.commit(count);
        }
        Ok(())
    }

    fn available(&self) -> usize {
        if self.rx.capacity() == 0 {
            self.inner.available()
        } else {
            self.rx.len()
        }
    }

    fn read(&mut self, out: &mut [u8]) -> Result<usize, Self::Error> {
        if out.is_empty() {
            return Ok(0);
        }
        if self.rx.capacity() == 0 {
            return self.inner.read(out);
        }
        if self.rx.is_empty() {
            self.poll_rx()?;
        }
        Ok(self.rx.read(out))
    }

    fn peek(&self) -> &[u8] {
        if self.rx.capacity() == 0 {
            self.inner.peek()
        } else {
            self.rx.peek()
        }
    }

    fn consume(&mut self, count: usize) -> usize {
        if self.rx.capacity() == 0 {
            self.inner.consume(count)
        } else {
            self.rx.consume(count)
        }
    }
}

impl<S: WriteStream> WriteStream for BufferedStream<'_, S> {
    type Error = S::Error;

    fn writable(&self) -> usize {
        if self.tx.capacity() == 0 {
            self.inner.writable()
        } else {
            self.tx.free()
        }
    }

    fn write(&mut self, bytes: &[u8]) -> Result<usize, Self::Error> {
        if self.tx.capacity() == 0 {
            self.inner.write(bytes)
        } else {
            Ok(self.tx.write(bytes))
        }
    }

    fn drained(&self) -> bool {
        self.tx.is_empty() && self.inner.drained()
    }

    fn poll_drain(&mut self) -> Result<bool, Self::Error> {
        if !self.tx.is_empty() {
            let sent = self.inner.write(self.tx.peek())?;
            self.tx.consume(sent);
        }
        Ok(self.inner.poll_drain()? && self.tx.is_empty())
    }

    fn discard_tx(&mut self) -> usize {
        self.tx.consume(self.tx.len()) + self.inner.discard_tx()
    }
}
