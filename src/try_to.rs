/// Fallible conversion of `self` into a byte buffer, the writing counterpart of `TryFrom<&[u8]>`
pub trait TryTo {
    type Error;

    /// Writes `self` into `buf`, returning the number of bytes written
    fn try_to(&self, buf: &mut [u8]) -> Result<usize, Self::Error>;
}
