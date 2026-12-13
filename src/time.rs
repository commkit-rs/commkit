pub type Instant = fugit::MonotonicTimerInstantU64<1_000_000>;
pub type Duration = fugit::MicrosDurationU64;

/// Monotonic time in microseconds.
pub trait Clock {
    fn now(&mut self) -> Instant;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline<I> {
    at: I,
}
impl<I: Copy + PartialOrd> Deadline<I> {
    pub fn after<D>(now: I, duration: D) -> Self
    where
        I: core::ops::Add<D, Output = I>,
    {
        Self { at: now + duration }
    }
    pub fn elapsed(&self, now: I) -> bool {
        now >= self.at
    }
}
