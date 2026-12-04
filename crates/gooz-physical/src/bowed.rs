//! The bowed string: violin, cello and contrabass (SPEC-0054 §Bowed string).
//!
//! The bow divides the string into a bridge side (`β·L`) and a nut side
//! (`(1−β)·L`), two delay lines with inverting reflections at each end; the
//! bridge end is lossy. At the bow, the hyperbolic friction curve
//! `R(Δv) = min(1, (|s·Δv + 0.001| + 0.75)^−4)` decides between **stick**
//! (small relative velocity, full reflection) and **slip**. Stick and slip
//! alternating once per period is Helmholtz motion: the bridge force is close
//! to a sawtooth. After J. O. Smith, "Efficient simulation of the reed-bore and
//! bow-string mechanisms", ICMC 1986; M. E. McIntyre, R. T. Schumacher &
//! J. Woodhouse, JASA 74(5), 1983; cross-checked with STK `Bowed` (Cook & Scavone).

use crate::body::Body;
use crate::delay::{FracDelay, MIN_DELAY};
use crate::error::{Field, PhysicalError};
use crate::filters::LinearPhase3;
use crate::output::{Gate, soft_clip};
use crate::phrase::{self, MAX_QUEUE, Note, Performer, Vibrato};
use crate::voice::Voice;

/// Which member of the violin family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringPreset {
    /// Violin: G3 (196 Hz) to G7 (3136 Hz).
    Violin,
    /// Cello: C2 (65.4 Hz) to C6 (1046.5 Hz).
    Cello,
    /// Contrabass: E1 (41.2 Hz) to G4 (392 Hz).
    Contrabass,
}

impl StringPreset {
    /// The accepted pitch range `(lowest, highest)` in Hz.
    pub fn range(self) -> (f64, f64) {
        match self {
            StringPreset::Violin => (196.0, 3136.0),
            StringPreset::Cello => (65.4, 1046.5),
            StringPreset::Contrabass => (41.2, 392.0),
        }
    }

    /// Body-mode scale relative to the violin (a bigger body has lower modes).
    fn body_scale(self) -> f64 {
        match self {
            StringPreset::Violin => 1.0,
            StringPreset::Cello => 0.42,
            StringPreset::Contrabass => 0.27,
        }
    }

    /// Output gain so a dynamics-1 note peaks near 0.5.
    fn gain(self) -> f64 {
        match self {
            StringPreset::Violin => 0.6,
            StringPreset::Cello => 0.74,
            StringPreset::Contrabass => 0.8,
        }
    }

    /// The preset's default vibrato.
    fn vibrato(self) -> Vibrato {
        Vibrato {
            rate_hz: 5.5,
            depth_cents: 15.0,
            onset_secs: 0.25,
        }
    }
}

/// How the string is played.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BowedParams {
    /// Which instrument.
    pub preset: StringPreset,
    /// Bow position as a fraction of the string from the bridge, `[0.02, 0.5]`.
    pub bow_position: f64,
    /// Bow velocity at dynamics 0 and 1, `0 ≤ lo ≤ hi ≤ 0.5`.
    pub velocity_range: (f64, f64),
    /// Bow force at dynamics 0 and 1, `0 ≤ lo ≤ hi ≤ 1`; the friction slope is `5 − 4F`.
    pub force_range: (f64, f64),
    /// Vibrato.
    pub vibrato: Vibrato,
    /// Radiate through the body (true) or output the bridge force alone (false, for tests).
    pub body: bool,
}

impl BowedParams {
    /// The preset's defaults: bow at 0.127, velocity 0.03–0.16, force 0.40–1.00,
    /// vibrato 5.5 Hz ±15 cents after 0.25 s, body on.
    pub fn new(preset: StringPreset) -> BowedParams {
        BowedParams {
            preset,
            bow_position: 0.127,
            velocity_range: (0.03, 0.16),
            force_range: (0.40, 1.00),
            vibrato: preset.vibrato(),
            body: true,
        }
    }
}

/// A bowed-string voice playing one phrase.
///
/// ```
/// use gooz_physical::{BowedParams, BowedString, Note, Pitch, StringPreset, Voice};
///
/// let phrase = [Note::new(Pitch::Hz(440.0), 0.0, 0.5)];
/// let mut violin = BowedString::new(&phrase, &BowedParams::new(StringPreset::Violin), 48_000)?;
/// let mut block = [0.0f32; 1024];
/// let mut frames = 0;
/// while let n @ 1.. = violin.fill(&mut block) {
///     assert!(block[..n].iter().all(|x| x.is_finite() && x.abs() < 1.0));
///     frames += n as u64;
/// }
/// assert_eq!(frames, violin.total_frames());
///
/// // A pitch the violin cannot play is rejected, never clamped.
/// let too_low = [Note::new(Pitch::Hz(100.0), 0.0, 0.5)];
/// assert!(BowedString::new(&too_low, &BowedParams::new(StringPreset::Violin), 48_000).is_err());
/// # Ok::<(), gooz_physical::PhysicalError>(())
/// ```
#[derive(Debug, Clone)]
pub struct BowedString {
    perf: Performer,
    gate: Gate,
    nut: FracDelay,
    bridge: FracDelay,
    loss: LinearPhase3,
    body: Body,
    body_on: bool,
    beta: f64,
    velocity: (f64, f64),
    force: (f64, f64),
    gain: f64,
    range: (f64, f64),
    sr: f64,
    rng: u64,
}

impl BowedString {
    /// Validates the phrase and parameters at `sample_rate` and builds the voice.
    ///
    /// # Errors
    ///
    /// The first failing check, in SPEC-0054's order: sample rate, empty
    /// phrase, non-finite note fields, non-finite parameters, ratio
    /// resolution, pitch range ([`StringPreset::range`]), timing, overlap,
    /// phrase length, dynamics, glide, then parameter ranges.
    pub fn new(
        phrase: &[Note],
        params: &BowedParams,
        sample_rate: u32,
    ) -> Result<BowedString, PhysicalError> {
        phrase::check_sample_rate(sample_rate)?;
        phrase::check_notes_finite(phrase)?;
        check_params_finite(params)?;
        let segs = phrase::segments(phrase, params.preset.range(), sample_rate)?;
        check_param_ranges(params)?;
        let perf = Performer::new(segs, params.vibrato, sample_rate);
        Ok(BowedString::build(perf, params, sample_rate))
    }

    /// An empty voice that plays forever: notes arrive with [`BowedString::schedule`]
    /// (R-0055, the browser's live path). Holds up to `capacity` queued notes.
    ///
    /// # Errors
    ///
    /// [`PhysicalError::InvalidSampleRate`], a non-finite or out-of-range
    /// parameter, or a `capacity` outside `1..=`[`crate::MAX_QUEUE`]
    /// (`ParamOutOfRange(Field::QueueCapacity)`).
    pub fn live(
        params: &BowedParams,
        sample_rate: u32,
        capacity: usize,
    ) -> Result<BowedString, PhysicalError> {
        phrase::check_sample_rate(sample_rate)?;
        check_params_finite(params)?;
        check_param_ranges(params)?;
        if !(1..=MAX_QUEUE).contains(&capacity) {
            return Err(PhysicalError::ParamOutOfRange(Field::QueueCapacity));
        }
        let perf = Performer::live(capacity, params.vibrato, sample_rate);
        Ok(BowedString::build(perf, params, sample_rate))
    }

    /// Queues one note on a live voice (times in seconds since the voice
    /// started). Never allocates; a rejected note changes nothing.
    ///
    /// # Errors
    ///
    /// In order: a non-finite field, the ratio, the pitch range, timing,
    /// dynamics, glide, [`PhysicalError::Overlap`] with the last queued note,
    /// [`PhysicalError::Late`] if it starts before the voice's current time,
    /// [`PhysicalError::QueueFull`]. Note indices in errors are 0.
    pub fn schedule(&mut self, note: &Note) -> Result<(), PhysicalError> {
        phrase::check_notes_finite(std::slice::from_ref(note))?;
        self.perf.schedule(note, self.range)
    }

    fn build(perf: Performer, params: &BowedParams, sample_rate: u32) -> BowedString {
        let sr = f64::from(sample_rate);
        let range = params.preset.range();
        // Longest loop: the lowest pitch, a full vibrato swing down, plus margin.
        let max_len = sr / range.0 * (params.vibrato.depth_cents / 1200.0).exp2() + 8.0;
        BowedString {
            perf,
            gate: Gate::default(),
            nut: FracDelay::new(max_len),
            bridge: FracDelay::new(max_len),
            loss: LinearPhase3::new(LOSS_B_SOFT, LOSS_G),
            body: Body::violin_family(params.preset.body_scale(), sr),
            body_on: params.body,
            beta: params.bow_position,
            velocity: params.velocity_range,
            force: params.force_range,
            gain: params.preset.gain(),
            range,
            sr,
            rng: 0x9E37_79B9_7F4A_7C15,
        }
    }

    /// One sample of the waveguide (SPEC-0054 §Code outline).
    fn tick(&mut self) -> f64 {
        let c = self.perf.next();
        let len = self.sr / c.hz - self.loss.phase_delay();
        // Near the top of the violin's range the bridge side would drop under the
        // interpolator's minimum; the bow then sits a little further from the
        // bridge, as a player's does in high positions.
        let beta = self.beta.max((MIN_DELAY + 0.5) / len).min(0.5);
        self.bridge.set_delay(beta * len);
        self.nut.set_delay((1.0 - beta) * len);

        let d = c.dynamics;
        let v_bow = c.effort * (self.velocity.0 + (self.velocity.1 - self.velocity.0) * d);
        let force = self.force.0 + (self.force.1 - self.force.0) * d;
        self.loss.set_b(corner_rounding(force));
        let bridge_out = self.bridge.out();
        let r_bridge = -self.loss.process(bridge_out);
        let r_nut = -self.nut.out();
        let dv = v_bow - (r_bridge + r_nut);
        // Bow on the string while there is effort; lifted, the string rings freely.
        let v_new = if c.effort > 0.0 {
            dv * friction(dv, 5.0 - 4.0 * force) * (1.0 + ROSIN * force * force * self.white())
        } else {
            0.0
        };
        self.nut.push(r_bridge + v_new);
        self.bridge.push(r_nut + v_new);

        let y = if self.body_on {
            self.body.process(bridge_out)
        } else {
            bridge_out
        };
        self.gate.process(self.gain * y, c.effort)
    }
}

/// Rosin noise: the friction coefficient jitters by up to this fraction at
/// full force, scaled by force² so a light bow is clean and a heavy one
/// grainy and brighter (friction noise after S. Serafin, *The sound of
/// friction*, PhD thesis, Stanford 2004; measured: with it, d = 0.2 → 1.0
/// raises the violin's spectral centroid by about 25 % while Helmholtz motion
/// holds at every dynamic).
const ROSIN: f64 = 0.3;

/// Rejects the first non-finite parameter.
fn check_params_finite(params: &BowedParams) -> Result<(), PhysicalError> {
    let mut fields = vec![
        (params.bow_position, Field::BowPosition),
        (params.velocity_range.0, Field::VelocityRange),
        (params.velocity_range.1, Field::VelocityRange),
        (params.force_range.0, Field::ForceRange),
        (params.force_range.1, Field::ForceRange),
    ];
    fields.extend(phrase::vibrato_fields(&params.vibrato));
    phrase::check_params_finite(&fields)
}

/// Rejects the first parameter outside its documented range.
fn check_param_ranges(params: &BowedParams) -> Result<(), PhysicalError> {
    if !(0.02..=0.5).contains(&params.bow_position) {
        return Err(PhysicalError::ParamOutOfRange(Field::BowPosition));
    }
    let (vl, vh) = params.velocity_range;
    if !(0.0 <= vl && vl <= vh && vh <= 0.5) {
        return Err(PhysicalError::ParamOutOfRange(Field::VelocityRange));
    }
    let (fl, fh) = params.force_range;
    if !(0.0 <= fl && fl <= fh && fh <= 1.0) {
        return Err(PhysicalError::ParamOutOfRange(Field::ForceRange));
    }
    phrase::check_vibrato(&params.vibrato)
}

/// Loop gain of the string's loss filter per round trip.
const LOSS_G: f64 = 0.95;
/// Loss-filter spread at the lightest bow force (most corner rounding, darkest).
const LOSS_B_SOFT: f64 = 0.25;
/// Loss-filter spread at full bow force (least rounding, brightest).
const LOSS_B_HARD: f64 = 0.05;

/// Corner rounding of the Helmholtz kink as a function of bow force: the
/// string's losses round the travelling corner each period and a firmer bow
/// re-sharpens it at every slip, so a heavier bow sounds brighter (L. Cremer,
/// *The Physics of the Violin*, 1984, ch. 7; J. Woodhouse, "On the playability
/// of violins", Acustica 1993). Modelled phenomenologically: the linear-phase
/// loss filter's spread `b` falls linearly from 0.25 at force 0 to 0.05 at
/// force 1. Linear phase keeps the tuning exact whatever `b` is.
fn corner_rounding(force: f64) -> f64 {
    LOSS_B_SOFT + (LOSS_B_HARD - LOSS_B_SOFT) * force.clamp(0.0, 1.0)
}

/// The hyperbolic bow friction curve `R(Δv) = min(1, (|s·Δv + 0.001| + 0.75)^−4)`:
/// full reflection while bow and string stick, falling off as they slip.
fn friction(dv: f64, slope: f64) -> f64 {
    ((dv * slope + 0.001).abs() + 0.75).powi(-4).min(1.0)
}

impl BowedString {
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

impl Voice for BowedString {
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
