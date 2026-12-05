//! [`StudyError`] — why a study loop could not be rendered.

use std::fmt;

use gooz_dsp::DspError;
use gooz_ratio::{BeatError, RatioError};

/// Every fallible study-loop entry point reports one of these.
///
/// The first three are the caller's input; the last three carry an error from
/// one of goozarap's own constructors, which here only ever see constants
/// (validated by the acceptance tests) — they exist so that no path needs an
/// `unwrap` (R4), and are not expected in practice.
///
/// ```
/// use gooz_synth::{StudyError, study_loop};
///
/// assert_eq!(study_loop(f32::NAN, 1, 8, 22_050), Err(StudyError::InvalidEnergy));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyError {
    /// The energy was NaN, infinite, or outside `[0, 1]`.
    InvalidEnergy,
    /// The bar count was zero or more than [`MAX_BARS`](crate::MAX_BARS).
    InvalidBars,
    /// The sample rate was outside
    /// [`MIN_SAMPLE_RATE`](crate::MIN_SAMPLE_RATE)..=[`MAX_SAMPLE_RATE`](crate::MAX_SAMPLE_RATE).
    InvalidSampleRate,
    /// A ratio constant was rejected (not expected).
    Ratio(RatioError),
    /// A rhythm constant was rejected (not expected).
    Beat(BeatError),
    /// A filter or staging constant was rejected (not expected).
    Dsp(DspError),
}

impl fmt::Display for StudyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StudyError::InvalidEnergy => f.write_str("energy must be a number in [0, 1]"),
            StudyError::InvalidBars => write!(
                f,
                "a study loop needs between 1 and {} bars",
                crate::MAX_BARS
            ),
            StudyError::InvalidSampleRate => write!(
                f,
                "the sample rate must lie in {}..={} Hz",
                crate::MIN_SAMPLE_RATE,
                crate::MAX_SAMPLE_RATE
            ),
            StudyError::Ratio(e) => write!(f, "study loop ratio: {e}"),
            StudyError::Beat(e) => write!(f, "study loop rhythm: {e}"),
            StudyError::Dsp(e) => write!(f, "study loop signal chain: {e}"),
        }
    }
}

impl std::error::Error for StudyError {}

impl From<RatioError> for StudyError {
    fn from(e: RatioError) -> StudyError {
        StudyError::Ratio(e)
    }
}

impl From<BeatError> for StudyError {
    fn from(e: BeatError) -> StudyError {
        StudyError::Beat(e)
    }
}

impl From<DspError> for StudyError {
    fn from(e: DspError) -> StudyError {
        StudyError::Dsp(e)
    }
}
