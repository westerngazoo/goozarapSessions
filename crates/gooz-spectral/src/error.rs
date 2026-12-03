//! The spectral crate's typed error.

use std::fmt;

use gooz_ratio::RatioError;

/// Which parameter of a render was non-finite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Param {
    /// The carrier frequency (or the ratio carrier's root).
    Carrier,
    /// A beat frequency (fixed, or either end of a glide).
    Beat,
    /// The duration in seconds.
    Duration,
    /// The fade length in seconds.
    Fade,
    /// The linear output level.
    Level,
}

/// Every fallible construction in this crate reports one of these; nothing
/// is clamped silently and nothing panics (R-0044 AC8). Payloads carry the
/// offending value so a caller can say what was wrong.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpectralError {
    /// The sample rate was 0 or above [`crate::MAX_SAMPLE_RATE`].
    InvalidSampleRate(u32),
    /// A parameter was NaN or infinite.
    NonFinite(Param),
    /// Resolving a ratio carrier failed (e.g. a non-positive root).
    Ratio(RatioError),
    /// The resolved carrier lies outside the accepted range, in Hz.
    CarrierOutOfRange(f64),
    /// A beat frequency lies outside the accepted range, in Hz.
    BeatOutOfRange(f64),
    /// The highest tone, in Hz, is at or above the Nyquist frequency.
    AboveNyquist(f64),
    /// The duration, in seconds, is not within the accepted range.
    DurationOutOfRange(f64),
    /// The fade, in seconds, is too short or longer than half the duration.
    FadeOutOfRange(f64),
    /// The linear level is not within `(0, 1]`.
    LevelOutOfRange(f32),
}

impl fmt::Display for SpectralError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpectralError::InvalidSampleRate(sr) => {
                write!(f, "sample rate {sr} Hz is outside 1..=192000")
            }
            SpectralError::NonFinite(p) => write!(f, "{p:?} must be a finite number"),
            SpectralError::Ratio(e) => write!(f, "ratio carrier: {e}"),
            SpectralError::CarrierOutOfRange(hz) => {
                write!(f, "carrier {hz} Hz is outside 20–1000 Hz")
            }
            SpectralError::BeatOutOfRange(hz) => write!(f, "beat {hz} Hz is outside 0.5–40 Hz"),
            SpectralError::AboveNyquist(hz) => {
                write!(f, "tone at {hz} Hz is at or above the Nyquist frequency")
            }
            SpectralError::DurationOutOfRange(s) => {
                write!(f, "duration {s} s is outside (0, 3600]")
            }
            SpectralError::FadeOutOfRange(s) => {
                write!(
                    f,
                    "fade {s} s must be at least 0.01 s and at most half the duration"
                )
            }
            SpectralError::LevelOutOfRange(l) => write!(f, "level {l} is outside (0, 1]"),
        }
    }
}

impl std::error::Error for SpectralError {}
