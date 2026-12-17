//! The study loop — a soft, low-mid lofi bed that loops without a seam, from
//! one «calma ↔ energía» control and a seed (R-0057 / SPEC-0057 §2.8).
//!
//! Built from goozarap's own voices: chords and melody as just-intonation
//! ratios filtered by Tenney height (R-0001), Euclidean drum lanes (R-0002;
//! Toussaint 2005), the Karplus-Strong pluck (R-0007; Karplus & Strong 1983),
//! the kit's one-shots (R-0009), the sine sub as bass and as a soft keys body
//! (R-0033), swing as one number (Roger Linn's MPC). Every event is mixed into
//! a buffer of exactly the loop's length with wrap-around, and the master
//! filters run in their looped mode, so the loop's seam is just another sample
//! step. Prototyped in the Akademos R-0125 spike (goozarap `98796ac`,
//! `scratch/study-loop`).

mod error;
mod harmony;
mod knobs;
mod rng;
mod style;

pub use error::StudyError;
pub use knobs::StudyKnobs;
pub use style::{KickLevel, StudyStyle};

use gooz_dsp::{HighPass, LowPass, mix_wrapped, stage_loudness};
use gooz_ratio::{Pattern, Swing, Tempo};

use crate::bass::{Bass808, BassNote, render_808};
use crate::drums::{DrumKind, render_hit, render_soft_kick};
use crate::string::KarplusString;
use harmony::{Chord, KEYS_HZ, PROGRESSIONS, fold, root_hz, voicing};
use rng::Rng;
use style::Shape;

/// The most bars one loop may have: bounds the allocation (32 bars at 68 BPM
/// are 113 s — ≈ 87 MB of `f32` at 192 kHz, ≈ 10 MB at 22.05 kHz).
pub const MAX_BARS: u32 = 32;
/// The lowest sample rate accepted: keeps the brightest low-pass (4.2 kHz) and
/// the melody well under Nyquist (R6).
pub const MIN_SAMPLE_RATE: u32 = 16_000;
/// The highest sample rate accepted (192 kHz studio gear).
pub const MAX_SAMPLE_RATE: u32 = 192_000;

/// Sixteenth steps per 4/4 bar.
const STEPS: u32 = 16;
/// Beats per bar: 4/4.
const BEATS_PER_BAR: f64 = 4.0;

/// Loudness target: −20 dBFS RMS, a background level.
const TARGET_RMS: f32 = 0.1;
/// Peak ceiling: −4 dBFS, one dB under R-0125's −3 dBFS budget.
const PEAK_CEILING: f32 = 0.631;
/// One-pole low-passes cascaded at the brightness cutoff: 18 dB/oct. R-0125's
/// table says 12 dB/oct, but measured honestly (Welch, Hann) two poles leave
/// the energy above 5 kHz only 27–28 dB under the total at energía, in the
/// spike as here; three keep it ≥ 30 dB (SPEC-0057 §2.8, for the owner).
const BRIGHTNESS_POLES: usize = 3;
/// The kick's rumble under any speaker: high-passed away, Hz.
const HIGHPASS_HZ: f64 = 40.0;

/// Voicing windows: the keys sit in `[165, 330)` Hz, the melody an octave up,
/// the bass in `[55, 110)` Hz.
const KEYS_LO_HZ: f64 = 165.0;
const MELODY_LO_HZ: f64 = 330.0;
const BASS_LO_HZ: f64 = 55.0;

/// The keys: a Karplus-Strong pluck over a sine body, strummed.
const KEYS_PLUCK_DECAY: f32 = 0.994;
/// Calibrated to the spike's balance, which peak-normalised all keys plucks
/// together to 0.55 (their raw peak is ≈ 1.8–2.6 over 8 bars).
const KEYS_PLUCK_GAIN: f32 = 0.27;
const KEYS_BODY: Bass808 = Bass808 {
    glide_secs: 0.0,
    decay_secs: 2.2,
    drive: 0.10,
};
/// Body level of the first and the second chord hit of a bar.
const KEYS_BODY_GAIN: [f32; 2] = [0.15, 0.10];
/// Where the second chord hit lands: the «and» of beat 3.
const SECOND_HIT_STEP: u32 = 10;
/// Timing jitter of each strummed tone, ± seconds.
const JITTER_SECS: f64 = 0.004;
/// How long the body rings past the next hit, s.
const BODY_OVERHANG_SECS: f64 = 0.01;

/// The melody: plucks on shuffled off-beat slots, walking the chord's tones.
const MELODY_PLUCK_DECAY: f32 = 0.993;
/// The spike's 0.16 (melody plucks barely overlap: raw peak ≈ 1).
const MELODY_GAIN: f32 = 0.16;
const MELODY_SLOTS: [u32; 6] = [2, 6, 10, 14, 4, 12];

/// The bass: the sine sub, gliding a little, driven a little.
const BASS: Bass808 = Bass808 {
    glide_secs: 0.05,
    decay_secs: 1.1,
    drive: 0.12,
};
const BASS_GAIN: f32 = 0.26;
/// Bass patterns per bar: (step, fifth?, length in sixteenths).
const BASS_ONE: [(u32, bool, f64); 1] = [(0, false, 14.0)];
const BASS_TWO: [(u32, bool, f64); 2] = [(0, false, 9.0), (10, false, 5.5)];
const BASS_THREE: [(u32, bool, f64); 3] = [(0, false, 7.0), (6, true, 4.5), (11, false, 5.0)];
/// The fifth above the bass root.
const FIFTH: f64 = 1.5;

/// Drums: the snare laid back, accents on the beat, a little humanisation.
/// How late each lane (kick, snare, hat) plays: the snare laid back 12 ms.
const LANE_LAG_SECS: [f64; 3] = [0.0, 0.012, 0.0];
const OFF_BEAT_ACCENT: f64 = 0.75;
const HUMANISE: f64 = 0.08;

/// A study loop being rendered, one bar at a time.
///
/// Built with [`StudyLoop::new`]; each [`render_bar`](StudyLoop::render_bar)
/// renders the next bar (so a browser can render a bar per slice and yield);
/// [`finish`](StudyLoop::finish) renders whatever bars are left and runs the
/// master chain. [`study_loop`] is exactly `new` then `finish`, so the two
/// forms render bit-identical loops.
///
/// ```
/// use gooz_synth::StudyLoop;
///
/// let mut lp = StudyLoop::new(0.25, 7, 2, 22_050)?;
/// while lp.render_bar()? {
///     // yield to the event loop here
/// }
/// let samples = lp.samples();
/// let audio = lp.finish()?;
/// assert_eq!(audio.len(), samples);
/// # Ok::<(), gooz_synth::StudyError>(())
/// ```
#[derive(Debug, Clone)]
pub struct StudyLoop {
    knobs: StudyKnobs,
    /// What the style fixes beyond the knobs (lanes, bass, chord steps).
    shape: Shape,
    kick: KickLevel,
    swing: Swing,
    sample_rate: u32,
    bars: u32,
    next_bar: u32,
    bar_secs: f64,
    /// The loop being mixed, exactly `samples()` long; tails wrap.
    mix: Vec<f32>,
    rng: Rng,
    progression: &'static [Chord; 4],
    key_hz: f64,
    /// Where the melody's walk over the chord tones stands.
    walk: usize,
    /// Kick, snare, hat: the one-shot and its lane.
    lanes: [(Vec<f32>, Pattern); 3],
}

impl StudyLoop {
    /// Prepares a loop of `bars` 4/4 bars at `energy` (see [`StudyKnobs`]),
    /// with the variation `seed` picks, at `sample_rate`; renders nothing yet.
    ///
    /// # Errors
    ///
    /// [`StudyError::InvalidEnergy`] for an energy that is NaN, infinite or
    /// outside `[0, 1]`; [`StudyError::InvalidBars`] for `0` or more than
    /// [`MAX_BARS`]; [`StudyError::InvalidSampleRate`] outside
    /// [`MIN_SAMPLE_RATE`]`..=`[`MAX_SAMPLE_RATE`]. Checked in that order.
    ///
    /// ```
    /// use gooz_synth::{StudyError, StudyLoop};
    ///
    /// assert!(StudyLoop::new(0.5, 1, 8, 22_050).is_ok());
    /// assert_eq!(StudyLoop::new(0.5, 1, 0, 22_050).err(), Some(StudyError::InvalidBars));
    /// ```
    pub fn new(
        energy: f32,
        seed: u64,
        bars: u32,
        sample_rate: u32,
    ) -> Result<StudyLoop, StudyError> {
        StudyLoop::new_styled(
            StudyStyle::Lofi,
            energy,
            KickLevel::Normal,
            seed,
            bars,
            sample_rate,
        )
    }

    /// As [`StudyLoop::new`], in `style` and with the kick at `kick`
    /// (SPEC-0070). `new` is exactly `new_styled(Lofi, …, Normal, …)`.
    ///
    /// # Errors
    ///
    /// As [`StudyLoop::new`].
    ///
    /// ```
    /// use gooz_synth::{KickLevel, StudyLoop, StudyStyle};
    ///
    /// let lp = StudyLoop::new_styled(StudyStyle::MinimalTechno, 0.5, KickLevel::Soft, 1, 4, 22_050)?;
    /// assert_eq!(lp.knobs().kick_onsets, 4);
    /// # Ok::<(), gooz_synth::StudyError>(())
    /// ```
    pub fn new_styled(
        style: StudyStyle,
        energy: f32,
        kick: KickLevel,
        seed: u64,
        bars: u32,
        sample_rate: u32,
    ) -> Result<StudyLoop, StudyError> {
        let knobs = StudyKnobs::for_style(style, energy)?;
        let shape = style.shape();
        if bars == 0 || bars > MAX_BARS {
            return Err(StudyError::InvalidBars);
        }
        if !(MIN_SAMPLE_RATE..=MAX_SAMPLE_RATE).contains(&sample_rate) {
            return Err(StudyError::InvalidSampleRate);
        }
        let bar_secs = Tempo::new(knobs.bpm, BEATS_PER_BAR)?.bar_seconds();
        let samples = (bar_secs * f64::from(bars) * f64::from(sample_rate)).round() as usize;
        let mut rng = Rng::new(seed);
        let progression = &PROGRESSIONS[rng.below(PROGRESSIONS.len())];
        let key_hz = KEYS_HZ[rng.below(KEYS_HZ.len())];
        let kick_hit = match kick {
            KickLevel::Soft => render_soft_kick(sample_rate),
            _ => render_hit(DrumKind::Kick, sample_rate),
        };
        let snare = shape
            .snare
            .map_or(Ok(Pattern::euclidean(0, STEPS)?), |lane| {
                Pattern::euclidean(lane.onsets, STEPS).map(|p| p.rotate(lane.rotate))
            })?;
        let lanes = [
            (
                kick_hit,
                Pattern::euclidean(knobs.kick_onsets, STEPS)?.rotate(shape.kick.rotate),
            ),
            (render_hit(DrumKind::Snare, sample_rate), snare),
            (
                render_hit(DrumKind::HiHat, sample_rate),
                Pattern::euclidean(knobs.hat_onsets, STEPS)?.rotate(shape.hat.rotate),
            ),
        ];
        Ok(StudyLoop {
            swing: Swing::new(knobs.swing)?,
            knobs,
            shape,
            kick,
            sample_rate,
            bars,
            next_bar: 0,
            bar_secs,
            mix: vec![0.0; samples],
            rng,
            progression,
            key_hz,
            walk: 0,
            lanes,
        })
    }

    /// The knobs this loop was built with.
    pub fn knobs(&self) -> &StudyKnobs {
        &self.knobs
    }

    /// The finished loop's length in samples:
    /// `round(bars · 4 · 60 / bpm · sample_rate)`.
    pub fn samples(&self) -> usize {
        self.mix.len()
    }

    /// How many bars the loop has.
    pub fn bars(&self) -> u32 {
        self.bars
    }

    /// How many bars have been rendered so far.
    pub fn bars_rendered(&self) -> u32 {
        self.next_bar
    }

    /// Renders the next bar into the loop and returns `true`, or returns
    /// `false` when every bar is already rendered (and does nothing).
    ///
    /// # Errors
    ///
    /// Only the not-expected [`StudyError::Ratio`], [`StudyError::Beat`] and
    /// [`StudyError::Dsp`] (constants rejected); then the loop is unusable.
    pub fn render_bar(&mut self) -> Result<bool, StudyError> {
        if self.next_bar >= self.bars {
            return Ok(false);
        }
        let bar = self.next_bar;
        let chord = self.progression[bar as usize % self.progression.len()];
        self.keys_and_melody(bar, &chord)?;
        self.bass(bar, &chord)?;
        self.drums(bar)?;
        self.next_bar += 1;
        Ok(true)
    }

    /// Renders any bars left, then the master chain — three looped low-passes
    /// at the brightness (18 dB/oct), a looped 40 Hz high-pass, and staging to
    /// −20 dBFS RMS under a −4 dBFS peak — and returns the loop: exactly
    /// [`samples`](StudyLoop::samples) mono samples, finite, seamless.
    ///
    /// # Errors
    ///
    /// As [`StudyLoop::render_bar`].
    pub fn finish(mut self) -> Result<Vec<f32>, StudyError> {
        while self.render_bar()? {}
        let rate = self.sample_rate;
        for _ in 0..BRIGHTNESS_POLES {
            LowPass::new(self.knobs.brightness_hz, rate)?.process_looped(&mut self.mix)?;
        }
        HighPass::new(HIGHPASS_HZ, rate)?.process_looped(&mut self.mix)?;
        stage_loudness(&mut self.mix, TARGET_RMS, PEAK_CEILING)?;
        Ok(self.mix)
    }

    /// Seconds from the loop's start to sixteenth `step` of bar `bar`, swung.
    fn step_secs(&self, bar: u32, step: u32) -> Result<f64, StudyError> {
        Ok((f64::from(bar) + self.swing.phase(step, STEPS)?) * self.bar_secs)
    }

    /// The loop sample an instant falls on, wrapped (a negative jitter lands at
    /// the loop's end).
    fn sample_at(&self, secs: f64) -> usize {
        let at = (secs * f64::from(self.sample_rate)).round() as i64;
        at.rem_euclid(self.mix.len() as i64) as usize
    }

    /// Mixes `src · gain` into the loop at `secs`, wrapping.
    fn place(&mut self, src: &[f32], secs: f64, gain: f32) -> Result<(), StudyError> {
        let at = self.sample_at(secs);
        Ok(mix_wrapped(&mut self.mix, src, at, gain)?)
    }

    /// One pluck's whole natural tail.
    fn pluck(&mut self, hz: f64, decay: f32) -> Vec<f32> {
        let mut string = KarplusString::pluck(hz, self.sample_rate, decay, self.rng.next());
        (0..string.tail_len())
            .map(|_| string.next_sample())
            .collect()
    }

    /// The keys (a strummed pluck over a sine body per chord tone, per hit)
    /// and the melody for one bar.
    fn keys_and_melody(&mut self, bar: u32, chord: &Chord) -> Result<(), StudyError> {
        let k = self.knobs;
        let tones = voicing(self.key_hz, chord, k.max_complexity, KEYS_LO_HZ)?;
        let hits: &[u32] = match self.shape.chord_steps {
            Some(steps) => steps,
            None if k.chord_hits >= 2 => &[0, SECOND_HIT_STEP],
            None => &[0],
        };
        let strum = k.strum_secs;
        let bar_end = f64::from(bar + 1) * self.bar_secs;
        for (h, &step) in hits.iter().enumerate() {
            let onset = self.step_secs(bar, step)?;
            let next = match hits.get(h + 1) {
                Some(&s) => self.step_secs(bar, s)?,
                None => bar_end,
            };
            let body_gain = KEYS_BODY_GAIN[h.min(KEYS_BODY_GAIN.len() - 1)];
            for (i, &hz) in tones.iter().enumerate() {
                let t = onset + strum * i as f64 + JITTER_SECS * self.rng.signed();
                let pluck = self.pluck(hz, KEYS_PLUCK_DECAY);
                self.place(&pluck, t, KEYS_PLUCK_GAIN)?;
                let held = next - t;
                let len = ((held + BODY_OVERHANG_SECS) * f64::from(self.sample_rate)).round();
                let note = BassNote {
                    hz,
                    onset_secs: 0.0,
                    duration_secs: held,
                };
                let body = render_808(&[note], self.sample_rate, len.max(1.0) as usize, &KEYS_BODY);
                self.place(&body, t, body_gain)?;
            }
        }
        if k.melody_notes > 0 {
            let pool: Vec<f64> = tones.iter().map(|&hz| fold(hz, MELODY_LO_HZ)).collect();
            let mut slots = MELODY_SLOTS;
            for i in (1..slots.len()).rev() {
                slots.swap(i, self.rng.below(i + 1));
            }
            let mut chosen: Vec<u32> = slots
                .iter()
                .copied()
                .take(k.melody_notes as usize)
                .collect();
            chosen.sort_unstable();
            for step in chosen {
                // Walk −1, 0 or +1 over the chord's tones.
                self.walk = (self.walk + pool.len() + self.rng.below(3)).saturating_sub(1)
                    % pool.len().max(1);
                if let Some(&hz) = pool.get(self.walk) {
                    let pluck = self.pluck(hz, MELODY_PLUCK_DECAY);
                    let t = self.step_secs(bar, step)?;
                    self.place(&pluck, t, MELODY_GAIN)?;
                }
            }
        }
        Ok(())
    }

    /// The bass for one bar: the chord root (and its fifth), on the sine sub.
    fn bass(&mut self, bar: u32, chord: &Chord) -> Result<(), StudyError> {
        let root = fold(root_hz(self.key_hz, chord)?, BASS_LO_HZ);
        let fifth = fold(root * FIFTH, BASS_LO_HZ);
        let pattern: &[(u32, bool, f64)] = match (self.shape.bass, self.knobs.bass_notes) {
            (Some(own), _) => own,
            (None, 0 | 1) => &BASS_ONE,
            (None, 2) => &BASS_TWO,
            (None, _) => &BASS_THREE,
        };
        let bar_start = f64::from(bar) * self.bar_secs;
        let bar_end = bar_start + self.bar_secs;
        let sixteenth = self.bar_secs / f64::from(STEPS);
        let mut notes = Vec::with_capacity(pattern.len());
        for &(step, on_fifth, sixteenths) in pattern {
            let onset = self.step_secs(bar, step)?;
            notes.push(BassNote {
                hz: if on_fifth { fifth } else { root },
                onset_secs: onset - bar_start,
                // Kept inside the bar, so bars never overlap on the one voice.
                duration_secs: (sixteenths * sixteenth).min(bar_end - onset),
            });
        }
        let len = (self.bar_secs * f64::from(self.sample_rate)).ceil() as usize + 1;
        let part = render_808(&notes, self.sample_rate, len, &BASS);
        self.place(&part, bar_start, BASS_GAIN)
    }

    /// The drums for one bar: every lane's onsets, swung, accented and
    /// humanised, each a [`render_hit`] one-shot.
    fn drums(&mut self, bar: u32) -> Result<(), StudyError> {
        for (lane, &lag) in LANE_LAG_SECS.iter().enumerate() {
            let level = f64::from(self.knobs.drum_levels[lane]);
            for step in 0..STEPS {
                if !self.lanes[lane].1.is_onset(step as usize) {
                    continue;
                }
                let accent = if step % 4 == 0 { 1.0 } else { OFF_BEAT_ACCENT };
                let human = 1.0 + HUMANISE * self.rng.signed();
                // Off still draws, so the other parts keep their variation.
                if lane == 0 && self.kick == KickLevel::Off {
                    continue;
                }
                let t = self.step_secs(bar, step)? + lag;
                let at = self.sample_at(t);
                mix_wrapped(
                    &mut self.mix,
                    &self.lanes[lane].0,
                    at,
                    (level * accent * human) as f32,
                )?;
            }
        }
        Ok(())
    }
}

/// Renders a seamless study loop: `bars` 4/4 bars at `energy` («calma ↔
/// energía», see [`StudyKnobs`]), the variation `seed` picks, at
/// `sample_rate` — mono `f32`, exactly `round(bars · 4 · 60 / bpm ·
/// sample_rate)` samples, finite, peak ≤ −4 dBFS, RMS near −20 dBFS, and
/// bit-identical for the same inputs (INV-2).
///
/// The same as [`StudyLoop::new`] then [`StudyLoop::finish`]; use
/// [`StudyLoop`] to render it a bar at a time.
///
/// # Errors
///
/// As [`StudyLoop::new`] (invalid energy, bars or sample rate).
///
/// ```
/// use gooz_synth::{StudyError, study_loop};
///
/// let calm = study_loop(0.0, 3, 1, 22_050)?;
/// assert!(calm.iter().all(|s| s.is_finite() && s.abs() < 0.708)); // < −3 dBFS
/// assert_eq!(study_loop(0.5, 3, 1, 0), Err(StudyError::InvalidSampleRate));
/// # Ok::<(), StudyError>(())
/// ```
pub fn study_loop(
    energy: f32,
    seed: u64,
    bars: u32,
    sample_rate: u32,
) -> Result<Vec<f32>, StudyError> {
    StudyLoop::new(energy, seed, bars, sample_rate)?.finish()
}

/// [`study_loop`] in a `style` (minimal techno, chill cumbia, …) with the
/// kick at `kick` (off, soft, normal); same length rule, loudness, seam and
/// determinism. `study_loop_styled(Lofi, e, Normal, …)` is bit-identical to
/// [`study_loop`] (SPEC-0070 AC1).
///
/// # Errors
///
/// As [`StudyLoop::new`].
///
/// ```
/// use gooz_synth::{KickLevel, StudyError, StudyStyle, study_loop_styled};
///
/// let techno = study_loop_styled(StudyStyle::MinimalTechno, 0.3, KickLevel::Soft, 1, 2, 22_050)?;
/// assert!(techno.iter().all(|s| s.is_finite()));
/// assert_eq!(
///     study_loop_styled(StudyStyle::Lofi, 1.5, KickLevel::Off, 1, 2, 22_050),
///     Err(StudyError::InvalidEnergy)
/// );
/// # Ok::<(), StudyError>(())
/// ```
pub fn study_loop_styled(
    style: StudyStyle,
    energy: f32,
    kick: KickLevel,
    seed: u64,
    bars: u32,
    sample_rate: u32,
) -> Result<Vec<f32>, StudyError> {
    StudyLoop::new_styled(style, energy, kick, seed, bars, sample_rate)?.finish()
}
