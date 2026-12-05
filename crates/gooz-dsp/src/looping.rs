//! [`mix_wrapped`] — mixing into a loop so that tails fold back onto its
//! start (R-0057 / SPEC-0057 §2.4).

use crate::error::DspError;

/// Mixes `gain · src` into the loop `dst`, starting at `at` and wrapping:
/// `dst[(at + i) mod N] += gain · src[i]` for every `i`, where `N = dst.len()`.
///
/// A sound that rings past the end of a loop comes back in at its start — as
/// many times as it is longer than the loop — which is what makes a rendered
/// loop seamless: played on repeat, every tail is where it would have been in
/// an endless performance. `at` may be any offset; it is taken modulo `N`.
///
/// # Errors
///
/// [`DspError::EmptySignal`] for an empty `dst` (a loop of no length);
/// [`DspError::InvalidLevel`] for a non-finite `gain`;
/// [`DspError::NonFiniteSample`] for a non-finite sample in `src`. On error
/// `dst` is untouched.
///
/// ```
/// use gooz_dsp::mix_wrapped;
///
/// let mut lp = [0.0f32; 4];
/// mix_wrapped(&mut lp, &[1.0, 2.0, 3.0], 2, 1.0)?;
/// assert_eq!(lp, [3.0, 0.0, 1.0, 2.0]); // the third sample wrapped to the start
/// # Ok::<(), gooz_dsp::DspError>(())
/// ```
pub fn mix_wrapped(dst: &mut [f32], src: &[f32], at: usize, gain: f32) -> Result<(), DspError> {
    if dst.is_empty() {
        return Err(DspError::EmptySignal);
    }
    if !gain.is_finite() {
        return Err(DspError::InvalidLevel);
    }
    if src.iter().any(|x| !x.is_finite()) {
        return Err(DspError::NonFiniteSample);
    }
    let len = dst.len();
    let mut pos = at % len;
    // Contiguous runs: from `pos` to the loop's end, then from 0 again.
    let mut rest = src;
    while !rest.is_empty() {
        let run = rest.len().min(len - pos);
        let (now, later) = rest.split_at(run);
        for (d, s) in dst[pos..pos + run].iter_mut().zip(now) {
            *d += gain * s;
        }
        rest = later;
        pos = 0;
    }
    Ok(())
}
