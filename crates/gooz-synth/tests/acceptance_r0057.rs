//! R-0057 acceptance tests in `gooz-synth`, realized by SPEC-0057: the one-shot
//! drum hit (§2.6, AC8) and the study loop (§2.7–§2.9, AC1–AC7, AC9).
//!
//! Spectra are measured with a Welch average of Hann-windowed frames through a
//! radix-2 FFT written here (Cooley–Tukey), so the measurement shares no code
//! with what it measures and the crate gains no dev-dependency.

use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

use gooz_ratio::{Pattern, Tempo};
use gooz_synth::{
    BeatVoice, DrumKind, MAX_BARS, MAX_SAMPLE_RATE, MIN_SAMPLE_RATE, StudyError, StudyKnobs,
    StudyLoop, render_beat, render_hit, study_loop,
};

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

// --- the study loop: shared renders -----------------------------------------

/// Akademos' rate (R-0125 P7).
const RATE: u32 = 22_050;
const BARS: u32 = 4;
const ENERGIES: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const SEEDS: [u64; 3] = [1, 2, 3];
/// −3 dBFS, R-0125's peak budget.
const PEAK_BUDGET: f32 = 0.707_945_8;

struct Render {
    energy: f32,
    seed: u64,
    audio: Vec<f32>,
}

/// Every energy × seed at 4 bars and 22.05 kHz, rendered once for all tests.
fn renders() -> &'static [Render] {
    static RENDERS: OnceLock<Vec<Render>> = OnceLock::new();
    RENDERS.get_or_init(|| {
        let mut out = Vec::new();
        for energy in ENERGIES {
            for seed in SEEDS {
                let audio = study_loop(energy, seed, BARS, RATE).expect("valid inputs");
                out.push(Render {
                    energy,
                    seed,
                    audio,
                });
            }
        }
        out
    })
}

fn knobs(energy: f32) -> StudyKnobs {
    StudyKnobs::for_energy(energy).expect("energy in range")
}

/// AC1's formula, computed from the published tempo.
fn expected_len(energy: f32, bars: u32, rate: u32) -> usize {
    let bar_secs = 4.0 * 60.0 / knobs(energy).bpm;
    (bar_secs * f64::from(bars) * f64::from(rate)).round() as usize
}

fn peak(buf: &[f32]) -> f32 {
    buf.iter().fold(0.0f32, |m, x| m.max(x.abs()))
}

fn rms_db(buf: &[f32]) -> f64 {
    let power = buf.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>() / buf.len() as f64;
    10.0 * power.log10()
}

/// In-place iterative radix-2 FFT (Cooley–Tukey); `re.len()` is a power of 2.
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let angle = -TAU / len as f64;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (w_re, w_im) = ((angle * k as f64).cos(), (angle * k as f64).sin());
                let (a, b) = (start + k, start + k + len / 2);
                let t_re = re[b] * w_re - im[b] * w_im;
                let t_im = re[b] * w_im + im[b] * w_re;
                re[b] = re[a] - t_re;
                im[b] = im[a] - t_im;
                re[a] += t_re;
                im[a] += t_im;
            }
        }
        len <<= 1;
    }
}

const FRAME: usize = 4_096;

/// Welch power spectrum: Hann frames of 4096, hop 2048, powers summed; bin `k`
/// is `k · rate / 4096` Hz, for `k` in `0..=2048`.
fn power_spectrum(buf: &[f32]) -> Vec<f64> {
    let hann: Vec<f64> = (0..FRAME)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / FRAME as f64).cos())
        .collect();
    let mut power = vec![0.0; FRAME / 2 + 1];
    for start in (0..buf.len().saturating_sub(FRAME)).step_by(FRAME / 2) {
        let mut re: Vec<f64> = buf[start..start + FRAME]
            .iter()
            .zip(&hann)
            .map(|(&x, w)| f64::from(x) * w)
            .collect();
        let mut im = vec![0.0; FRAME];
        fft(&mut re, &mut im);
        for (k, p) in power.iter_mut().enumerate() {
            *p += re[k] * re[k] + im[k] * im[k];
        }
    }
    power
}

fn bin_hz(k: usize, rate: u32) -> f64 {
    k as f64 * f64::from(rate) / FRAME as f64
}

/// Energy at or above `hz` relative to the total, in dB.
fn energy_above_db(buf: &[f32], hz: f64, rate: u32) -> f64 {
    let power = power_spectrum(buf);
    let total: f64 = power.iter().sum();
    let high: f64 = power
        .iter()
        .enumerate()
        .filter(|&(k, _)| bin_hz(k, rate) >= hz)
        .map(|(_, p)| p)
        .sum();
    10.0 * (high / total).log10()
}

/// The largest jump between neighbouring samples inside the loop.
fn largest_inner_step(buf: &[f32]) -> f32 {
    buf.windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

// --- AC1 — exact length -------------------------------------------------------

#[test]
fn ac1_a_loop_is_exactly_its_bars_long() {
    for energy in [0.0, 0.5, 1.0] {
        for bars in [1, 4, 8, MAX_BARS] {
            for rate in [RATE, 44_100] {
                let lp = StudyLoop::new(energy, 9, bars, rate).expect("valid");
                assert_eq!(
                    lp.samples(),
                    expected_len(energy, bars, rate),
                    "{energy} {bars} {rate}"
                );
            }
        }
    }
    for render in renders() {
        assert_eq!(render.audio.len(), expected_len(render.energy, BARS, RATE));
    }
    let one = study_loop(1.0, 4, 1, 44_100).expect("valid");
    assert_eq!(one.len(), expected_len(1.0, 1, 44_100));
}

// --- AC2 — seamless -----------------------------------------------------------

#[test]
fn ac2_the_seam_is_smaller_than_the_largest_inner_step() {
    for r in renders() {
        let seam = (r.audio[0] - r.audio[r.audio.len() - 1]).abs();
        let inner = largest_inner_step(&r.audio);
        assert!(
            seam < inner,
            "energy {} seed {}: seam {seam} vs {inner}",
            r.energy,
            r.seed
        );
    }
}

// --- AC3 — finite and bounded -------------------------------------------------

#[test]
fn ac3_every_sample_is_finite_and_under_minus_3_dbfs() {
    for r in renders() {
        assert!(r.audio.iter().all(|x| x.is_finite()));
        let p = peak(&r.audio);
        assert!(
            p <= PEAK_BUDGET,
            "energy {} seed {}: peak {p}",
            r.energy,
            r.seed
        );
    }
}

#[test]
fn ac3_the_level_is_a_background_one() {
    for r in renders() {
        let level = rms_db(&r.audio);
        assert!(
            (-24.0..=-18.0).contains(&level),
            "energy {} seed {}: {level:.1} dBFS RMS",
            r.energy,
            r.seed
        );
    }
}

// --- AC4 — deterministic per seed --------------------------------------------

#[test]
fn ac4_the_same_inputs_render_the_same_bits_and_another_seed_differs() {
    let again = study_loop(0.5, 2, BARS, RATE).expect("valid");
    let cached = renders()
        .iter()
        .find(|r| r.energy == 0.5 && r.seed == 2)
        .expect("cached render");
    assert_eq!(again.len(), cached.audio.len());
    assert!(
        again
            .iter()
            .zip(&cached.audio)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    for energy in ENERGIES {
        let of = |seed: u64| {
            &renders()
                .iter()
                .find(|r| r.energy == energy && r.seed == seed)
                .expect("cached render")
                .audio
        };
        assert_ne!(of(1), of(2), "energy {energy}");
        assert_ne!(of(2), of(3), "energy {energy}");
    }
}

// --- AC5 — the mapping --------------------------------------------------------

#[test]
fn ac5_the_knobs_are_the_published_table() {
    let calm = knobs(0.0);
    let media = knobs(0.5);
    let busy = knobs(1.0);
    let row = |k: &StudyKnobs| {
        (
            k.bpm,
            k.kick_onsets,
            k.hat_onsets,
            k.chord_hits,
            k.melody_notes,
            k.bass_notes,
            k.brightness_hz,
        )
    };
    assert_eq!(row(&calm), (68.0, 2, 4, 1, 0, 1, 2_400.0));
    assert_eq!(row(&media), (77.0, 3, 7, 1, 1, 2, 3_300.0));
    assert_eq!(row(&busy), (86.0, 3, 10, 2, 3, 3, 4_200.0));
    for (k, swing, tension) in [(calm, 0.58, 5.0), (media, 0.565, 6.5), (busy, 0.55, 8.0)] {
        assert!((k.swing - swing).abs() < 1e-12, "{}", k.swing);
        assert!(
            (k.max_complexity - tension).abs() < 1e-12,
            "{}",
            k.max_complexity
        );
    }
}

/// Onsets, hits and notes per bar: everything energy makes busier.
fn density(k: &StudyKnobs) -> u32 {
    k.kick_onsets + k.hat_onsets + k.chord_hits + k.melody_notes + k.bass_notes
}

#[test]
fn ac5_energy_raises_tempo_tension_brightness_and_density() {
    let sweep: Vec<StudyKnobs> = (0..=20).map(|i| knobs(i as f32 / 20.0)).collect();
    for pair in sweep.windows(2) {
        let (lo, hi) = (&pair[0], &pair[1]);
        assert!(hi.bpm > lo.bpm);
        assert!(hi.max_complexity > lo.max_complexity);
        assert!(hi.brightness_hz > lo.brightness_hz);
        assert!(hi.swing < lo.swing, "swing straightens with energy");
        assert!(density(hi) >= density(lo));
    }
    assert!(density(&knobs(0.0)) < density(&knobs(0.5)));
    assert!(density(&knobs(0.5)) < density(&knobs(1.0)));
}

/// Brightness is heard as the share of energy above 2 kHz: the master
/// low-pass opens with energy. (The spectral centroid is not used: the sub-bass
/// dominates it and the bass pattern changes with energy.)
#[test]
fn ac5_energy_is_heard_a_shorter_loop_and_a_brighter_spectrum() {
    let lengths: Vec<usize> = ENERGIES
        .iter()
        .map(|&e| {
            renders()
                .iter()
                .find(|r| r.energy == e)
                .expect("cached")
                .audio
                .len()
        })
        .collect();
    assert!(lengths.windows(2).all(|w| w[1] < w[0]), "{lengths:?}");
    for seed in SEEDS {
        let bright: Vec<f64> = ENERGIES
            .iter()
            .map(|&e| {
                let r = renders()
                    .iter()
                    .find(|r| r.energy == e && r.seed == seed)
                    .expect("cached render");
                energy_above_db(&r.audio, 2_000.0, RATE)
            })
            .collect();
        assert!(
            bright.windows(2).all(|w| w[1] > w[0]),
            "seed {seed}: {bright:.1?} dB above 2 kHz"
        );
    }
}

// --- AC6 — spectrum and evenness ---------------------------------------------

#[test]
fn ac6_energy_above_5_khz_is_at_least_30_db_under_the_total() {
    for r in renders() {
        let high = energy_above_db(&r.audio, 5_000.0, RATE);
        assert!(
            high <= -30.0,
            "energy {} seed {}: {high:.1} dB",
            r.energy,
            r.seed
        );
    }
    for energy in [0.0, 0.5, 1.0] {
        let audio = study_loop(energy, 1, 2, 44_100).expect("valid");
        let high = energy_above_db(&audio, 5_000.0, 44_100);
        assert!(high <= -30.0, "44.1 kHz, energy {energy}: {high:.1} dB");
    }
}

#[test]
fn ac6_every_bar_is_within_2_db_of_every_other() {
    let check = |audio: &[f32], bars: u32, label: String| {
        let edge = |b: u32| (u64::from(b) * audio.len() as u64 / u64::from(bars)) as usize;
        let levels: Vec<f64> = (0..bars)
            .map(|b| rms_db(&audio[edge(b)..edge(b + 1)]))
            .collect();
        let (lo, hi) = levels
            .iter()
            .fold((f64::MAX, f64::MIN), |(lo, hi), &x| (lo.min(x), hi.max(x)));
        assert!(hi - lo <= 2.0, "{label}: per-bar RMS {levels:.1?}");
    };
    for r in renders() {
        check(
            &r.audio,
            BARS,
            format!("energy {} seed {}", r.energy, r.seed),
        );
    }
    let eight = study_loop(0.25, 5, 8, RATE).expect("valid");
    check(&eight, 8, "8 bars, energy 0.25".into());
}

// --- AC7 — incremental --------------------------------------------------------

#[test]
fn ac7_bar_by_bar_equals_one_call() {
    for (energy, seed) in [(0.0, 1), (0.75, 3)] {
        let mut lp = StudyLoop::new(energy, seed, BARS, RATE).expect("valid");
        assert_eq!((lp.bars(), lp.bars_rendered()), (BARS, 0));
        for done in 1..=BARS {
            assert_eq!(lp.render_bar(), Ok(true));
            assert_eq!(lp.bars_rendered(), done);
        }
        assert_eq!(lp.render_bar(), Ok(false), "nothing left to render");
        assert_eq!(lp.bars_rendered(), BARS);
        let sliced = lp.finish().expect("valid");
        let cached = renders()
            .iter()
            .find(|r| r.energy == energy && r.seed == seed)
            .expect("cached render");
        assert!(
            sliced
                .iter()
                .zip(&cached.audio)
                .all(|(a, b)| a.to_bits() == b.to_bits())
        );
        assert_eq!(sliced.len(), cached.audio.len());
    }
}

#[test]
fn ac7_finish_after_some_bars_renders_the_rest() {
    let mut lp = StudyLoop::new(0.5, 3, BARS, RATE).expect("valid");
    assert_eq!(lp.render_bar(), Ok(true));
    let partial = lp.finish().expect("valid");
    let cached = renders()
        .iter()
        .find(|r| r.energy == 0.5 && r.seed == 3)
        .expect("cached render");
    assert_eq!(&partial, &cached.audio);
}

#[test]
fn ac7_the_knobs_of_a_loop_are_its_energy_s() {
    let lp = StudyLoop::new(0.25, 1, 2, RATE).expect("valid");
    assert_eq!(*lp.knobs(), knobs(0.25));
}

// --- AC9 — rejected input -----------------------------------------------------

const BAD_ENERGIES: [f32; 6] = [
    f32::NAN,
    f32::INFINITY,
    f32::NEG_INFINITY,
    -0.1,
    1.1,
    -0.0001,
];

#[test]
fn ac9_a_bad_energy_is_rejected_everywhere() {
    for energy in BAD_ENERGIES {
        assert_eq!(
            StudyKnobs::for_energy(energy),
            Err(StudyError::InvalidEnergy),
            "{energy}"
        );
        assert_eq!(
            StudyLoop::new(energy, 1, 8, RATE).err(),
            Some(StudyError::InvalidEnergy),
            "{energy}"
        );
        assert_eq!(
            study_loop(energy, 1, 8, RATE),
            Err(StudyError::InvalidEnergy),
            "{energy}"
        );
    }
}

#[test]
fn ac9_a_bad_bar_count_is_rejected_everywhere() {
    for bars in [0, MAX_BARS + 1, u32::MAX] {
        assert_eq!(
            StudyLoop::new(0.5, 1, bars, RATE).err(),
            Some(StudyError::InvalidBars),
            "{bars}"
        );
        assert_eq!(
            study_loop(0.5, 1, bars, RATE),
            Err(StudyError::InvalidBars),
            "{bars}"
        );
    }
}

#[test]
fn ac9_a_bad_sample_rate_is_rejected_everywhere() {
    for rate in [
        0,
        8_000,
        MIN_SAMPLE_RATE - 1,
        MAX_SAMPLE_RATE + 1,
        1_000_000,
        u32::MAX,
    ] {
        assert_eq!(
            StudyLoop::new(0.5, 1, 8, rate).err(),
            Some(StudyError::InvalidSampleRate),
            "{rate}"
        );
        assert_eq!(
            study_loop(0.5, 1, 8, rate),
            Err(StudyError::InvalidSampleRate),
            "{rate}"
        );
    }
}

#[test]
fn ac9_the_limits_themselves_are_accepted() {
    assert!(StudyLoop::new(0.0, 0, 1, MIN_SAMPLE_RATE).is_ok());
    assert!(StudyLoop::new(1.0, u64::MAX, MAX_BARS, MAX_SAMPLE_RATE).is_ok());
    let edge = study_loop(1.0, u64::MAX, 1, MIN_SAMPLE_RATE).expect("valid");
    assert!(edge.iter().all(|x| x.is_finite()) && peak(&edge) <= PEAK_BUDGET);
}

#[test]
fn ac9_study_errors_are_displayable() {
    assert!(StudyError::InvalidEnergy.to_string().contains("[0, 1]"));
    assert!(StudyError::InvalidBars.to_string().contains("32"));
    assert!(StudyError::InvalidSampleRate.to_string().contains("16000"));
}
