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

use std::f64::consts::{FRAC_PI_2, TAU};

use gooz_ratio::Ratio;

use crate::error::{Param, SpectralError};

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
///
/// ```
/// use gooz_spectral::{Beat, Binaural, BinauralParams, Carrier};
///
/// // 12 s: the default 5 s fades must fit in half the duration.
/// let params = BinauralParams::new(Carrier::Hz(200.0), Beat::Fixed(6.0), 12.0);
/// let mut render = Binaural::new(&params, 48_000)?;
/// let (mut left, mut right) = (vec![0.0f32; 4096], vec![0.0f32; 4096]);
/// let mut frames = 0;
/// while let n @ 1.. = render.fill(&mut left, &mut right) {
///     frames += n as u64;
/// }
/// assert_eq!(frames, render.total_frames());
///
/// // Out-of-range input is rejected, never clamped.
/// let too_fast = BinauralParams::new(Carrier::Hz(200.0), Beat::Fixed(90.0), 12.0);
/// assert!(Binaural::new(&too_fast, 48_000).is_err());
/// # Ok::<(), gooz_spectral::SpectralError>(())
/// ```
#[derive(Debug, Clone)]
pub struct Binaural {
    /// Carrier `f`, in Hz.
    carrier_hz: f64,
    /// Beat at the first frame, in Hz.
    beat_from: f64,
    /// Beat at the last frame, in Hz.
    beat_to: f64,
    /// Linear peak level `A`.
    level: f64,
    /// Sample rate, in Hz.
    sr: f64,
    /// Fade length `T·sr`, in frames.
    fade_frames: f64,
    /// Total frames `N`.
    total: u64,
    /// Next frame to render, `n`.
    next: u64,
    /// Left phase `φ_L`, in cycles, in `[0, 1)`.
    phase_l: f64,
    /// Right phase `φ_R`, in cycles, in `[0, 1)`.
    phase_r: f64,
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
        if sample_rate == 0 || sample_rate > MAX_SAMPLE_RATE {
            return Err(SpectralError::InvalidSampleRate(sample_rate));
        }
        check_finite(params)?;

        let carrier_hz = match params.carrier {
            Carrier::Hz(hz) => hz,
            Carrier::Ratio { ratio, root_hz } => {
                ratio.to_hz(root_hz).map_err(SpectralError::Ratio)?
            }
        };
        if !(MIN_CARRIER_HZ..=MAX_CARRIER_HZ).contains(&carrier_hz) {
            return Err(SpectralError::CarrierOutOfRange(carrier_hz));
        }

        let (beat_from, beat_to) = match params.beat {
            Beat::Fixed(hz) => (hz, hz),
            Beat::Glide { from, to } => (from, to),
        };
        for beat in [beat_from, beat_to] {
            if !(MIN_BEAT_HZ..=MAX_BEAT_HZ).contains(&beat) {
                return Err(SpectralError::BeatOutOfRange(beat));
            }
        }

        let sr = f64::from(sample_rate);
        let highest = carrier_hz + beat_from.max(beat_to);
        if highest >= sr / 2.0 {
            return Err(SpectralError::AboveNyquist(highest));
        }

        let duration = params.duration_secs;
        if duration <= 0.0 || duration > MAX_DURATION_SECS {
            return Err(SpectralError::DurationOutOfRange(duration));
        }
        let fade = params.fade_secs;
        if fade < MIN_FADE_SECS || fade > duration / 2.0 {
            return Err(SpectralError::FadeOutOfRange(fade));
        }
        if params.level <= 0.0 || params.level > 1.0 {
            return Err(SpectralError::LevelOutOfRange(params.level));
        }

        Ok(Binaural {
            carrier_hz,
            beat_from,
            beat_to,
            level: f64::from(params.level),
            sr,
            fade_frames: fade * sr,
            // Bounded by 3600 s × 192 kHz, far inside u64 and f64's exact range.
            total: (duration * sr).round() as u64,
            next: 0,
            phase_l: 0.0,
            phase_r: 0.0,
        })
    }

    /// Total frames of the render: `round(duration_secs · sample_rate)`.
    pub fn total_frames(&self) -> u64 {
        self.total
    }

    /// Fills the next `min(left.len(), right.len(), remaining)` frames and
    /// returns how many were written; 0 once the render is complete.
    ///
    /// Never panics: mismatched slice lengths write the shorter length.
    /// Postconditions: every written sample is finite and `|x| ≤ level`;
    /// the first and last frames of the whole render are exactly 0.
    pub fn fill(&mut self, left: &mut [f32], right: &mut [f32]) -> usize {
        let remaining = usize::try_from(self.total - self.next).unwrap_or(usize::MAX);
        let frames = left.len().min(right.len()).min(remaining);
        for (l, r) in left.iter_mut().zip(right.iter_mut()).take(frames) {
            let amplitude = self.level * self.envelope(self.next);
            *l = (amplitude * (TAU * self.phase_l).sin()) as f32;
            *r = (amplitude * (TAU * self.phase_r).sin()) as f32;
            let beat = self.beat_at(self.next);
            self.phase_l = wrap(self.phase_l + self.carrier_hz / self.sr);
            self.phase_r = wrap(self.phase_r + (self.carrier_hz + beat) / self.sr);
            self.next += 1;
        }
        frames
    }

    /// `Δ(n) = Δ₁ + (Δ₂ − Δ₁) · n / (N − 1)`; a one-frame render uses `Δ₁`.
    fn beat_at(&self, n: u64) -> f64 {
        let last = self.total.saturating_sub(1).max(1) as f64;
        self.beat_from + (self.beat_to - self.beat_from) * (n as f64 / last)
    }

    /// Half-Hann fades: `g(n) = sin²(π/2 · min(1, n / (T·sr), (N−1−n) / (T·sr)))`.
    fn envelope(&self, n: u64) -> f64 {
        let to_end = self.total.saturating_sub(1).saturating_sub(n) as f64;
        let x = (n as f64 / self.fade_frames)
            .min(to_end / self.fade_frames)
            .min(1.0);
        (FRAC_PI_2 * x).sin().powi(2)
    }
}

/// Rejects the first NaN or infinite parameter, naming it.
fn check_finite(params: &BinauralParams) -> Result<(), SpectralError> {
    let carrier = match params.carrier {
        Carrier::Hz(hz) => hz,
        Carrier::Ratio { root_hz, .. } => root_hz,
    };
    let (from, to) = match params.beat {
        Beat::Fixed(hz) => (hz, hz),
        Beat::Glide { from, to } => (from, to),
    };
    let checks = [
        (carrier.is_finite(), Param::Carrier),
        (from.is_finite() && to.is_finite(), Param::Beat),
        (params.duration_secs.is_finite(), Param::Duration),
        (params.fade_secs.is_finite(), Param::Fade),
        (params.level.is_finite(), Param::Level),
    ];
    match checks.into_iter().find(|(finite, _)| !finite) {
        Some((_, param)) => Err(SpectralError::NonFinite(param)),
        None => Ok(()),
    }
}

/// Wraps a phase in cycles back into `[0, 1)`.
fn wrap(phase: f64) -> f64 {
    phase - phase.floor()
}
