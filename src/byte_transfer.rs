/// Read-only access to a packet or message payload.
pub trait ByteTransfer {
    fn as_bytes(&self) -> &[u8];
    fn len(&self) -> usize {
        self.as_bytes().len()
    }
    fn is_empty(&self) -> bool {
        self.as_bytes().is_empty()
    }
}
impl<T: ByteTransfer + ?Sized> ByteTransfer for &mut T {
    fn as_bytes(&self) -> &[u8] {
        (**self).as_bytes()
    }
}
