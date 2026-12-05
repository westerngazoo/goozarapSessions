//! R-0057 acceptance tests in `gooz-synth`, realized by SPEC-0057: the one-shot
//! drum hit (§2.6, AC8).

use gooz_ratio::{Pattern, Tempo};
use gooz_synth::{BeatVoice, DrumKind, render_beat, render_hit};

const KINDS: [DrumKind; 3] = [DrumKind::Kick, DrumKind::Snare, DrumKind::HiHat];

// --- render_hit (AC8) -------------------------------------------------------

#[test]
fn ac8_a_hit_is_what_render_beat_places() {
    let tempo = Tempo::new(60.0, 4.0).expect("valid tempo");
    for kind in KINDS {
        let hit = render_hit(kind, 44_100);
        let voice = BeatVoice {
            kind,
            pattern: Pattern::euclidean(1, 16).expect("valid E(1, 16)"),
            level: 1.0,
        };
        let bar = render_beat(&[voice], &tempo, 1, 44_100);
        // render_beat peak-normalises; undo it with the same f32 gain.
        let peak = hit.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        let gain = 1.0 / peak;
        assert!(bar.len() > hit.len());
        for (i, (&placed, &alone)) in bar.iter().zip(&hit).enumerate() {
            assert_eq!(placed.to_bits(), (alone * gain).to_bits(), "{kind:?} {i}");
        }
        assert!(bar[hit.len()..].iter().all(|&x| x == 0.0), "{kind:?} tail");
    }
}

#[test]
fn ac8_hits_have_their_lengths_and_stay_in_full_scale() {
    for (kind, secs) in [
        (DrumKind::Kick, 0.20),
        (DrumKind::Snare, 0.15),
        (DrumKind::HiHat, 0.05),
    ] {
        for rate in [16_000u32, 22_050, 48_000] {
            let hit = render_hit(kind, rate);
            let expected = (secs * f64::from(rate)).round() as usize;
            assert_eq!(hit.len(), expected, "{kind:?} at {rate}");
            assert!(hit.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
            assert_eq!(hit, render_hit(kind, rate), "deterministic");
        }
    }
}

#[test]
fn ac8_a_hit_at_a_zero_sample_rate_is_empty() {
    for kind in KINDS {
        assert!(render_hit(kind, 0).is_empty(), "{kind:?}");
    }
}
