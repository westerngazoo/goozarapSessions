//! Pure Fourier synthesis — sounds built as explicit sums of sinusoids.
//!
//! Bounded responsibility: computing samples from parameters. No device, no
//! file I/O, no allocation after construction; depends only on `gooz-ratio`
//! (ADR-001). The first resident is the binaural-beat renderer ([`Binaural`],
//! R-0044 / SPEC-0044).

mod binaural;
mod error;

pub use binaural::{
    Beat, Binaural, BinauralParams, Carrier, DEFAULT_FADE_SECS, DEFAULT_LEVEL, MAX_BEAT_HZ,
    MAX_CARRIER_HZ, MAX_DURATION_SECS, MAX_SAMPLE_RATE, MIN_BEAT_HZ, MIN_CARRIER_HZ, MIN_FADE_SECS,
};
pub use error::{Param, SpectralError};
pub use gooz_ratio::Ratio;
