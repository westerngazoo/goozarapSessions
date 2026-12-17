//! [`StudyStyle`] and [`KickLevel`] — what makes one study loop techno and
//! another cumbia is a small table, not new control flow (R-0070 / SPEC-0070).
//!
//! Rhythm lanes are Euclidean rhythms `E(k, 16)` (Toussaint 2005, "The
//! Euclidean Algorithm Generates Traditional Musical Rhythms"); the minimal
//! techno kick is `E(4,16)`, four on the floor, and the cumbia kick `E(2,16)`,
//! beats one and three.

use super::knobs::StudyKnobs;

/// The genre a study loop is built as.
///
/// ```
/// use gooz_synth::StudyStyle;
///
/// assert_ne!(StudyStyle::Lofi, StudyStyle::MinimalTechno);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StudyStyle {
    /// The R-0057 lofi bed (the default).
    Lofi,
    /// Repetitive and chill: four on the floor, off-beat hats, a stab.
    MinimalTechno,
    /// A slow, soft cumbia: kick on one and three, a shaker, root-fifth bass.
    CumbiaChill,
}

/// How present the kick is.
///
/// ```
/// use gooz_synth::KickLevel;
///
/// assert_ne!(KickLevel::Off, KickLevel::Soft);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum KickLevel {
    /// No kick.
    Off,
    /// A rounded kick: the same thump with a 10 ms fade-in, at most 60 % of the
    /// normal peak.
    Soft,
    /// The R-0057 kick.
    Normal,
}

/// A Euclidean lane: `onsets` over 16 steps, rotated by `rotate`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Lane {
    pub onsets: u32,
    pub rotate: i64,
}

/// One bass note per bar slot: (step, on the fifth?, length in sixteenths).
pub(super) type BassNotes = &'static [(u32, bool, f64)];

/// What a style fixes beyond the «calma ↔ energía» knobs.
#[derive(Debug, Clone, Copy)]
pub(super) struct Shape {
    pub kick: Lane,
    /// `None`: no snare.
    pub snare: Option<Lane>,
    pub hat: Lane,
    /// The bass pattern; `None` keeps the energy-driven lofi one.
    pub bass: Option<BassNotes>,
    /// Steps where the chord is struck; `None` keeps the energy-driven lofi hits.
    pub chord_steps: Option<&'static [u32]>,
}

/// Lofi: lanes as R-0057 had them (the kick's onsets follow the knobs).
const LOFI: Shape = Shape {
    kick: Lane {
        onsets: 0,
        rotate: 0,
    },
    snare: Some(Lane {
        onsets: 2,
        rotate: 4,
    }),
    hat: Lane {
        onsets: 0,
        rotate: 2,
    },
    bass: None,
    chord_steps: None,
};

const TECHNO_BASS: BassNotes = &[
    (0, false, 3.0),
    (4, false, 3.0),
    (8, false, 3.0),
    (12, false, 3.0),
];
const CUMBIA_BASS: BassNotes = &[
    (0, false, 3.0),
    (4, true, 3.0),
    (8, false, 3.0),
    (14, true, 2.0),
];

const TECHNO: Shape = Shape {
    kick: Lane {
        onsets: 4,
        rotate: 0,
    },
    snare: None,
    hat: Lane {
        onsets: 4,
        rotate: 2,
    },
    bass: Some(TECHNO_BASS),
    chord_steps: Some(&[4]),
};

const CUMBIA: Shape = Shape {
    kick: Lane {
        onsets: 2,
        rotate: 0,
    },
    snare: Some(Lane {
        onsets: 2,
        rotate: 4,
    }),
    hat: Lane {
        onsets: 8,
        rotate: 1,
    },
    bass: Some(CUMBIA_BASS),
    chord_steps: Some(&[6, 14]),
};

/// Per style: tempo, swing, chord tension, melody notes at energía and the
/// master brightness, each as (calma, energía).
struct Ranges {
    bpm: (f64, f64),
    swing: (f64, f64),
    complexity: (f64, f64),
    melody_max: f64,
    brightness: (f64, f64),
}

const TECHNO_RANGES: Ranges = Ranges {
    bpm: (118.0, 124.0),
    swing: (0.5, 0.5),
    complexity: (4.5, 6.0),
    melody_max: 2.0,
    brightness: (2_000.0, 3_600.0),
};

const CUMBIA_RANGES: Ranges = Ranges {
    bpm: (88.0, 96.0),
    swing: (0.53, 0.52),
    complexity: (5.0, 7.0),
    melody_max: 3.0,
    brightness: (2_400.0, 4_000.0),
};

impl StudyStyle {
    /// The style's fixed rhythm and arrangement.
    pub(super) fn shape(self) -> Shape {
        match self {
            StudyStyle::Lofi => LOFI,
            StudyStyle::MinimalTechno => TECHNO,
            StudyStyle::CumbiaChill => CUMBIA,
        }
    }

    /// Moves `knobs` (the lofi mapping at `energy`) to this style's ranges.
    /// Lofi leaves them as they are.
    pub(super) fn apply(self, knobs: &mut StudyKnobs, energy: f64) {
        let r = match self {
            StudyStyle::Lofi => return,
            StudyStyle::MinimalTechno => &TECHNO_RANGES,
            StudyStyle::CumbiaChill => &CUMBIA_RANGES,
        };
        let lerp = |(calm, busy): (f64, f64)| calm + (busy - calm) * energy;
        knobs.bpm = lerp(r.bpm);
        knobs.swing = lerp(r.swing);
        knobs.max_complexity = lerp(r.complexity);
        knobs.melody_notes = (r.melody_max * energy).floor() as u32;
        knobs.brightness_hz = lerp(r.brightness);
        let shape = self.shape();
        knobs.kick_onsets = shape.kick.onsets;
        knobs.hat_onsets = shape.hat.onsets;
        if let Some(bass) = shape.bass {
            knobs.bass_notes = bass.len() as u32;
        }
        if let Some(steps) = shape.chord_steps {
            knobs.chord_hits = steps.len() as u32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gooz_ratio::Pattern;

    fn kick_onsets(style: StudyStyle) -> Vec<usize> {
        let k = style.shape().kick;
        Pattern::euclidean(k.onsets, 16)
            .expect("valid")
            .rotate(k.rotate)
            .onsets()
    }

    #[test]
    fn techno_has_four_kick_onsets_per_bar_on_the_beat() {
        assert_eq!(kick_onsets(StudyStyle::MinimalTechno), vec![0, 4, 8, 12]);
    }

    #[test]
    fn techno_hats_are_the_off_beat() {
        let h = StudyStyle::MinimalTechno.shape().hat;
        let hat = Pattern::euclidean(h.onsets, 16)
            .expect("valid")
            .rotate(h.rotate);
        assert_eq!(hat.onsets(), vec![2, 6, 10, 14]);
    }

    #[test]
    fn cumbia_kicks_on_one_and_three_and_shakes_on_the_odd_steps() {
        assert_eq!(kick_onsets(StudyStyle::CumbiaChill), vec![0, 8]);
        let h = StudyStyle::CumbiaChill.shape().hat;
        let shaker = Pattern::euclidean(h.onsets, 16)
            .expect("valid")
            .rotate(h.rotate);
        assert_eq!(shaker.onsets(), (1..16).step_by(2).collect::<Vec<_>>());
    }

    #[test]
    fn tempo_stays_in_each_styles_range() {
        for (style, lo, hi) in [
            (StudyStyle::MinimalTechno, 118.0, 124.0),
            (StudyStyle::CumbiaChill, 88.0, 96.0),
        ] {
            for e in [0.0f32, 0.3, 1.0] {
                let k = StudyKnobs::for_style(style, e).expect("valid energy");
                assert!(k.bpm >= lo && k.bpm <= hi, "{style:?} {e}: {}", k.bpm);
            }
        }
    }
}
