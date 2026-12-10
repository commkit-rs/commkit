use crate::{ByteTransfer, Message};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferTooSmall {
    pub capacity: usize,
    pub required: usize,
}

/// Reusable message storage. Implementations keep len <= capacity and expose
/// at least capacity bytes through storage_mut. A failed set_len preserves len.
pub trait MessageBuffer: Message {
    fn capacity(&self) -> usize;
    fn storage_mut(&mut self) -> &mut [u8];
    fn set_len(&mut self, len: usize) -> Result<(), BufferTooSmall>;
    fn clear(&mut self) {
        self.set_len(0).expect("zero fits every message buffer");
    }
    /// A rejected replacement leaves the existing message untouched.
    fn replace(&mut self, bytes: &[u8]) -> Result<(), BufferTooSmall> {
        if bytes.len() > self.capacity() {
            return Err(BufferTooSmall {
                capacity: self.capacity(),
                required: bytes.len(),
            });
        }
        self.storage_mut()[..bytes.len()].copy_from_slice(bytes);
        self.set_len(bytes.len())
    }
}
impl<T: MessageBuffer + ?Sized> MessageBuffer for &mut T {
    fn capacity(&self) -> usize {
        (**self).capacity()
    }
    fn storage_mut(&mut self) -> &mut [u8] {
        (**self).storage_mut()
    }
    fn set_len(&mut self, len: usize) -> Result<(), BufferTooSmall> {
        (**self).set_len(len)
    }
}

/// Fixed-capacity storage, suitable for static TX/RX messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bytes<const N: usize> {
    data: [u8; N],
    len: usize,
}
impl<const N: usize> Bytes<N> {
    pub const fn empty() -> Self {
        Self {
            data: [0; N],
            len: 0,
        }
    }
    pub fn new(bytes: &[u8]) -> Result<Self, BufferTooSmall> {
        let mut result = Self::empty();
        result.replace(bytes)?;
        Ok(result)
    }
}
impl<const N: usize> Default for Bytes<N> {
    fn default() -> Self {
        Self::empty()
    }
}
impl<const N: usize> ByteTransfer for Bytes<N> {
    fn as_bytes(&self) -> &[u8] {
        &self.data[..self.len]
    }
}
impl<const N: usize> Message for Bytes<N> {}
impl<const N: usize> MessageBuffer for Bytes<N> {
    fn capacity(&self) -> usize {
        N
    }
    fn storage_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }
    fn set_len(&mut self, len: usize) -> Result<(), BufferTooSmall> {
        if len > N {
            return Err(BufferTooSmall {
                capacity: N,
                required: len,
            });
        }
        self.len = len;
        Ok(())
    }
}
