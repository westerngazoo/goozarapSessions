//! The flute (SPEC-0056 §Flute): a jet drive on an open tube.
//!
//! Two delay lines. The **bore** is open at both ends: each end reflects with
//! inversion, so a wave returns with its sign after one round trip, the
//! period is the full round trip, and every harmonic fits (the clarinet,
//! closed at the reed, keeps only the odd ones). The **jet** is the sheet of
//! breath crossing from the lips to the embouchure edge; its transit time
//! sets the phase at which it is deflected by the bore's flow. At the edge the
//! jet splits in or out of the tube, modelled by the cubic `x·(x² − 1)`. The
//! jet travels at about `√p`, so blowing harder shortens its transit and,
//! past a point, the tube jumps to its second mode: overblowing.
//!
//! After P. R. Cook, "A meta-wind-instrument physical model", ICMC 1992 (STK
//! `Flute`, Cook & Scavone), and Fletcher & Rossing, *The Physics of Musical
//! Instruments*, ch. 16.

use crate::delay::FracDelay;
use crate::error::{Field, PhysicalError};
use crate::filters::OnePole;
use crate::output::{Gate, soft_clip};
use crate::phrase::{self, MAX_QUEUE, Note, Performer, Vibrato};
use crate::voice::Voice;

/// The flute's accepted pitch range `(lowest, highest)` in Hz: C4 to C7.
pub const FLUTE_RANGE: (f64, f64) = (261.6, 2093.0);

/// How the flute is blown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FluteParams {
    /// Blowing pressure at dynamics 0 and 1, `0.1 ≤ lo ≤ hi ≤ 3`. Well above
    /// the playing range the jet is fast enough to overblow to the octave.
    pub pressure_range: (f64, f64),
    /// Breath noise as a fraction of the pressure, `[0, 1]`.
    pub noise: f64,
    /// Vibrato.
    pub vibrato: Vibrato,
}

impl FluteParams {
    /// Defaults: pressure 0.6–0.8, breath noise 0.1, vibrato 5 Hz ±10 cents after 0.3 s.
    pub fn new() -> FluteParams {
        FluteParams {
            pressure_range: (0.65, 0.8),
            noise: 0.1,
            vibrato: Vibrato {
                rate_hz: 5.0,
                depth_cents: 10.0,
                onset_secs: 0.3,
            },
        }
    }
}

impl Default for FluteParams {
    fn default() -> FluteParams {
        FluteParams::new()
    }
}

/// A flute voice.
///
/// ```
/// use gooz_physical::{Flute, FluteParams, Note, Pitch, Voice};
///
/// let mut flute = Flute::new(&[Note::new(Pitch::Hz(587.3), 0.0, 0.5)], &FluteParams::new(), 48_000)?;
/// let mut block = vec![0.0f32; flute.total_frames() as usize];
/// assert_eq!(flute.fill(&mut block) as u64, flute.total_frames());
/// assert!(block.iter().all(|x| x.is_finite() && x.abs() < 1.0));
/// # Ok::<(), gooz_physical::PhysicalError>(())
/// ```
#[derive(Debug, Clone)]
pub struct Flute {
    perf: Performer,
    gate: Gate,
    bore: FracDelay,
    jet: FracDelay,
    loss: OnePole,
    pressure: (f64, f64),
    noise: f64,
    rng: u64,
    onsets: u64,
    breath: f64,
    dc_x: f64,
    dc_y: f64,
    out_x: f64,
    sr: f64,
}

impl Flute {
    /// Validates the phrase and parameters at `sample_rate` and builds the voice.
    ///
    /// # Errors
    ///
    /// As [`crate::Clarinet::new`], against [`FLUTE_RANGE`] and the ranges
    /// documented on [`FluteParams`].
    pub fn new(
        phrase: &[Note],
        params: &FluteParams,
        sample_rate: u32,
    ) -> Result<Flute, PhysicalError> {
        phrase::check_sample_rate(sample_rate)?;
        phrase::check_notes_finite(phrase)?;
        check_params_finite(params)?;
        let segs = phrase::segments(phrase, FLUTE_RANGE, sample_rate)?;
        check_param_ranges(params)?;
        let perf = Performer::new(segs, params.vibrato, sample_rate);
        Ok(Flute::build(perf, params, sample_rate))
    }

    /// An empty voice that plays forever; notes arrive with [`Flute::schedule`].
    ///
    /// # Errors
    ///
    /// As [`crate::Clarinet::live`].
    pub fn live(
        params: &FluteParams,
        sample_rate: u32,
        capacity: usize,
    ) -> Result<Flute, PhysicalError> {
        phrase::check_sample_rate(sample_rate)?;
        check_params_finite(params)?;
        check_param_ranges(params)?;
        if !(1..=MAX_QUEUE).contains(&capacity) {
            return Err(PhysicalError::ParamOutOfRange(Field::QueueCapacity));
        }
        let perf = Performer::live(capacity, params.vibrato, sample_rate);
        Ok(Flute::build(perf, params, sample_rate))
    }

    /// Queues one note on a live voice; same contract as
    /// [`crate::BowedString::schedule`].
    ///
    /// # Errors
    ///
    /// As [`crate::BowedString::schedule`], against [`FLUTE_RANGE`].
    pub fn schedule(&mut self, note: &Note) -> Result<(), PhysicalError> {
        phrase::check_notes_finite(std::slice::from_ref(note))?;
        self.perf.schedule(note, FLUTE_RANGE)
    }

    fn build(perf: Performer, params: &FluteParams, sample_rate: u32) -> Flute {
        let sr = f64::from(sample_rate);
        let longest = sr / FLUTE_RANGE.0 * (params.vibrato.depth_cents / 1200.0).exp2();
        Flute {
            perf,
            gate: Gate::default(),
            bore: FracDelay::new(longest + 8.0),
            jet: FracDelay::new(longest * JET_RATIO + 8.0),
            loss: OnePole::new(0.5, BORE_GAIN),
            pressure: params.pressure_range,
            noise: params.noise,
            rng: SEED,
            onsets: 0,
            breath: 0.0,
            dc_x: 0.0,
            dc_y: 0.0,
            out_x: 0.0,
            sr,
        }
    }

    /// One sample of the jet and bore (SPEC-0056 §Flute).
    fn tick(&mut self) -> f64 {
        let c = self.perf.next();
        if c.onset {
            self.onsets += 1;
            self.rng = SEED ^ self.onsets.wrapping_mul(0x2545_F491_4F6C_DD1D);
        }
        let omega = std::f64::consts::TAU * c.hz / self.sr;
        let period = self.sr / c.hz * TUNING;
        // The loss's cut-off follows the pitch, normalised to unity at the
        // fundamental: the fundamental is the strongest mode at every pitch.
        let a = (-std::f64::consts::TAU * LOSS_CUTOFF * c.hz / self.sr).exp();
        self.loss.set(a, 1.0);
        let g = BORE_GAIN / self.loss.unit_gain(omega);
        self.loss.set(a, g);
        self.bore
            .set_delay(period - self.loss.phase_delay(omega) - dc_phase_delay(omega));
        let p = self.pressure.0 + (self.pressure.1 - self.pressure.0) * c.dynamics;
        // Up to the embouchure limit the player keeps the jet at half a period
        // (in tune at every dynamic); past it the transit time falls as 1/p
        // and at twice the limit the tube jumps to the octave.
        self.jet
            .set_delay(period * JET_RATIO * EMBOUCHURE_LIMIT / p.max(EMBOUCHURE_LIMIT));

        let w = self.white();
        self.breath += BREATH_K * (w - self.breath);
        // The jet's flow scales with the blowing pressure.
        let flow = c.effort * p;

        // The open end reflects with inversion; the DC blocker keeps the
        // steady flow out of the loop (as STK does on this path).
        let r = self.loss.process(self.bore.out());
        let b = r - self.dc_x + DC_POLE * self.dc_y;
        self.dc_x = r;
        self.dc_y = b;

        // The bore's flow deflects the jet where it leaves the lips; the
        // deflection reaches the edge one transit later and splits the jet
        // in or out of the tube: `tanh` of the deflection, offset because the
        // jet does not aim exactly at the edge (the offset makes the even
        // partials, and its mean flow into the tube is the step that starts
        // the note). Turbulence adds broadband breath noise that rises much
        // faster than the flow: aeroacoustic noise power grows as U⁶ (Curle
        // 1955); the law here (∝ p⁴ in amplitude) is steeper still, tuned so
        // the breath never masks a soft note's tone (AC6).
        let x = self.jet.out();
        self.jet.push(-JET_REFLECTION * b);
        let edge = flow
            * ((JET_GAIN * x + JET_OFFSET).tanh()
                + self.noise * BREATH_LEVEL * (p / EMBOUCHURE_LIMIT).powi(3) * self.breath);
        let y = edge + END_REFLECTION * b;
        self.bore.push(y);

        // Radiated sound: the flow arriving back at the open end after the
        // bore's losses, differentiated (a small open end radiates ∝ dU/dt).
        // Taken before the losses, the jet's raw split is far too bright.
        let out = r - self.out_x;
        self.out_x = r;
        // The difference radiates ∝ f; undo that so loudness does not climb with pitch.
        self.gate.process(GAIN * OUT_REF_HZ / c.hz * out, c.effort)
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

/// Phase delay in samples of the DC blocker `(1 − z⁻¹) / (1 − R z⁻¹)` at
/// `omega`; negative (a phase lead) at low frequencies.
fn dc_phase_delay(omega: f64) -> f64 {
    let arg = std::f64::consts::FRAC_PI_2
        - 0.5 * omega
        - (DC_POLE * omega.sin()).atan2(1.0 - DC_POLE * omega.cos());
    -arg / omega
}

fn check_params_finite(params: &FluteParams) -> Result<(), PhysicalError> {
    let mut fields = vec![
        (params.pressure_range.0, Field::PressureRange),
        (params.pressure_range.1, Field::PressureRange),
        (params.noise, Field::Noise),
    ];
    fields.extend(phrase::vibrato_fields(&params.vibrato));
    phrase::check_params_finite(&fields)
}

fn check_param_ranges(params: &FluteParams) -> Result<(), PhysicalError> {
    let (pl, ph) = params.pressure_range;
    if !(MIN_PRESSURE <= pl && pl <= ph && ph <= 3.0) {
        return Err(PhysicalError::ParamOutOfRange(Field::PressureRange));
    }
    if !(0.0..=1.0).contains(&params.noise) {
        return Err(PhysicalError::ParamOutOfRange(Field::Noise));
    }
    phrase::check_vibrato(&params.vibrato)
}

/// Jet transit over the period in the playing range: half a period, where
/// the jet path and the bore agree on the fundamental (STK reaches the same
/// point with a 0.32 jet on a bore 1.5 periods long).
const JET_RATIO: f64 = 0.5;
/// Highest pressure the player compensates with the embouchure. Flutists
/// shorten the lip-to-edge distance as they blow harder (N. H. Fletcher,
/// "Acoustical correlates of flute performance technique", JASA 57, 1975),
/// so the jet's transit time falls about as `1/p`, not just the `1/√p` of
/// the jet speed alone.
const EMBOUCHURE_LIMIT: f64 = 0.8;
/// Sensitivity of the split to the jet's deflection.
const JET_GAIN: f64 = 3.3;
/// The jet's offset from the edge, in units of its half-width.
const JET_OFFSET: f64 = 0.9;
/// Breath-noise level relative to the jet's flow, per unit of [`FluteParams::noise`].
const BREATH_LEVEL: f64 = 0.4;
/// Lowest accepted pressure.
const MIN_PRESSURE: f64 = 0.1;
/// Reflection of the bore's flow into the jet (STK).
const JET_REFLECTION: f64 = 0.5;
/// Reflection at the far end back into the bore (STK).
const END_REFLECTION: f64 = 0.5;
/// Cut-off of the bore's one-pole loss, as a multiple of the fundamental.
const LOSS_CUTOFF: f64 = 2.0;
/// The bore's loop gain at the fundamental.
const BORE_GAIN: f64 = 1.0;
/// Pole of both DC blockers (cut-off ≈ 38 Hz at 48 kHz).
const DC_POLE: f64 = 0.995;
/// Loop-length correction: the self-sustained oscillation runs ≈ 2.5 cents
/// sharp of the loop's linear tuning (measured across the range at
/// dynamics 0.6; SPEC-0056 amendment).
const TUNING: f64 = 1.001_445;
/// One-pole coefficient of the breath-noise low-pass.
const BREATH_K: f64 = 0.3;
/// Pitch at which the radiation filter's level is taken as unity.
const OUT_REF_HZ: f64 = 1000.0;
/// Output gain so a dynamics-1 note peaks near 0.5.
const GAIN: f64 = 1.25;
/// Fixed seed for the breath noise, mixed with the note count at each onset.
const SEED: u64 = 0x7F4A_7C15_9E37_79B9;

impl Voice for Flute {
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
