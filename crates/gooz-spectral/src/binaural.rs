//! Binaural beats: one sine per ear, `f` left and `f + Δ(t)` right (R-0044).
//!
//! For frame `n` of `N` at sample rate `sr`:
//!
//! ```text
//! Δ(n) = Δ₁ + (Δ₂ − Δ₁) · n / (N − 1)
//! φ_L ← φ_L + f / sr            (mod 1)
//! φ_R ← φ_R + (f + Δ(n)) / sr   (mod 1)
//! g(n) = sin²(π/2 · min(1, n / (T·sr), (N−1−n) / (T·sr)))
//! L[n] = A · g(n) · sin(2π φ_L)
//! R[n] = A · g(n) · sin(2π φ_R)
//! ```
//!
//! Phases accumulate (they are never recomputed from `t`), so a glide is
//! phase-continuous (R7). Prior art: Dove (1839), Oster, "Auditory Beats in
//! the Brain" (1973); half-Hann fades, Blackman & Tukey (1958).

use gooz_ratio::Ratio;

use crate::error::SpectralError;

/// Lowest accepted carrier, in Hz.
pub const MIN_CARRIER_HZ: f64 = 20.0;
/// Highest accepted carrier, in Hz: above ~1 kHz binaural beats are barely perceived.
pub const MAX_CARRIER_HZ: f64 = 1000.0;
/// Lowest accepted beat, in Hz.
pub const MIN_BEAT_HZ: f64 = 0.5;
/// Highest accepted beat, in Hz: above ~30–40 Hz the tones stop fusing into a beat.
pub const MAX_BEAT_HZ: f64 = 40.0;
/// Longest accepted render, in seconds (60 minutes).
pub const MAX_DURATION_SECS: f64 = 3600.0;
/// Shortest accepted fade, in seconds; a zero fade would leave a non-zero last sample.
pub const MIN_FADE_SECS: f64 = 0.01;
/// Default fade in and out, in seconds.
pub const DEFAULT_FADE_SECS: f64 = 5.0;
/// Default linear peak level: −12 dBFS, i.e. `10^(−12/20)`.
pub const DEFAULT_LEVEL: f32 = 0.251_188_64;
/// Highest accepted sample rate, in Hz (mirrors `gooz-dsp`, SPEC-0038).
pub const MAX_SAMPLE_RATE: u32 = 192_000;

/// The carrier — the left ear's frequency.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Carrier {
    /// A frequency in Hz.
    Hz(f64),
    /// A ratio over a root, resolved with [`Ratio::to_hz`] (`3:2 × 220 Hz` = 330 Hz).
    Ratio {
        /// The ratio above the root.
        ratio: Ratio,
        /// The root frequency in Hz.
        root_hz: f64,
    },
}

/// The beat — how far above the carrier the right ear sits, in Hz.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Beat {
    /// A constant beat.
    Fixed(f64),
    /// A beat that moves linearly from `from` to `to` over the whole render.
    Glide {
        /// The beat at the first frame, in Hz.
        from: f64,
        /// The beat at the last frame, in Hz.
        to: f64,
    },
}

/// Everything a binaural render needs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BinauralParams {
    /// The left ear's frequency.
    pub carrier: Carrier,
    /// The right ear's offset above the carrier.
    pub beat: Beat,
    /// Length of the render, in seconds.
    pub duration_secs: f64,
    /// Fade in and fade out, in seconds each.
    pub fade_secs: f64,
    /// Linear peak level in `(0, 1]`.
    pub level: f32,
}

impl BinauralParams {
    /// Carrier, beat and duration with [`DEFAULT_FADE_SECS`] and [`DEFAULT_LEVEL`].
    ///
    /// Builds the value only; [`Binaural::new`] validates it.
    pub fn new(carrier: Carrier, beat: Beat, duration_secs: f64) -> BinauralParams {
        BinauralParams {
            carrier,
            beat,
            duration_secs,
            fade_secs: DEFAULT_FADE_SECS,
            level: DEFAULT_LEVEL,
        }
    }
}

/// A streaming binaural renderer with constant memory.
///
/// Built once, then [`Binaural::fill`] is called with blocks until it
/// returns 0. Nothing allocates after construction.
#[derive(Debug, Clone)]
pub struct Binaural {
    _params: BinauralParams,
    _sample_rate: u32,
}

impl Binaural {
    /// Validates `params` at `sample_rate` and builds the renderer.
    ///
    /// # Errors
    ///
    /// The first failing check, in this order: [`SpectralError::InvalidSampleRate`]
    /// (0 or above [`MAX_SAMPLE_RATE`]); [`SpectralError::NonFinite`];
    /// [`SpectralError::Ratio`]; [`SpectralError::CarrierOutOfRange`];
    /// [`SpectralError::BeatOutOfRange`] (fixed beat or either glide end);
    /// [`SpectralError::AboveNyquist`] (`f + max Δ ≥ sr / 2`);
    /// [`SpectralError::DurationOutOfRange`] (not in `(0, 3600]`);
    /// [`SpectralError::FadeOutOfRange`] (below [`MIN_FADE_SECS`] or above half
    /// the duration); [`SpectralError::LevelOutOfRange`] (not in `(0, 1]`).
    pub fn new(params: &BinauralParams, sample_rate: u32) -> Result<Binaural, SpectralError> {
        // Scaffold (R-0044 step 3): no validation yet, so the red tests fail
        // on their assertions. SPEC-0044 §2 is implemented in step 5.
        Ok(Binaural {
            _params: *params,
            _sample_rate: sample_rate,
        })
    }

    /// Total frames of the render: `round(duration_secs · sample_rate)`.
    pub fn total_frames(&self) -> u64 {
        0
    }

    /// Fills the next `min(left.len(), right.len(), remaining)` frames and
    /// returns how many were written; 0 once the render is complete.
    ///
    /// Never panics: mismatched slice lengths write the shorter length.
    /// Postconditions: every written sample is finite and `|x| ≤ level`;
    /// the first and last frames of the whole render are exactly 0.
    pub fn fill(&mut self, _left: &mut [f32], _right: &mut [f32]) -> usize {
        0
    }
}
