//! The contract every instrument voice in this crate meets.

/// A mono offline instrument voice rendering a validated phrase.
///
/// Built once (all allocation happens there), then [`Voice::fill`] is called
/// with blocks until it returns 0. Every written sample is finite and
/// `|x| < 1` (R-0054 AC8).
pub trait Voice {
    /// Fills the next `min(out.len(), remaining)` frames of `out` and returns
    /// how many were written; 0 once the phrase and its ring-out tail are done.
    fn fill(&mut self, out: &mut [f32]) -> usize;
    /// Total frames: the last note's end plus a 0.35 s ring-out tail, at the voice's sample rate.
    fn total_frames(&self) -> u64;
}
