//! The physical-model crate's typed error (R-0054 AC9).

use std::fmt;

use gooz_ratio::RatioError;

/// Which value was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// A note's pitch (Hz, or a ratio's root).
    Pitch,
    /// A note's start, in seconds.
    Start,
    /// A note's duration, in seconds.
    Duration,
    /// A note's dynamics.
    Dynamics,
    /// A note's glide, in seconds.
    Glide,
    /// Bow position as a fraction of the string from the bridge.
    BowPosition,
    /// Bow velocity range `(at dynamics 0, at dynamics 1)`.
    VelocityRange,
    /// Bow force range `(at dynamics 0, at dynamics 1)`.
    ForceRange,
    /// Breath pressure range `(at dynamics 0, at dynamics 1)`.
    PressureRange,
    /// Breath noise amount.
    Noise,
    /// Vibrato rate, in Hz.
    VibratoRate,
    /// Vibrato depth, in cents.
    VibratoDepth,
    /// Vibrato onset, in seconds.
    VibratoOnset,
    /// A live voice's queue capacity.
    QueueCapacity,
    /// Pluck position as a fraction of the string from the bridge.
    PickPosition,
}

/// Every fallible construction in this crate reports one of these. Nothing is
/// clamped silently and nothing panics. Note indices are positions in the
/// phrase slice the caller passed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PhysicalError {
    /// The sample rate was 0 or above [`crate::MAX_SAMPLE_RATE`].
    InvalidSampleRate(u32),
    /// The phrase had no notes.
    EmptyPhrase,
    /// A value was NaN or infinite; `note` is `None` for an instrument parameter.
    NonFinite {
        /// The note it belongs to, if any.
        note: Option<usize>,
        /// Which value.
        field: Field,
    },
    /// Resolving a ratio pitch failed (e.g. a non-positive root).
    Ratio(RatioError),
    /// A pitch lies outside the instrument's range.
    PitchOutOfRange {
        /// The note.
        note: usize,
        /// The resolved pitch, in Hz.
        hz: f64,
        /// Lowest accepted pitch, in Hz.
        lo: f64,
        /// Highest accepted pitch, in Hz.
        hi: f64,
    },
    /// A note starts before 0 s or lasts 0 s or less.
    BadTiming {
        /// The note.
        note: usize,
    },
    /// A note starts before the previous one ends (the instruments are
    /// monophonic, and notes must be given in time order).
    Overlap {
        /// The note that overlaps its predecessor.
        note: usize,
    },
    /// The phrase ends after [`crate::MAX_PHRASE_SECS`]; the value is its end in seconds.
    TooLong(f64),
    /// A note's dynamics are outside `[0, 1]`.
    DynamicsOutOfRange {
        /// The note.
        note: usize,
        /// The rejected value.
        value: f64,
    },
    /// A note's glide is negative or longer than the note.
    GlideTooLong {
        /// The note.
        note: usize,
    },
    /// An instrument parameter is outside its documented range.
    ParamOutOfRange(Field),
    /// A live note starts before the voice's current time.
    Late {
        /// The note's start, in seconds.
        start_secs: f64,
        /// The voice's current time, in seconds.
        now_secs: f64,
    },
    /// A live voice's note queue is full.
    QueueFull,
    /// A note asks for a glide on an instrument that cannot bend (the harp).
    GlideNotSupported {
        /// The note.
        note: usize,
    },
}

impl fmt::Display for PhysicalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PhysicalError::InvalidSampleRate(sr) => {
                write!(f, "sample rate {sr} Hz is outside 1..=192000")
            }
            PhysicalError::EmptyPhrase => f.write_str("the phrase has no notes"),
            PhysicalError::NonFinite {
                note: Some(i),
                field,
            } => {
                write!(f, "note {i}: {field:?} must be a finite number")
            }
            PhysicalError::NonFinite { note: None, field } => {
                write!(f, "{field:?} must be a finite number")
            }
            PhysicalError::Ratio(e) => write!(f, "ratio pitch: {e}"),
            PhysicalError::PitchOutOfRange { note, hz, lo, hi } => {
                write!(
                    f,
                    "note {note}: {hz} Hz is outside the instrument's {lo}–{hi} Hz"
                )
            }
            PhysicalError::BadTiming { note } => {
                write!(f, "note {note}: start must be ≥ 0 s and duration > 0 s")
            }
            PhysicalError::Overlap { note } => {
                write!(f, "note {note} starts before the previous note ends")
            }
            PhysicalError::TooLong(s) => write!(f, "the phrase ends at {s} s, after 3600 s"),
            PhysicalError::DynamicsOutOfRange { note, value } => {
                write!(f, "note {note}: dynamics {value} is outside [0, 1]")
            }
            PhysicalError::GlideTooLong { note } => {
                write!(
                    f,
                    "note {note}: glide must be ≥ 0 s and no longer than the note"
                )
            }
            PhysicalError::ParamOutOfRange(field) => {
                write!(f, "{field:?} is outside its accepted range")
            }
            PhysicalError::Late {
                start_secs,
                now_secs,
            } => {
                write!(
                    f,
                    "note starts at {start_secs} s, before the voice's {now_secs} s"
                )
            }
            PhysicalError::QueueFull => f.write_str("the voice's note queue is full"),
            PhysicalError::GlideNotSupported { note } => {
                write!(f, "note {note}: this instrument cannot glide")
            }
        }
    }
}

impl std::error::Error for PhysicalError {}
