use crate::{ByteTransfer, Instant, Packet};

pub trait Message: ByteTransfer {}
impl<T: Message + ?Sized> Message for &mut T {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TxToken(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingPacket<P> {
    pub token: TxToken,
    pub packet: P,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxStatus<E> {
    Idle,
    Pending,
    Complete(Instant),
    Failed(E),
}

/// Message framing/segmentation with explicit physical packet completion.
pub trait Transport {
    type Packet: Packet;
    type Error;
    type State;
    fn packet_rx(&mut self, packet: Self::Packet, now: Instant) -> Result<(), Self::Error>;
    /// Preparation is repeatable until the token is completed or failed.
    fn packet_tx(&mut self, now: Instant) -> Option<PendingPacket<Self::Packet>>;
    fn packet_tx_done(&mut self, token: TxToken, now: Instant) -> Result<(), Self::Error>;
    fn packet_tx_failed(&mut self, token: TxToken, error: Self::Error) -> Result<(), Self::Error>;
    fn write(&mut self, payload: &[u8]) -> Result<(), Self::Error>;
    fn tx_capacity(&self) -> usize;
    fn tx_status(&self) -> TxStatus<Self::Error>;
    fn received(&self) -> Option<&[u8]>;
    fn release_received(&mut self);
    fn take_error(&mut self) -> Option<Self::Error>;
    fn poll(&mut self, now: Instant) -> Self::State;
    fn next_deadline(&self) -> Option<Instant>;
}
