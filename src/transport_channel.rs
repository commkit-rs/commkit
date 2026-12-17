use crate::{Instant, MessageChannel, Received, Transport, TxStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportChannelError<E> {
    /// On receive, the message remains available for retry or explicit discard.
    MessageTooLong,
    Transport(E),
}

/// Temporary view of an externally driven transport. Drop the view to move packets,
/// report hardware completions, and poll the transport clock.
pub struct TransportChannel<'a, T> {
    transport: &'a mut T,
}
impl<'a, T: Transport> TransportChannel<'a, T> {
    pub fn new(transport: &'a mut T) -> Self {
        Self { transport }
    }

    pub fn received_len(&self) -> Option<usize> {
        self.transport.received().map(<[u8]>::len)
    }

    /// Acknowledge oversized messages so a fixed-capacity consumer can keep polling.
    /// Use MessageChannel::poll_receive when retrying with a larger buffer is possible.
    pub fn poll_receive_or_discard(
        &mut self,
        buffer: &mut [u8],
    ) -> Result<Option<Received<()>>, TransportChannelError<T::Error>> {
        let result = self.poll_receive(buffer);
        if matches!(result, Err(TransportChannelError::MessageTooLong)) {
            self.discard_received();
        }
        result
    }

    pub fn discard_received(&mut self) {
        if self.transport.received().is_some() {
            self.transport.release_received();
        }
    }
}
impl<T: Transport> MessageChannel for TransportChannel<'_, T> {
    type RxMetadata = ();
    type TxMetadata = ();
    type Error = TransportChannelError<T::Error>;
    fn poll_receive(&mut self, buffer: &mut [u8]) -> Result<Option<Received<()>>, Self::Error> {
        if let Some(error) = self.transport.take_error() {
            return Err(TransportChannelError::Transport(error));
        }
        let Some(payload) = self.transport.received() else {
            return Ok(None);
        };
        let len = payload.len();
        buffer
            .get_mut(..len)
            .ok_or(TransportChannelError::MessageTooLong)?
            .copy_from_slice(payload);
        self.transport.release_received();
        Ok(Some(Received { metadata: (), len }))
    }
    fn send(&mut self, _: &(), payload: &[u8]) -> Result<(), Self::Error> {
        if payload.len() > self.transport.tx_capacity() {
            return Err(TransportChannelError::MessageTooLong);
        }
        self.transport
            .write(payload)
            .map_err(TransportChannelError::Transport)
    }
    fn poll_transmit(&mut self, _: Instant) -> Result<Option<Instant>, Self::Error> {
        match self.transport.tx_status() {
            TxStatus::Complete(at) => Ok(Some(at)),
            TxStatus::Failed(error) => Err(TransportChannelError::Transport(error)),
            TxStatus::Idle | TxStatus::Pending => Ok(None),
        }
    }
}
