use crate::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Received<M> {
    pub metadata: M,
    pub len: usize,
}

/// Complete-message I/O, independent of framing and physical links.
pub trait MessageChannel {
    type RxMetadata;
    type TxMetadata;
    type Error;

    fn link_control(&mut self) -> Option<&mut dyn crate::LinkControl> {
        None
    }

    fn poll_receive(
        &mut self,
        buffer: &mut [u8],
    ) -> Result<Option<Received<Self::RxMetadata>>, Self::Error>;
    fn send(&mut self, metadata: &Self::TxMetadata, payload: &[u8]) -> Result<(), Self::Error>;
    /// Physical completion of the most recently accepted message, if complete.
    fn poll_transmit(&mut self, now: Instant) -> Result<Option<Instant>, Self::Error>;
}
