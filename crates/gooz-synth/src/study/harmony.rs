//! The study loop's harmony: just-intonation progressions, keys, and chord
//! voicings filtered by Tenney height (SPEC-0057 §2.7–§2.8).

use gooz_ratio::Ratio;

use crate::study::error::StudyError;

/// A chord: its root as a ratio of the key, and whether it is minor.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Chord {
    root: (u64, u64),
    minor: bool,
}

const fn chord(num: u64, den: u64, minor: bool) -> Chord {
    Chord {
        root: (num, den),
        minor,
    }
}

/// Four-chord loops in just intonation; the seed picks one.
pub(crate) const PROGRESSIONS: [[Chord; 4]; 4] = [
    // I – vi – IV – V
    [
        chord(1, 1, false),
        chord(5, 3, true),
        chord(4, 3, false),
        chord(3, 2, false),
    ],
    // ii – V – I – vi
    [
        chord(9, 8, true),
        chord(3, 2, false),
        chord(1, 1, false),
        chord(5, 3, true),
    ],
    // I – iii – vi – IV
    [
        chord(1, 1, false),
        chord(5, 4, true),
        chord(5, 3, true),
        chord(4, 3, false),
    ],
    // vi – IV – I – V
    [
        chord(5, 3, true),
        chord(4, 3, false),
        chord(1, 1, false),
        chord(3, 2, false),
    ],
];

/// Keys the seed picks from: the tonic in Hz, low-mid (F3, G3, A3).
pub(crate) const KEYS_HZ: [f64; 3] = [174.61, 196.0, 220.0];

/// Chord tones above a major chord's root, simplest first: 1, 3/2, 5/4, the
/// harmonic seventh 7/4, the ninth 9/8, the major seventh 15/8 (Tenney heights
/// 0, 2.58, 4.32, 4.81, 6.17, 6.91).
const MAJOR: [(u64, u64); 6] = [(1, 1), (3, 2), (5, 4), (7, 4), (9, 8), (15, 8)];

/// Chord tones above a minor chord's root: 1, 3/2, 6/5, 9/8, the minor seventh
/// 9/5 (heights 0, 2.58, 4.91, 6.17, 5.49).
const MINOR: [(u64, u64); 5] = [(1, 1), (3, 2), (6, 5), (9, 8), (9, 5)];

/// Folds `hz` by octaves into `[lo, 2·lo)`. `hz` and `lo` are positive and
/// finite (every caller passes a ratio of a constant key).
pub(crate) fn fold(mut hz: f64, lo: f64) -> f64 {
    while hz >= 2.0 * lo {
        hz /= 2.0;
    }
    while hz < lo {
        hz *= 2.0;
    }
    hz
}

/// The chord root's frequency in the key `key_hz`, unfolded.
pub(crate) fn root_hz(key_hz: f64, chord: &Chord) -> Result<f64, StudyError> {
    Ok(Ratio::new(chord.root.0, chord.root.1)?.to_hz(key_hz)?)
}

/// The chord's tones, in Hz, folded into `[lo, 2·lo)` and sorted low to high,
/// keeping only tones whose Tenney height is at most `max_complexity` (the
/// smooth↔tense metric of R-0001).
pub(crate) fn voicing(
    key_hz: f64,
    chord: &Chord,
    max_complexity: f64,
    lo: f64,
) -> Result<Vec<f64>, StudyError> {
    let root = Ratio::new(chord.root.0, chord.root.1)?;
    let tones: &[(u64, u64)] = if chord.minor { &MINOR } else { &MAJOR };
    let mut hz = Vec::with_capacity(tones.len());
    for &(num, den) in tones {
        let tone = Ratio::new(num, den)?;
        if tone.complexity() <= max_complexity {
            hz.push(fold(tone.stack(root)?.to_hz(key_hz)?, lo));
        }
    }
    hz.sort_by(f64::total_cmp);
    Ok(hz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_lands_in_the_window() {
        for hz in [20.0, 55.0, 109.9, 110.0, 440.0, 3_000.0] {
            let folded = fold(hz, 55.0);
            assert!((55.0..110.0).contains(&folded), "{hz} → {folded}");
        }
    }

    #[test]
    fn calm_voicings_are_triads_with_the_harmonic_seventh_on_major_chords() {
        for progression in &PROGRESSIONS {
            for chord in progression {
                let tones = voicing(196.0, chord, 5.0, 165.0).expect("constants");
                let expected = if chord.minor { 3 } else { 4 };
                assert_eq!(tones.len(), expected, "{chord:?}");
                assert!(tones.iter().all(|hz| (165.0..330.0).contains(hz)));
            }
        }
    }

    #[test]
    fn more_tension_adds_tones() {
        for progression in &PROGRESSIONS {
            for chord in progression {
                let calm = voicing(220.0, chord, 5.0, 165.0).expect("constants");
                let tense = voicing(220.0, chord, 8.0, 165.0).expect("constants");
                assert!(tense.len() > calm.len(), "{chord:?}");
            }
        }
    }
}
