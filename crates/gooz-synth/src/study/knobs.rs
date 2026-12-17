//! [`StudyKnobs`] — the «calma ↔ energía» mapping table as code
//! (R-0057 §3, SPEC-0057 §2.7).

use crate::study::error::StudyError;
use crate::study::style::StudyStyle;

/// Tempo at calma and at energía, BPM.
const BPM: (f64, f64) = (68.0, 86.0);
/// Swing fraction at calma and at energía: lazier when calm.
const SWING: (f64, f64) = (0.58, 0.55);
/// Highest chord-tone Tenney height `log₂(n·d)` at calma and at energía.
const MAX_COMPLEXITY: (f64, f64) = (5.0, 8.0);
/// Hi-hat onsets per 16-step bar at calma and at energía (rounded between).
const HAT_ONSETS: (f64, f64) = (4.0, 10.0);
/// Master low-pass cutoff at calma and at energía, Hz.
const BRIGHTNESS_HZ: (f64, f64) = (2_400.0, 4_200.0);
/// Seconds between strummed chord tones at calma and at energía.
const STRUM_SECS: (f64, f64) = (0.035, 0.020);
/// Kick, snare and hat levels at calma and at energía.
const DRUM_LEVELS: [(f64, f64); 3] = [(0.55, 0.75), (0.22, 0.38), (0.10, 0.16)];
/// Kick onsets below and from [`KICK_STEP_ENERGY`].
const KICK_ONSETS: (u32, u32) = (2, 3);
const KICK_STEP_ENERGY: f64 = 0.5;
/// Chord hits per bar below and from [`CHORD_STEP_ENERGY`].
const CHORD_HITS: (u32, u32) = (1, 2);
const CHORD_STEP_ENERGY: f64 = 0.75;
/// Melody notes per bar: `floor(MELODY_MAX · e)`.
const MELODY_MAX: f64 = 3.0;
/// Bass notes per bar: `1 + round(BASS_EXTRA · e)`.
const BASS_EXTRA: f64 = 2.0;

/// Every musical parameter the «calma ↔ energía» control moves, for one
/// energy `e ∈ [0, 1]` (SPEC-0057 §2.7):
///
/// | Field | Formula | 0 · 0.5 · 1 |
/// |---|---|---|
/// | `bpm` | `68 + 18e` | 68 · 77 · 86 |
/// | `swing` | `0.58 − 0.03e` | 0.58 · 0.565 · 0.55 |
/// | `max_complexity` | `5 + 3e` | 5 · 6.5 · 8 |
/// | `kick_onsets` | `2` if `e < 0.5`, else `3` | 2 · 3 · 3 |
/// | `hat_onsets` | `round(4 + 6e)` | 4 · 7 · 10 |
/// | `chord_hits` | `1` if `e < 0.75`, else `2` | 1 · 1 · 2 |
/// | `melody_notes` | `floor(3e)` | 0 · 1 · 3 |
/// | `bass_notes` | `1 + round(2e)` | 1 · 2 · 3 |
/// | `brightness_hz` | `2400 + 1800e` | 2400 · 3300 · 4200 |
/// | `strum_secs` | `0.035 − 0.015e` | 0.035 · 0.0275 · 0.020 |
///
/// ```
/// use gooz_synth::StudyKnobs;
///
/// let calm = StudyKnobs::for_energy(0.0)?;
/// assert_eq!((calm.bpm, calm.kick_onsets, calm.hat_onsets), (68.0, 2, 4));
/// let busy = StudyKnobs::for_energy(1.0)?;
/// assert_eq!((busy.bpm, busy.melody_notes, busy.brightness_hz), (86.0, 3, 4_200.0));
/// # Ok::<(), gooz_synth::StudyError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StudyKnobs {
    /// Tempo, beats per minute (4/4).
    pub bpm: f64,
    /// Where each off-beat sixteenth lands inside its eighth (see
    /// [`gooz_ratio::Swing`]): 0.5 is straight, 0.58 lazy.
    pub swing: f64,
    /// The tension: the highest Tenney height a chord tone may have.
    pub max_complexity: f64,
    /// Kick onsets per bar, `E(k, 16)`.
    pub kick_onsets: u32,
    /// Hi-hat onsets per bar, `E(k, 16)`.
    pub hat_onsets: u32,
    /// Chord hits per bar (1: one strum; 2: a push on the «and» of 3).
    pub chord_hits: u32,
    /// Melody notes per bar.
    pub melody_notes: u32,
    /// Bass notes per bar (1: root held; 2: root and pickup; 3: root, fifth,
    /// pickup).
    pub bass_notes: u32,
    /// Brightness: the master low-pass cutoff (18 dB/oct), Hz.
    pub brightness_hz: f64,
    /// Seconds between the tones of a strummed chord: tighter with energy.
    pub strum_secs: f64,
    /// Kick, snare and hi-hat levels before the master chain.
    pub drum_levels: [f32; 3],
}

impl StudyKnobs {
    /// The knobs for `energy`.
    ///
    /// # Errors
    ///
    /// [`StudyError::InvalidEnergy`] if `energy` is NaN, infinite, or outside
    /// `[0, 1]` — it is never clamped, so a caller's bug stays visible.
    ///
    /// ```
    /// use gooz_synth::{StudyError, StudyKnobs};
    ///
    /// assert_eq!(StudyKnobs::for_energy(1.5), Err(StudyError::InvalidEnergy));
    /// ```
    pub fn for_energy(energy: f32) -> Result<StudyKnobs, StudyError> {
        if !(0.0..=1.0).contains(&energy) {
            return Err(StudyError::InvalidEnergy);
        }
        let e = f64::from(energy);
        let lerp = |(calm, busy): (f64, f64)| calm + (busy - calm) * e;
        let step = |(below, above): (u32, u32), at: f64| if e < at { below } else { above };
        Ok(StudyKnobs {
            bpm: lerp(BPM),
            swing: lerp(SWING),
            max_complexity: lerp(MAX_COMPLEXITY),
            kick_onsets: step(KICK_ONSETS, KICK_STEP_ENERGY),
            hat_onsets: lerp(HAT_ONSETS).round() as u32,
            chord_hits: step(CHORD_HITS, CHORD_STEP_ENERGY),
            melody_notes: (MELODY_MAX * e).floor() as u32,
            bass_notes: 1 + (BASS_EXTRA * e).round() as u32,
            brightness_hz: lerp(BRIGHTNESS_HZ),
            strum_secs: lerp(STRUM_SECS),
            drum_levels: DRUM_LEVELS.map(|range| lerp(range) as f32),
        })
    }

    /// The knobs for `energy` in `style`: the lofi mapping, moved to the
    /// style's tempo, swing, tension, melody density and brightness, with the
    /// style's own kick, hat and bass counts (SPEC-0070 §2). `Lofi` is exactly
    /// [`StudyKnobs::for_energy`].
    ///
    /// # Errors
    ///
    /// [`StudyError::InvalidEnergy`], as [`StudyKnobs::for_energy`].
    ///
    /// ```
    /// use gooz_synth::{StudyKnobs, StudyStyle};
    ///
    /// let techno = StudyKnobs::for_style(StudyStyle::MinimalTechno, 0.0)?;
    /// assert_eq!((techno.bpm, techno.kick_onsets), (118.0, 4));
    /// assert_eq!(
    ///     StudyKnobs::for_style(StudyStyle::Lofi, 0.5)?,
    ///     StudyKnobs::for_energy(0.5)?
    /// );
    /// assert!(StudyKnobs::for_style(StudyStyle::CumbiaChill, 2.0).is_err());
    /// # Ok::<(), gooz_synth::StudyError>(())
    /// ```
    pub fn for_style(style: StudyStyle, energy: f32) -> Result<StudyKnobs, StudyError> {
        let mut knobs = StudyKnobs::for_energy(energy)?;
        style.apply(&mut knobs, f64::from(energy));
        Ok(knobs)
    }
}
