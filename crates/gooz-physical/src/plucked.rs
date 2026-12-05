//! Plucked strings: harp and nylon guitar (SPEC-0056 §Plucked strings).
//!
//! Extended Karplus–Strong: one delay loop whose round trip is the period,
//! with a linear-phase loss so every partial stays in tune (SPEC-0054
//! amendment 1). A pluck writes one period of shaped noise into the loop: a
//! dynamics low-pass (a harder pluck is brighter) and a pick-position comb
//! `1 − z^(−βN)` (plucking at `β` of the length cancels every `1/β`-th
//! partial). The string is not driven after that: it rings down on its own,
//! faster for higher notes because they make more round trips per second.
//! At a note's end the hand damps it. After D. A. Jaffe & J. O. Smith,
//! "Extensions of the Karplus–Strong plucked-string algorithm", CMJ 7(2),
//! 1983, and M. Karjalainen, V. Välimäki & T. Tolonen, "Plucked-string
//! models: from the Karplus–Strong algorithm to digital waveguides and
//! beyond", CMJ 22(3), 1998.

use crate::body::Body;
use crate::delay::FracDelay;
use crate::error::{Field, PhysicalError};
use crate::filters::LinearPhase3;
use crate::output::{Gate, soft_clip};
use crate::phrase::{self, MAX_QUEUE, Note, Performer, Vibrato};
use crate::voice::Voice;

/// Which plucked instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluckedPreset {
    /// Concert harp: C2 (65.4 Hz) to G7 (3136 Hz). Its strings cannot be bent.
    Harp,
    /// Nylon-string guitar: E2 (82.4 Hz) to B5 (987.8 Hz). Bends allowed.
    NylonGuitar,
}

impl PluckedPreset {
    /// The accepted pitch range `(lowest, highest)` in Hz.
    pub fn range(self) -> (f64, f64) {
        match self {
            PluckedPreset::Harp => (65.4, 3136.0),
            PluckedPreset::NylonGuitar => (82.4, 987.8),
        }
    }

    /// Whether a note may glide into its pitch (a bend).
    pub fn bends(self) -> bool {
        matches!(self, PluckedPreset::NylonGuitar)
    }

    /// T60 at [`F_REF`] in seconds; other pitches scale as `√(F_REF / f)`.
    fn t60_ref(self) -> f64 {
        match self {
            PluckedPreset::Harp => 4.0,
            PluckedPreset::NylonGuitar => 2.5,
        }
    }

    /// Loss spread `b` at [`F_REF`]: how much faster the upper partials die.
    fn spread_ref(self) -> f64 {
        match self {
            PluckedPreset::Harp => 0.06,
            PluckedPreset::NylonGuitar => 0.12,
        }
    }

    fn pick(self) -> f64 {
        match self {
            PluckedPreset::Harp => 0.5,
            PluckedPreset::NylonGuitar => 0.18,
        }
    }

    fn vibrato(self) -> Vibrato {
        match self {
            PluckedPreset::Harp => Vibrato::OFF,
            PluckedPreset::NylonGuitar => Vibrato {
                rate_hz: 5.0,
                depth_cents: 8.0,
                onset_secs: 0.3,
            },
        }
    }

    fn body(self, sr: f64) -> Body {
        match self {
            PluckedPreset::Harp => Body::harp(sr),
            PluckedPreset::NylonGuitar => Body::guitar(sr),
        }
    }

    /// Output gain so a dynamics-1 pluck peaks near 0.5.
    fn gain(self) -> f64 {
        match self {
            PluckedPreset::Harp => 1.7,
            PluckedPreset::NylonGuitar => 2.2,
        }
    }
}

/// How the string is plucked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PluckedParams {
    /// Which instrument.
    pub preset: PluckedPreset,
    /// Pluck position as a fraction of the string from the bridge, `[0.02, 0.5]`.
    pub pick_position: f64,
    /// Radiate through the body (true) or output the string alone (false, for tests).
    pub body: bool,
    /// Vibrato (the fretting hand rocking; off on the harp).
    pub vibrato: Vibrato,
}

impl PluckedParams {
    /// The preset's defaults: harp plucked mid-string (0.5), guitar near the
    /// bridge (0.18) with vibrato 5 Hz ±8 cents after 0.3 s; body on.
    pub fn new(preset: PluckedPreset) -> PluckedParams {
        PluckedParams {
            preset,
            pick_position: preset.pick(),
            body: true,
            vibrato: preset.vibrato(),
        }
    }
}

/// A plucked-string voice.
///
/// ```
/// use gooz_physical::{Note, Pitch, PluckedParams, PluckedPreset, PluckedString, Voice};
///
/// let p = PluckedParams::new(PluckedPreset::Harp);
/// let mut harp = PluckedString::new(&[Note::new(Pitch::Hz(196.0), 0.0, 0.5)], &p, 48_000)?;
/// let mut block = vec![0.0f32; harp.total_frames() as usize];
/// assert_eq!(harp.fill(&mut block) as u64, harp.total_frames());
///
/// // A harp string cannot be bent.
/// let mut bend = [Note::new(Pitch::Hz(196.0), 0.0, 0.5), Note::new(Pitch::Hz(220.0), 0.5, 0.5)];
/// bend[1].glide_secs = 0.1;
/// assert!(PluckedString::new(&bend, &p, 48_000).is_err());
/// # Ok::<(), gooz_physical::PhysicalError>(())
/// ```
#[derive(Debug, Clone)]
pub struct PluckedString {
    perf: Performer,
    gate: Gate,
    line: FracDelay,
    loss: LinearPhase3,
    body: Body,
    body_on: bool,
    preset: PluckedPreset,
    beta: f64,
    /// One period of shaped noise, written into the loop after a pluck.
    excite: Vec<f64>,
    /// The burst before the pick-position comb (scratch, allocated once).
    shaped: Vec<f64>,
    excite_len: usize,
    excite_pos: usize,
    plucks: u64,
    rng: u64,
    sr: f64,
}

impl PluckedString {
    /// Validates the phrase and parameters at `sample_rate` and builds the voice.
    ///
    /// # Errors
    ///
    /// As [`crate::BowedString::new`], against the preset's range; then
    /// [`PhysicalError::GlideNotSupported`] for a glide on the harp; then
    /// the parameter ranges documented on [`PluckedParams`].
    pub fn new(
        phrase: &[Note],
        params: &PluckedParams,
        sample_rate: u32,
    ) -> Result<PluckedString, PhysicalError> {
        phrase::check_sample_rate(sample_rate)?;
        phrase::check_notes_finite(phrase)?;
        check_params_finite(params)?;
        let segs = phrase::segments(phrase, params.preset.range(), sample_rate)?;
        if !params.preset.bends()
            && let Some(i) = phrase.iter().position(|n| n.glide_secs > 0.0)
        {
            return Err(PhysicalError::GlideNotSupported { note: i });
        }
        check_param_ranges(params)?;
        let perf = Performer::new(segs, params.vibrato, sample_rate);
        Ok(PluckedString::build(perf, params, sample_rate))
    }

    /// An empty voice that plays forever; notes arrive with [`PluckedString::schedule`].
    ///
    /// # Errors
    ///
    /// As [`crate::BowedString::live`].
    pub fn live(
        params: &PluckedParams,
        sample_rate: u32,
        capacity: usize,
    ) -> Result<PluckedString, PhysicalError> {
        phrase::check_sample_rate(sample_rate)?;
        check_params_finite(params)?;
        check_param_ranges(params)?;
        if !(1..=MAX_QUEUE).contains(&capacity) {
            return Err(PhysicalError::ParamOutOfRange(Field::QueueCapacity));
        }
        let perf = Performer::live(capacity, params.vibrato, sample_rate);
        Ok(PluckedString::build(perf, params, sample_rate))
    }

    /// Queues one note on a live voice; same contract as
    /// [`crate::BowedString::schedule`].
    ///
    /// # Errors
    ///
    /// As [`crate::BowedString::schedule`], against the preset's range, and
    /// [`PhysicalError::GlideNotSupported`] (checked first) for a glide on the harp.
    pub fn schedule(&mut self, note: &Note) -> Result<(), PhysicalError> {
        phrase::check_notes_finite(std::slice::from_ref(note))?;
        if !self.preset.bends() && note.glide_secs > 0.0 {
            return Err(PhysicalError::GlideNotSupported { note: 0 });
        }
        self.perf.schedule(note, self.preset.range())
    }

    fn build(perf: Performer, params: &PluckedParams, sample_rate: u32) -> PluckedString {
        let sr = f64::from(sample_rate);
        let preset = params.preset;
        let longest = sr / preset.range().0 * (params.vibrato.depth_cents / 1200.0).exp2();
        PluckedString {
            perf,
            gate: Gate::default(),
            line: FracDelay::new(longest + 8.0),
            loss: LinearPhase3::new(preset.spread_ref(), 1.0),
            body: preset.body(sr),
            body_on: params.body,
            preset,
            beta: params.pick_position,
            // Bounded: the lowest pitch of a validated preset at ≤ 192 kHz.
            excite: vec![0.0; longest.ceil() as usize + 2],
            shaped: vec![0.0; longest.ceil() as usize + 2],
            excite_len: 0,
            excite_pos: 0,
            plucks: 0,
            rng: SEED,
            sr,
        }
    }

    /// Writes one period of shaped noise for a pluck at `hz` with `dynamics`.
    fn pluck(&mut self, hz: f64, dynamics: f64) {
        self.plucks += 1;
        self.rng = SEED ^ self.plucks.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let n = ((self.sr / hz).round() as usize).clamp(2, self.excite.len());
        // The dynamics low-pass: a soft pluck (finger flesh) is dull, a hard one bright.
        let k = 0.08 + 0.85 * dynamics;
        let mut s = 0.0;
        // One period of warm-up so the burst starts in the filter's steady state.
        for _ in 0..n {
            let w = self.white();
            s += k * (w - s);
        }
        for i in 0..n {
            let w = self.white();
            s += k * (w - s);
            self.shaped[i] = s;
        }
        // The pick-position comb, cyclic over the period so it cancels exactly
        // the partials `1/β`, `2/β`, … (and the burst's DC).
        let d = ((self.beta * n as f64).round() as usize).clamp(1, n - 1);
        for i in 0..n {
            self.excite[i] = self.shaped[i] - self.shaped[(i + n - d) % n];
        }
        // Normalise the burst's RMS so loudness follows dynamics, not the noise draw.
        let rms = (self.excite[..n].iter().map(|x| x * x).sum::<f64>() / n as f64).sqrt();
        let amp = (0.2 + 0.8 * dynamics) * PLUCK_LEVEL / rms.max(1e-12);
        for e in &mut self.excite[..n] {
            *e *= amp;
        }
        self.excite_len = n;
        self.excite_pos = 0;
    }

    /// One sample of the string (SPEC-0056 §3).
    fn tick(&mut self) -> f64 {
        let c = self.perf.next();
        if c.started && !c.bend {
            self.pluck(c.target_hz, c.target_dynamics);
        }
        let period = self.sr / c.hz;
        let spread = (self.preset.spread_ref() * F_REF / c.hz).min(0.25);
        self.loss.set_b(spread);
        self.line.set_delay(period - self.loss.phase_delay());
        // Loop gain from the decay time, divided by the loss filter's own gain at the fundamental.
        let t60 = if c.held {
            self.preset.t60_ref() * (F_REF / c.hz).sqrt()
        } else {
            T60_DAMPED
        };
        let omega = std::f64::consts::TAU * c.hz / self.sr;
        let filter_gain = 1.0 - 2.0 * spread * (1.0 - omega.cos());
        let g = (10f64.powf(-3.0 / (c.hz * t60)) / filter_gain).min(MAX_LOOP_GAIN);
        let e = if self.excite_pos < self.excite_len {
            self.excite_pos += 1;
            self.excite[self.excite_pos - 1]
        } else {
            0.0
        };
        let y = g * self.loss.process(self.line.out()) + e;
        self.line.push(y);
        let radiated = if self.body_on {
            self.body.process(y)
        } else {
            y
        };
        self.gate.process(self.preset.gain() * radiated, c.effort)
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

fn check_params_finite(params: &PluckedParams) -> Result<(), PhysicalError> {
    let mut fields = vec![(params.pick_position, Field::PickPosition)];
    fields.extend(phrase::vibrato_fields(&params.vibrato));
    phrase::check_params_finite(&fields)
}

fn check_param_ranges(params: &PluckedParams) -> Result<(), PhysicalError> {
    if !(0.02..=0.5).contains(&params.pick_position) {
        return Err(PhysicalError::ParamOutOfRange(Field::PickPosition));
    }
    phrase::check_vibrato(&params.vibrato)
}

/// Reference pitch for the presets' decay and loss spread (G3).
const F_REF: f64 = 196.0;
/// T60 while the hand damps the string, in seconds.
const T60_DAMPED: f64 = 0.1;
/// Upper bound on the loop gain (keeps the loop strictly passive).
const MAX_LOOP_GAIN: f64 = 0.99999;
/// RMS of a dynamics-1 pluck burst.
const PLUCK_LEVEL: f64 = 0.3;
/// Fixed seed for the pluck noise, mixed with the pluck count.
const SEED: u64 = 0xD1B5_4A32_D192_ED03;

impl Voice for PluckedString {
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
