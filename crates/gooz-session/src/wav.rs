//! Streaming stereo WAV writing, independent of what produces the samples.

use std::path::Path;

use crate::error::SessionError;

/// Writes a 24-bit PCM stereo WAV by pulling blocks from `fill` until it
/// returns 0, and returns the number of frames written.
///
/// `fill(left, right)` writes up to `left.len()` frames into the two
/// equal-length slices and returns how many it wrote. Channel 0 is `left`,
/// channel 1 is `right`. Memory is constant: blocks of 4096 frames.
///
/// The file is written to `<path>.partial` and renamed to `path` only on
/// success, so a failure never leaves a truncated file under `path` and
/// never leaves the `.partial` behind.
///
/// # Errors
///
/// [`SessionError::Export`] when the file cannot be created, written,
/// finalized or renamed, or when `sample_rate` is 0.
pub fn write_stereo_wav<F>(_path: &Path, _sample_rate: u32, _fill: F) -> Result<u64, SessionError>
where
    F: FnMut(&mut [f32], &mut [f32]) -> usize,
{
    // Scaffold (R-0044 step 3): writes nothing, so the red tests fail on
    // their assertions. SPEC-0044 §2 is implemented in step 5.
    Ok(0)
}
