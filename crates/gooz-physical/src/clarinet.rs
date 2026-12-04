//! The clarinet (SPEC-0054 §Clarinet).
//!
//! A cylindrical bore closed at the reed and open at the bell: one delay line
//! of length `L = P/2 − τ_H`. The open bell reflects with inversion, so a wave
//! needs two round trips to come back with its sign, the period is `2L`, and
//! only odd harmonics are reinforced. At the mouthpiece the reed table
//! `R(Δp) = clamp(0.7 − 0.3·Δp, −1, 1)` closes the reed as the pressure
//! difference grows; below a threshold mouth pressure the loop gain is under
//! one and the note will not speak. After J. O. Smith, ICMC 1986;
//! cross-checked with STK `Clarinet` (Cook & Scavone).

use crate::delay::FracDelay;
use crate::error::{Field, PhysicalError};
use crate::filters::OnePole;
use crate::output::soft_clip;
use crate::phrase::{self, Note, Performer, Vibrato};
use crate::voice::Voice;

/// The clarinet's accepted pitch range `(lowest, highest)` in Hz: D3 to G6, sounding.
pub const CLARINET_RANGE: (f64, f64) = (146.8, 1568.0);

/// How the clarinet is blown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClarinetParams {
    /// Mouth pressure at dynamics 0 and 1, `0 ≤ lo ≤ hi ≤ 1.5`. The default
    /// `(0.62, 0.85)` sits above the blowing threshold (≈ 0.59 with this reed)
    /// and below the pressure that shuts the reed (≈ 1.1, where it chokes).
    pub pressure_range: (f64, f64),
    /// Breath noise as a fraction of the pressure, `[0, 1]`.
    pub noise: f64,
    /// Vibrato.
    pub vibrato: Vibrato,
}

impl ClarinetParams {
    /// Defaults: pressure 0.62–0.85, breath noise 0.02, vibrato 5 Hz ±6 cents after 0.4 s.
    pub fn new() -> ClarinetParams {
        ClarinetParams {
            pressure_range: (0.62, 0.85),
            noise: 0.02,
            vibrato: Vibrato {
                rate_hz: 5.0,
                depth_cents: 6.0,
                onset_secs: 0.4,
            },
        }
    }
}

impl Default for ClarinetParams {
    fn default() -> ClarinetParams {
        ClarinetParams::new()
    }
}

/// A clarinet voice playing one phrase.
///
/// ```
/// use gooz_physical::{Clarinet, ClarinetParams, Note, Pitch, Ratio, Voice};
///
/// let fifth = Pitch::Ratio { ratio: Ratio::new(3, 2).unwrap(), root_hz: 196.0 };
/// let mut clarinet = Clarinet::new(&[Note::new(fifth, 0.0, 0.5)], &ClarinetParams::new(), 48_000)?;
/// let mut block = vec![0.0f32; clarinet.total_frames() as usize];
/// assert_eq!(clarinet.fill(&mut block) as u64, clarinet.total_frames());
/// # Ok::<(), gooz_physical::PhysicalError>(())
/// ```
#[derive(Debug, Clone)]
pub struct Clarinet {
    perf: Performer,
    bore: FracDelay,
    loss: OnePole,
    pressure: (f64, f64),
    noise: f64,
    rng: u64,
    onsets: u64,
    breath: f64,
    dc_x: f64,
    dc_y: f64,
    last: f64,
    sr: f64,
}

impl Clarinet {
    /// Validates the phrase and parameters at `sample_rate` and builds the voice.
    ///
    /// # Errors
    ///
    /// The first failing check, in SPEC-0054's order: sample rate, empty
    /// phrase, non-finite note fields, non-finite parameters, ratio
    /// resolution, pitch range ([`CLARINET_RANGE`]), timing, overlap, phrase
    /// length, dynamics, glide, then parameter ranges.
    pub fn new(
        phrase: &[Note],
        params: &ClarinetParams,
        sample_rate: u32,
    ) -> Result<Clarinet, PhysicalError> {
        phrase::check_sample_rate(sample_rate)?;
        phrase::check_notes_finite(phrase)?;
        let mut fields = vec![
            (params.pressure_range.0, Field::PressureRange),
            (params.pressure_range.1, Field::PressureRange),
            (params.noise, Field::Noise),
        ];
        fields.extend(phrase::vibrato_fields(&params.vibrato));
        phrase::check_params_finite(&fields)?;
        let segs = phrase::segments(phrase, CLARINET_RANGE, sample_rate)?;
        let (pl, ph) = params.pressure_range;
        if !(0.0 <= pl && pl <= ph && ph <= 1.5) {
            return Err(PhysicalError::ParamOutOfRange(Field::PressureRange));
        }
        if !(0.0..=1.0).contains(&params.noise) {
            return Err(PhysicalError::ParamOutOfRange(Field::Noise));
        }
        phrase::check_vibrato(&params.vibrato)?;

        let sr = f64::from(sample_rate);
        let max_len =
            sr / CLARINET_RANGE.0 * 0.5 * (params.vibrato.depth_cents / 1200.0).exp2() + 8.0;
        Ok(Clarinet {
            perf: Performer::new(segs, params.vibrato, sample_rate),
            bore: FracDelay::new(max_len),
            loss: OnePole::new(BORE_LOSS_POLE, 0.95),
            pressure: params.pressure_range,
            noise: params.noise,
            rng: SEED,
            onsets: 0,
            breath: 0.0,
            dc_x: 0.0,
            dc_y: 0.0,
            last: 0.0,
            sr,
        })
    }

    /// One sample of the waveguide (SPEC-0054 §Clarinet).
    fn tick(&mut self) -> f64 {
        let c = self.perf.next();
        if c.onset {
            self.onsets += 1;
            self.rng = SEED ^ self.onsets.wrapping_mul(0x2545_F491_4F6C_DD1D);
        }
        self.bore.set_delay(
            0.5 * self.sr / c.hz
                - self
                    .loss
                    .phase_delay(std::f64::consts::TAU * c.hz / self.sr),
        );
        let d = c.dynamics;
        let base = c.effort * (self.pressure.0 + (self.pressure.1 - self.pressure.0) * d);
        // Breath noise, low-passed (turbulence in the mouth is mostly low and mid).
        let w = self.white();
        self.breath += BREATH_K * (w - self.breath);
        let p_mouth = base * (1.0 + self.noise * self.breath);
        let bore_out = self.bore.out();
        let p_bell = -self.loss.process(bore_out);
        let dp = p_bell - p_mouth;
        let reed = (0.7 - 0.3 * dp).clamp(-1.0, 1.0);
        self.bore.push(p_mouth + dp * reed);
        // Radiation from the open bell: a gentle high-pass (it also removes the bore's DC).
        let y = bore_out - RADIATION * self.last;
        self.last = bore_out;
        // DC blocker (J. O. Smith, *Introduction to Digital Filters*): the bore holds a
        // steady pressure that the gentle radiation filter only partly removes.
        let out = y - self.dc_x + DC_POLE * self.dc_y;
        self.dc_x = y;
        self.dc_y = out;
        GAIN * out
    }

    /// Deterministic white noise in `[−1, 1)`: xorshift64* (Vigna 2016).
    fn white(&mut self) -> f64 {
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

/// Pole of the bore's one-pole loss: walls and bell let the upper partials
/// escape, so each round trip damps them more than the fundamental. Measured:
/// the clarinet stays within ±2 cents across its range with the phase-delay
/// compensation (the near-square oscillation tolerates this dispersion; the
/// bowed string does not, see `LinearPhase3`).
const BORE_LOSS_POLE: f64 = 0.5;
/// Bell radiation `y = x − 0.9·x[n−1]`: a gentle high-pass.
const RADIATION: f64 = 0.9;
/// Pole of the DC blocker after the radiation filter (cut-off ≈ 38 Hz at 48 kHz).
const DC_POLE: f64 = 0.995;

/// One-pole coefficient of the breath-noise low-pass (≈ 1.5 kHz at 48 kHz).
const BREATH_K: f64 = 0.18;

/// Output gain so a dynamics-1 note peaks near 0.5.
const GAIN: f64 = 3.3;

/// Fixed seed for the breath noise (determinism, R8), mixed with the note count at each onset.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

impl Voice for Clarinet {
    fn fill(&mut self, out: &mut [f32]) -> usize {
        let frames = out
            .len()
            .min(usize::try_from(self.perf.remaining()).unwrap_or(usize::MAX));
        for y in out.iter_mut().take(frames) {
            *y = soft_clip(self.tick()) as f32;
        }
        frames
    }

    fn total_frames(&self) -> u64 {
        self.perf.total_frames()
    }
}
