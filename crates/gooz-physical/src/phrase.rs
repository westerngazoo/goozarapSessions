//! Phrases: notes in, per-sample performance controls out (SPEC-0054 §Phrase).
//!
//! A validated phrase becomes a list of segments. The [`Performer`] walks them
//! one sample at a time and hands the instrument three smoothly moving
//! controls: the pitch to tune the loop to, the effort envelope (bow or breath
//! on/off) and the dynamics. Nothing is ever stepped: pitch moves in log
//! frequency over a glide (or a 10 ms finger change), effort ramps, dynamics
//! follow a 10 ms one-pole, so the waveguide never sees a discontinuity
//! (R-0054 AC7).

use gooz_ratio::Ratio;

use crate::error::{Field, PhysicalError};

/// Highest accepted sample rate, in Hz (mirrors `gooz-dsp`, SPEC-0038).
pub const MAX_SAMPLE_RATE: u32 = 192_000;
/// Longest accepted phrase, in seconds (60 minutes).
pub const MAX_PHRASE_SECS: f64 = 3600.0;

/// Silence rendered after the last note so the string or bore can ring out, in seconds.
pub(crate) const TAIL_SECS: f64 = 0.35;
/// Effort release after a non-legato note, in seconds.
const RELEASE_SECS: f64 = 0.10;
/// Minimum pitch transition (a finger change) when a note has no glide, in seconds.
const FINGER_SECS: f64 = 0.010;
/// A note that starts within this long after the previous one ends is legato, in seconds.
const LEGATO_SECS: f64 = 0.001;
/// Time constant of the dynamics smoother, in seconds.
const DYNAMICS_TAU_SECS: f64 = 0.010;

/// A note's pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pitch {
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

/// One note of a monophonic phrase.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    /// The pitch.
    pub pitch: Pitch,
    /// When the note starts, in seconds from the start of the phrase.
    pub start_secs: f64,
    /// How long it lasts, in seconds.
    pub duration_secs: f64,
    /// Playing effort in `[0, 1]`: soft to loud, and dull to bright.
    pub dynamics: f64,
    /// Portamento into this note from the previous one, in seconds (0 = a finger change).
    pub glide_secs: f64,
}

impl Note {
    /// A note with dynamics 0.6 (mezzo-forte) and no glide. Builds the value
    /// only; the instrument's `new` validates it.
    pub fn new(pitch: Pitch, start_secs: f64, duration_secs: f64) -> Note {
        Note {
            pitch,
            start_secs,
            duration_secs,
            dynamics: 0.6,
            glide_secs: 0.0,
        }
    }
}

/// Vibrato: the player rocks the finger (or the breath), modulating the
/// loop length — `f · 2^(depth · sin(2π · rate · t) · w(t) / 1200)`, with `w`
/// ramping from 0 to 1 over `onset_secs` after each non-legato note start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vibrato {
    /// Rate in Hz, `[0, 12]`.
    pub rate_hz: f64,
    /// Depth in cents either side, `[0, 100]`; 0 disables vibrato.
    pub depth_cents: f64,
    /// Time for the vibrato to bloom after a note starts, in seconds, `[0, 5]`.
    pub onset_secs: f64,
}

impl Vibrato {
    /// No vibrato at all.
    pub const OFF: Vibrato = Vibrato {
        rate_hz: 0.0,
        depth_cents: 0.0,
        onset_secs: 0.0,
    };
}

/// A validated note, in frames.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Segment {
    start: u64,
    end: u64,
    hz: f64,
    dynamics: f64,
    glide: u64,
    /// This note starts right where the previous one ends: keep playing through.
    legato: bool,
    /// Lift the bow (or stop blowing) at this note's end: the next note is not legato.
    release_at_end: bool,
}

/// Rejects a sample rate of 0 or above [`MAX_SAMPLE_RATE`].
pub(crate) fn check_sample_rate(sample_rate: u32) -> Result<(), PhysicalError> {
    if sample_rate == 0 || sample_rate > MAX_SAMPLE_RATE {
        return Err(PhysicalError::InvalidSampleRate(sample_rate));
    }
    Ok(())
}

/// Rejects an empty phrase and the first non-finite note field.
pub(crate) fn check_notes_finite(phrase: &[Note]) -> Result<(), PhysicalError> {
    if phrase.is_empty() {
        return Err(PhysicalError::EmptyPhrase);
    }
    for (i, n) in phrase.iter().enumerate() {
        let pitch = match n.pitch {
            Pitch::Hz(hz) => hz,
            Pitch::Ratio { root_hz, .. } => root_hz,
        };
        let checks = [
            (pitch, Field::Pitch),
            (n.start_secs, Field::Start),
            (n.duration_secs, Field::Duration),
            (n.dynamics, Field::Dynamics),
            (n.glide_secs, Field::Glide),
        ];
        if let Some(&(_, field)) = checks.iter().find(|(v, _)| !v.is_finite()) {
            return Err(PhysicalError::NonFinite {
                note: Some(i),
                field,
            });
        }
    }
    Ok(())
}

/// Rejects the first non-finite instrument parameter.
pub(crate) fn check_params_finite(values: &[(f64, Field)]) -> Result<(), PhysicalError> {
    match values.iter().find(|(v, _)| !v.is_finite()) {
        Some(&(_, field)) => Err(PhysicalError::NonFinite { note: None, field }),
        None => Ok(()),
    }
}

/// Rejects a vibrato outside its documented ranges.
pub(crate) fn check_vibrato(v: &Vibrato) -> Result<(), PhysicalError> {
    if !(0.0..=12.0).contains(&v.rate_hz) {
        return Err(PhysicalError::ParamOutOfRange(Field::VibratoRate));
    }
    if !(0.0..=100.0).contains(&v.depth_cents) {
        return Err(PhysicalError::ParamOutOfRange(Field::VibratoDepth));
    }
    if !(0.0..=5.0).contains(&v.onset_secs) {
        return Err(PhysicalError::ParamOutOfRange(Field::VibratoOnset));
    }
    Ok(())
}

/// The vibrato's finite-value checks, for [`check_params_finite`].
pub(crate) fn vibrato_fields(v: &Vibrato) -> [(f64, Field); 3] {
    [
        (v.rate_hz, Field::VibratoRate),
        (v.depth_cents, Field::VibratoDepth),
        (v.onset_secs, Field::VibratoOnset),
    ]
}

/// Validates the notes (already known finite) against the instrument's
/// range `[lo, hi]` Hz and turns them into frame segments. Order of checks:
/// ratio, range, timing, overlap, length, dynamics, glide (SPEC-0054 §Validation).
pub(crate) fn segments(
    phrase: &[Note],
    (lo, hi): (f64, f64),
    sample_rate: u32,
) -> Result<Vec<Segment>, PhysicalError> {
    let sr = f64::from(sample_rate);
    let mut hz = Vec::with_capacity(phrase.len());
    for (i, n) in phrase.iter().enumerate() {
        let f = match n.pitch {
            Pitch::Hz(f) => f,
            Pitch::Ratio { ratio, root_hz } => {
                ratio.to_hz(root_hz).map_err(PhysicalError::Ratio)?
            }
        };
        if !(lo..=hi).contains(&f) {
            return Err(PhysicalError::PitchOutOfRange {
                note: i,
                hz: f,
                lo,
                hi,
            });
        }
        hz.push(f);
    }
    for (i, n) in phrase.iter().enumerate() {
        if n.start_secs < 0.0 || n.duration_secs <= 0.0 {
            return Err(PhysicalError::BadTiming { note: i });
        }
    }
    for i in 1..phrase.len() {
        let prev_end = phrase[i - 1].start_secs + phrase[i - 1].duration_secs;
        if phrase[i].start_secs < prev_end - 1e-9 {
            return Err(PhysicalError::Overlap { note: i });
        }
    }
    let end = phrase
        .iter()
        .map(|n| n.start_secs + n.duration_secs)
        .fold(0.0, f64::max);
    if end > MAX_PHRASE_SECS {
        return Err(PhysicalError::TooLong(end));
    }
    for (i, n) in phrase.iter().enumerate() {
        if !(0.0..=1.0).contains(&n.dynamics) {
            return Err(PhysicalError::DynamicsOutOfRange {
                note: i,
                value: n.dynamics,
            });
        }
    }
    for (i, n) in phrase.iter().enumerate() {
        if n.glide_secs < 0.0 || n.glide_secs > n.duration_secs {
            return Err(PhysicalError::GlideTooLong { note: i });
        }
    }

    let frames = |secs: f64| (secs * sr).round() as u64; // bounded: ≤ 3600 s × 192 kHz
    let mut segs: Vec<Segment> = phrase
        .iter()
        .zip(&hz)
        .enumerate()
        .map(|(i, (n, &f))| {
            let legato = i > 0 && {
                let prev_end = phrase[i - 1].start_secs + phrase[i - 1].duration_secs;
                n.start_secs - prev_end <= LEGATO_SECS
            };
            Segment {
                start: frames(n.start_secs),
                end: frames(n.start_secs + n.duration_secs),
                hz: f,
                dynamics: n.dynamics,
                glide: frames(n.glide_secs.max(FINGER_SECS)),
                legato,
                release_at_end: true,
            }
        })
        .collect();
    for i in 1..segs.len() {
        if segs[i].legato {
            segs[i - 1].release_at_end = false;
        }
    }
    Ok(segs)
}

/// The controls for one sample.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Controls {
    /// The pitch to tune the loop to, vibrato included, in Hz.
    pub hz: f64,
    /// The effort envelope in `[0, 1]`: 0 = bow lifted / not blowing.
    pub effort: f64,
    /// The smoothed dynamics in `[0, 1]`.
    pub dynamics: f64,
    /// True on the first sample of a non-legato note (instruments may reseed noise).
    pub onset: bool,
}

/// Walks a phrase one sample at a time. Allocation-free after construction.
#[derive(Debug, Clone)]
pub(crate) struct Performer {
    segs: Vec<Segment>,
    /// Index of the next segment to start.
    next_seg: usize,
    /// The segment currently sounding (or just released).
    cur: Option<usize>,
    sr: f64,
    n: u64,
    total: u64,
    log_f: f64,
    glide_from: f64,
    glide_to: f64,
    glide_pos: u64,
    glide_len: u64,
    effort: f64,
    effort_step: f64,
    effort_target: f64,
    dynamics: f64,
    dynamics_target: f64,
    dynamics_k: f64,
    vibrato: Vibrato,
    vib_phase: f64,
    vib_weight: f64,
}

impl Performer {
    /// Builds a performer for validated segments.
    pub(crate) fn new(segs: Vec<Segment>, vibrato: Vibrato, sample_rate: u32) -> Performer {
        let sr = f64::from(sample_rate);
        let last_end = segs.iter().map(|s| s.end).max().unwrap_or(0);
        let first_hz = segs.first().map_or(440.0, |s| s.hz);
        Performer {
            segs,
            next_seg: 0,
            cur: None,
            sr,
            n: 0,
            total: last_end + (TAIL_SECS * sr).round() as u64,
            log_f: first_hz.ln(),
            glide_from: first_hz.ln(),
            glide_to: first_hz.ln(),
            glide_pos: 0,
            glide_len: 0,
            effort: 0.0,
            effort_step: 0.0,
            effort_target: 0.0,
            dynamics: 0.0,
            dynamics_target: 0.0,
            dynamics_k: 1.0 - (-1.0 / (DYNAMICS_TAU_SECS * sr)).exp(),
            vibrato,
            vib_phase: 0.0,
            vib_weight: 0.0,
        }
    }

    /// Total frames of the performance: the last note's end plus the ring-out tail.
    pub(crate) fn total_frames(&self) -> u64 {
        self.total
    }

    /// Frames still to render.
    pub(crate) fn remaining(&self) -> u64 {
        self.total - self.n
    }

    /// Advances one sample and returns its controls.
    pub(crate) fn next(&mut self) -> Controls {
        let mut onset = false;
        if let Some(seg) = self.segs.get(self.next_seg).copied()
            && self.n >= seg.start
        {
            let target = seg.hz.ln();
            if self.cur.is_none() {
                self.log_f = target;
                self.glide_to = target;
                self.glide_len = 0;
            } else {
                self.glide_from = self.log_f;
                self.glide_to = target;
                self.glide_pos = 0;
                self.glide_len = seg.glide;
            }
            if !seg.legato {
                let attack = (0.02 + 0.08 * (1.0 - seg.dynamics)) * self.sr;
                self.effort_target = 1.0;
                self.effort_step = (1.0 - self.effort) / attack.max(1.0);
                self.vib_weight = 0.0;
                onset = true;
            }
            self.dynamics_target = seg.dynamics;
            self.cur = Some(self.next_seg);
            self.next_seg += 1;
        }
        if let Some(c) = self.cur {
            let seg = self.segs[c];
            if self.n == seg.end && seg.release_at_end {
                self.effort_target = 0.0;
                self.effort_step = -self.effort / (RELEASE_SECS * self.sr);
            }
        }

        self.effort += self.effort_step;
        if (self.effort_step > 0.0 && self.effort >= self.effort_target)
            || (self.effort_step < 0.0 && self.effort <= self.effort_target)
        {
            self.effort = self.effort_target;
            self.effort_step = 0.0;
        }
        self.dynamics += self.dynamics_k * (self.dynamics_target - self.dynamics);

        if self.glide_pos < self.glide_len {
            let x = self.glide_pos as f64 / self.glide_len as f64;
            self.log_f = self.glide_from + (self.glide_to - self.glide_from) * x;
            self.glide_pos += 1;
        } else {
            self.log_f = self.glide_to;
        }

        let v = self.vibrato;
        let mut hz = self.log_f.exp();
        if v.depth_cents > 0.0 && v.rate_hz > 0.0 {
            let w_step = if v.onset_secs > 0.0 {
                1.0 / (v.onset_secs * self.sr)
            } else {
                1.0
            };
            self.vib_weight = (self.vib_weight + w_step).min(1.0);
            self.vib_phase += v.rate_hz / self.sr;
            self.vib_phase -= self.vib_phase.floor();
            let cents =
                v.depth_cents * (std::f64::consts::TAU * self.vib_phase).sin() * self.vib_weight;
            hz *= (cents / 1200.0).exp2();
        }
        self.n += 1;
        Controls {
            hz,
            effort: self.effort,
            dynamics: self.dynamics,
            onset,
        }
    }
}
