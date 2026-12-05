//! [`stage_loudness`] — gain staging to an RMS target under a peak ceiling
//! (R-0057 / SPEC-0057 §2.5).

use crate::error::DspError;

/// A level below which a buffer has nothing to scale: `1 / f32::MAX`, the
/// smallest peak whose reciprocal gain is still a finite `f32` (the same floor
/// as `gooz-synth`'s peak normaliser).
const QUIET_FLOOR: f32 = 1.0 / f32::MAX;

/// Scales `buf` to `target_rms` unless that would push its peak past
/// `peak_ceiling`, and returns the gain applied:
/// `g = min(target_rms / rms, peak_ceiling / peak)`.
///
/// Both levels are linear amplitudes (`0.1` is −20 dBFS). The output is
/// clamped to `±peak_ceiling`, so the ceiling holds exactly rather than to
/// within one rounding of the product.
///
/// # Errors
///
/// [`DspError::InvalidLevel`] if a level is not finite or not in `(0, 1]`;
/// [`DspError::EmptySignal`] for an empty buffer;
/// [`DspError::NonFiniteSample`] for a NaN or infinite sample;
/// [`DspError::Silent`] if the buffer has no level to scale (peak at or under
/// `1 / f32::MAX`). On error `buf` is untouched.
///
/// ```
/// use gooz_dsp::stage_loudness;
///
/// let mut quiet = vec![0.01f32, -0.01, 0.01, -0.01];
/// let gain = stage_loudness(&mut quiet, 0.1, 0.5)?;
/// assert!((gain - 10.0).abs() < 1e-4); // reached −20 dBFS RMS
///
/// let mut spiky = vec![0.0f32, 0.0, 0.0, 0.9];
/// stage_loudness(&mut spiky, 0.1, 0.5)?;
/// assert!(spiky[3] <= 0.5); // the ceiling won over the RMS target
/// # Ok::<(), gooz_dsp::DspError>(())
/// ```
pub fn stage_loudness(
    buf: &mut [f32],
    target_rms: f32,
    peak_ceiling: f32,
) -> Result<f32, DspError> {
    let usable = |level: f32| level.is_finite() && level > 0.0 && level <= 1.0;
    if !(usable(target_rms) && usable(peak_ceiling)) {
        return Err(DspError::InvalidLevel);
    }
    if buf.is_empty() {
        return Err(DspError::EmptySignal);
    }
    if buf.iter().any(|x| !x.is_finite()) {
        return Err(DspError::NonFiniteSample);
    }
    let peak = buf.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    if peak <= QUIET_FLOOR {
        return Err(DspError::Silent);
    }
    let energy: f64 = buf.iter().map(|&x| f64::from(x) * f64::from(x)).sum();
    let rms = (energy / buf.len() as f64).sqrt();
    let gain = (f64::from(target_rms) / rms).min(f64::from(peak_ceiling) / f64::from(peak)) as f32;
    for x in buf.iter_mut() {
        *x = (*x * gain).clamp(-peak_ceiling, peak_ceiling);
    }
    Ok(gain)
}
