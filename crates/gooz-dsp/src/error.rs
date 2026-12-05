//! The analysis crate's typed error.

use std::fmt;

/// Every fallible analysis reports one of these. Fieldless and `Copy`, matching
/// the other crates' error style; the library never panics on these paths.
///
/// ```
/// use gooz_dsp::{analyze, Config, DspError};
///
/// assert_eq!(analyze(&[], 48_000, &Config::default()), Err(DspError::EmptySignal));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DspError {
    /// No samples to analyze.
    EmptySignal,
    /// The sample rate was zero.
    InvalidSampleRate,
    /// The analysis window is longer than the signal.
    WindowTooLarge,
    /// The input contains a NaN or infinite sample.
    NonFiniteSample,
    /// The requested transform would produce an implausibly long output.
    OutputTooLong,
    /// A sample lies outside the `[-1, 1]` range audio is carried in.
    SampleOutOfRange,
    /// The recording holds no sound: nothing rises above the silence floor.
    Silent,
    /// A filter cutoff was not finite, not positive, or at/above Nyquist.
    InvalidCutoff,
    /// A gain or level was not finite, or a target level was not in `(0, 1]`.
    InvalidLevel,
}

impl fmt::Display for DspError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            DspError::EmptySignal => "the signal has no samples",
            DspError::InvalidSampleRate => "the sample rate must be non-zero",
            DspError::WindowTooLarge => "the analysis window is longer than the signal",
            DspError::NonFiniteSample => {
                "the signal contains a non-finite (NaN or infinite) sample"
            }
            DspError::OutputTooLong => "the result would be longer than this crate will produce",
            DspError::SampleOutOfRange => {
                "a sample lies outside the [-1, 1] range audio is carried in"
            }
            DspError::Silent => "the recording is silent: nothing rose above the noise floor",
            DspError::InvalidCutoff => {
                "a filter cutoff must be finite, positive and below the Nyquist frequency"
            }
            DspError::InvalidLevel => {
                "a gain must be finite, and a target level must lie in (0, 1]"
            }
        };
        f.write_str(message)
    }
}

impl std::error::Error for DspError {}
