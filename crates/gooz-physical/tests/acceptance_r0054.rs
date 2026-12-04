//! R-0054 acceptance tests — physical-model instruments (SPEC-0054 §6).
//!
//! Everything is measured, never assumed: pitches by a Hann-windowed,
//! zero-padded FFT with Gaussian peak interpolation; partial amplitudes as the
//! peak magnitude near `k·f0`; brightness as the spectral centroid.

use std::f64::consts::PI;

use gooz_physical::{
    BowedParams, BowedString, CLARINET_RANGE, Clarinet, ClarinetParams, Field, Note, PhysicalError,
    Pitch, Ratio, RatioError, StringPreset, Vibrato, Voice,
};
use rustfft::FftPlanner;
use rustfft::num_complex::Complex;

const SR: u32 = 48_000;
/// AC1 / AC2 / AC8 tuning tolerance, in cents.
const TOL_CENTS: f64 = 3.0;

// ---------------------------------------------------------------- helpers

fn hz(f: f64) -> Pitch {
    Pitch::Hz(f)
}

fn ratio(n: u64, d: u64, root_hz: f64) -> Pitch {
    Pitch::Ratio {
        ratio: Ratio::new(n, d).expect("non-zero ratio"),
        root_hz,
    }
}

fn note(pitch: Pitch, start: f64, dur: f64, dynamics: f64) -> Note {
    Note {
        pitch,
        start_secs: start,
        duration_secs: dur,
        dynamics,
        glide_secs: 0.0,
    }
}

fn cents(a: f64, b: f64) -> f64 {
    1200.0 * (a / b).log2()
}

fn bowed(preset: StringPreset) -> BowedParams {
    let mut p = BowedParams::new(preset);
    p.vibrato = Vibrato::OFF;
    p
}

fn clarinet() -> ClarinetParams {
    let mut p = ClarinetParams::new();
    p.vibrato = Vibrato::OFF;
    p
}

/// Pulls every block out of a voice, as a writer would.
fn render(v: &mut dyn Voice) -> Vec<f32> {
    let total = v.total_frames() as usize;
    let mut out = Vec::with_capacity(total);
    let mut block = vec![0.0f32; 4096];
    loop {
        let n = v.fill(&mut block);
        if n == 0 {
            break;
        }
        out.extend_from_slice(&block[..n]);
    }
    assert_eq!(out.len(), total, "fill must produce total_frames");
    out
}

fn render_bowed(phrase: &[Note], p: &BowedParams, sr: u32) -> Vec<f32> {
    render(&mut BowedString::new(phrase, p, sr).expect("valid phrase"))
}

fn render_clarinet(phrase: &[Note], p: &ClarinetParams, sr: u32) -> Vec<f32> {
    render(&mut Clarinet::new(phrase, p, sr).expect("valid phrase"))
}

/// Magnitude spectrum of `signal[start..start+len]`, Hann-windowed, zero-padded to `pad` samples.
fn spectrum(signal: &[f32], sr: u32, start_secs: f64, len_secs: f64, pad: usize) -> Vec<f64> {
    let start = (start_secs * f64::from(sr)) as usize;
    let len = (len_secs * f64::from(sr)) as usize;
    assert!(
        start + len <= signal.len(),
        "window must lie inside the signal"
    );
    let mut buf: Vec<Complex<f64>> = (0..pad)
        .map(|i| {
            if i < len {
                let w = 0.5 - 0.5 * (2.0 * PI * i as f64 / (len - 1) as f64).cos();
                Complex::new(f64::from(signal[start + i]) * w, 0.0)
            } else {
                Complex::new(0.0, 0.0)
            }
        })
        .collect();
    FftPlanner::new().plan_fft_forward(pad).process(&mut buf);
    buf[..pad / 2].iter().map(|c| c.norm()).collect()
}

/// The interpolated frequency of the strongest peak within ±100 cents of `expected_hz`.
fn peak_near(mag: &[f64], sr: u32, pad: usize, expected_hz: f64) -> f64 {
    let bin_hz = f64::from(sr) / pad as f64;
    let lo = ((expected_hz * (-100.0f64 / 1200.0).exp2()) / bin_hz) as usize;
    let hi = ((expected_hz * (100.0f64 / 1200.0).exp2()) / bin_hz).ceil() as usize;
    let k = (lo.max(1)..=hi.min(mag.len() - 2))
        .max_by(|&a, &b| mag[a].total_cmp(&mag[b]))
        .expect("band has bins");
    let (a, b, c) = (
        mag[k - 1].max(1e-30).ln(),
        mag[k].max(1e-30).ln(),
        mag[k + 1].max(1e-30).ln(),
    );
    let delta = 0.5 * (a - c) / (a - 2.0 * b + c);
    (k as f64 + delta) * bin_hz
}

/// Measured fundamental near `expected_hz` in a window.
fn pitch_at(signal: &[f32], sr: u32, start: f64, len: f64, expected_hz: f64) -> f64 {
    let pad = 1 << 19;
    peak_near(&spectrum(signal, sr, start, len, pad), sr, pad, expected_hz)
}

/// Amplitude in dB of the `k`-th partial of `f0` (peak within ±3 % of `k·f0`).
fn partial_db(mag: &[f64], sr: u32, pad: usize, f0: f64, k: usize) -> f64 {
    let bin_hz = f64::from(sr) / pad as f64;
    let centre = k as f64 * f0;
    let lo = (centre * 0.97 / bin_hz) as usize;
    let hi = (centre * 1.03 / bin_hz) as usize;
    let peak = mag[lo..=hi].iter().fold(0.0f64, |m, &x| m.max(x));
    20.0 * peak.max(1e-30).log10()
}

fn centroid(signal: &[f32], sr: u32, start: f64, len: f64) -> f64 {
    let pad = 1 << 16;
    let mag = spectrum(signal, sr, start, len, pad);
    let bin_hz = f64::from(sr) / pad as f64;
    let top = (10_000.0 / bin_hz) as usize;
    let (mut num, mut den) = (0.0, 0.0);
    for (k, &m) in mag.iter().enumerate().take(top).skip(1) {
        num += k as f64 * bin_hz * m;
        den += m;
    }
    num / den
}

fn rms_db(x: &[f32]) -> f64 {
    let ms = x.iter().map(|&v| f64::from(v) * f64::from(v)).sum::<f64>() / x.len() as f64;
    10.0 * ms.max(1e-30).log10()
}

fn max_step(x: &[f32]) -> f32 {
    x.windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

fn secs(sr: u32, t: f64) -> usize {
    (t * f64::from(sr)) as usize
}

/// The trench's blues motif on the 7-limit scale, legato, with a `7:5 → 3:2` glide.
fn motif(root: f64, start: f64) -> Vec<Note> {
    let steps: [(u64, u64, f64, f64); 9] = [
        (1, 1, 1.0, 0.0),
        (7, 6, 1.0, 0.0),
        (4, 3, 1.0, 0.0),
        (7, 5, 1.2, 0.0),
        (3, 2, 1.2, 0.25),
        (7, 4, 1.4, 0.0),
        (3, 2, 1.0, 0.0),
        (4, 3, 1.0, 0.0),
        (1, 1, 2.0, 0.0),
    ];
    let mut t = start;
    steps
        .iter()
        .map(|&(n, d, dur, glide)| {
            let mut x = note(ratio(n, d, root), t, dur, 0.7);
            x.glide_secs = glide;
            t += dur;
            x
        })
        .collect()
}

// ---------------------------------------------------------------- AC1

fn assert_in_tune(signal: &[f32], sr: u32, want: f64, what: &str) {
    let got = pitch_at(signal, sr, 0.6, 1.0, want);
    let c = cents(got, want);
    assert!(
        c.abs() <= TOL_CENTS,
        "{what}: asked {want} Hz, measured {got:.3} Hz ({c:+.2} cents)"
    );
}

#[test]
fn ac1_every_string_preset_is_in_tune_across_its_range() {
    let table = [
        (StringPreset::Violin, [196.0, 440.0, 1318.5, 3136.0]),
        (StringPreset::Cello, [65.4, 220.0, 523.3, 1046.5]),
        (StringPreset::Contrabass, [41.2, 82.4, 196.0, 392.0]),
    ];
    for (preset, pitches) in table {
        for f in pitches {
            let y = render_bowed(&[note(hz(f), 0.0, 2.0, 0.6)], &bowed(preset), SR);
            assert_in_tune(&y, SR, f, &format!("{preset:?}"));
        }
    }
}

#[test]
fn ac1_the_clarinet_is_in_tune_across_its_range() {
    for f in [146.8, 293.7, 784.0, 1568.0] {
        let y = render_clarinet(&[note(hz(f), 0.0, 2.0, 0.6)], &clarinet(), SR);
        assert_in_tune(&y, SR, f, "clarinet");
    }
}

// ---------------------------------------------------------------- AC2

#[test]
fn ac2_a_ratio_pitch_renders_the_same_samples_as_hz() {
    let p = bowed(StringPreset::Violin);
    let a = render_bowed(&[note(ratio(3, 2, 220.0), 0.0, 0.5, 0.6)], &p, SR);
    let b = render_bowed(&[note(hz(330.0), 0.0, 0.5, 0.6)], &p, SR);
    assert_eq!(a, b);
}

#[test]
fn ac2_a_seven_four_interval_measures_seven_four() {
    let phrase = [
        note(ratio(1, 1, 220.0), 0.0, 2.0, 0.6),
        note(ratio(7, 4, 220.0), 2.5, 2.0, 0.6),
    ];
    for clar in [false, true] {
        let y = if clar {
            render_clarinet(&phrase, &clarinet(), SR)
        } else {
            render_bowed(&phrase, &bowed(StringPreset::Violin), SR)
        };
        let lo = pitch_at(&y, SR, 0.6, 1.0, 220.0);
        let hi = pitch_at(&y, SR, 3.1, 1.0, 385.0);
        let c = cents(hi / lo, 1.75);
        assert!(
            c.abs() <= TOL_CENTS,
            "clarinet={clar}: interval off by {c:+.2} cents"
        );
    }
}

// ---------------------------------------------------------------- AC3

#[test]
fn ac3_the_bowed_string_has_a_sawtooth_like_spectrum() {
    let mut p = bowed(StringPreset::Violin);
    p.body = false;
    let y = render_bowed(&[note(hz(440.0), 0.0, 2.0, 0.6)], &p, SR);
    let pad = 1 << 18;
    let mag = spectrum(&y, SR, 0.6, 1.0, pad);
    let f0 = peak_near(&mag, SR, pad, 440.0);
    let db: Vec<f64> = (1..=8).map(|k| partial_db(&mag, SR, pad, f0, k)).collect();
    for (k, d) in db.iter().enumerate() {
        assert!(
            d - db[0] > -40.0,
            "partial {} is {:.1} dB below the fundamental",
            k + 1,
            db[0] - d
        );
    }
    // Least-squares slope of log10(A_k) against log10(k): a sawtooth (1/n) is −1.
    let xs: Vec<f64> = (1..=8).map(|k| (k as f64).log10()).collect();
    let ys: Vec<f64> = db.iter().map(|d| d / 20.0).collect();
    let (mx, my) = (xs.iter().sum::<f64>() / 8.0, ys.iter().sum::<f64>() / 8.0);
    let slope = xs
        .iter()
        .zip(&ys)
        .map(|(x, y)| (x - mx) * (y - my))
        .sum::<f64>()
        / xs.iter().map(|x| (x - mx).powi(2)).sum::<f64>();
    assert!(
        (-1.6..=-0.5).contains(&slope),
        "partial slope {slope:.2}, partials {db:.1?}"
    );
}

// ---------------------------------------------------------------- AC4

#[test]
fn ac4_the_clarinet_favours_odd_partials() {
    let y = render_clarinet(&[note(hz(196.0), 0.0, 2.0, 0.6)], &clarinet(), SR);
    let pad = 1 << 18;
    let mag = spectrum(&y, SR, 0.6, 1.0, pad);
    let f0 = peak_near(&mag, SR, pad, 196.0);
    let a: Vec<f64> = (1..=5).map(|k| partial_db(&mag, SR, pad, f0, k)).collect();
    assert!(
        a[1] <= (a[0] + a[2]) / 2.0 - 10.0,
        "A2 not 10 dB under A1/A3: {a:.1?}"
    );
    assert!(
        a[3] <= (a[2] + a[4]) / 2.0 - 6.0,
        "A4 not 6 dB under A3/A5: {a:.1?}"
    );
}

// ---------------------------------------------------------------- AC5

#[test]
fn ac5_the_clarinet_does_not_speak_below_its_threshold() {
    let mut weak = clarinet();
    weak.noise = 0.0;
    weak.pressure_range = (0.2, 0.2);
    let y = render_clarinet(&[note(hz(196.0), 0.0, 2.0, 0.6)], &weak, SR);
    let tail = rms_db(&y[secs(SR, 1.5)..secs(SR, 2.0)]);
    assert!(
        tail < -80.0,
        "below threshold the clarinet still sounds at {tail:.1} dBFS"
    );

    let mut normal = clarinet();
    normal.noise = 0.0;
    let y = render_clarinet(&[note(hz(196.0), 0.0, 2.0, 0.6)], &normal, SR);
    let tail = rms_db(&y[secs(SR, 1.5)..secs(SR, 2.0)]);
    assert!(
        tail > -30.0,
        "above threshold the clarinet is silent ({tail:.1} dBFS)"
    );
}

#[test]
fn ac5_a_string_with_no_bow_velocity_is_silent() {
    let mut p = bowed(StringPreset::Violin);
    p.velocity_range = (0.0, 0.0);
    let y = render_bowed(&[note(hz(440.0), 0.0, 1.0, 0.6)], &p, SR);
    assert!(y.iter().all(|&x| x == 0.0));
}

// ---------------------------------------------------------------- AC6

#[test]
fn ac6_louder_is_brighter() {
    let soft = render_bowed(
        &[note(hz(440.0), 0.0, 2.0, 0.2)],
        &bowed(StringPreset::Violin),
        SR,
    );
    let loud = render_bowed(
        &[note(hz(440.0), 0.0, 2.0, 1.0)],
        &bowed(StringPreset::Violin),
        SR,
    );
    let (cs, cl) = (centroid(&soft, SR, 0.6, 1.0), centroid(&loud, SR, 0.6, 1.0));
    assert!(
        cl >= 1.10 * cs,
        "violin centroid soft {cs:.0} Hz, loud {cl:.0} Hz"
    );

    let soft = render_clarinet(&[note(hz(196.0), 0.0, 2.0, 0.2)], &clarinet(), SR);
    let loud = render_clarinet(&[note(hz(196.0), 0.0, 2.0, 1.0)], &clarinet(), SR);
    let (cs, cl) = (centroid(&soft, SR, 0.6, 1.0), centroid(&loud, SR, 0.6, 1.0));
    assert!(
        cl >= 1.10 * cs,
        "clarinet centroid soft {cs:.0} Hz, loud {cl:.0} Hz"
    );
}

// ---------------------------------------------------------------- AC7

fn legato_pair(a: Pitch, b: Pitch, glide: f64) -> [Note; 2] {
    let mut second = note(b, 1.5, 1.5, 0.6);
    second.glide_secs = glide;
    [note(a, 0.0, 1.5, 0.6), second]
}

#[test]
fn ac7_note_changes_are_continuous() {
    for (glide, a, b) in [
        (0.0, ratio(1, 1, 220.0), ratio(7, 6, 220.0)),
        (0.3, ratio(7, 5, 220.0), ratio(3, 2, 220.0)),
    ] {
        let phrase = legato_pair(a, b, glide);
        for clar in [false, true] {
            let y = if clar {
                render_clarinet(&phrase, &clarinet(), SR)
            } else {
                render_bowed(&phrase, &bowed(StringPreset::Violin), SR)
            };
            let before = max_step(&y[secs(SR, 1.0)..secs(SR, 1.5)]);
            assert!(
                before > 1e-3,
                "clarinet={clar}: the note before the change must be sounding"
            );
            let across = max_step(&y[secs(SR, 1.5)..secs(SR, 1.5 + glide + 0.1)]);
            assert!(
                across <= 1.5 * before,
                "clarinet={clar} glide={glide}: step {across} across vs {before} before"
            );
        }
    }
}

#[test]
fn ac7_a_glide_moves_pitch_monotonically() {
    let phrase = legato_pair(ratio(7, 5, 220.0), ratio(3, 2, 220.0), 0.3);
    let y = render_bowed(&phrase, &bowed(StringPreset::Violin), SR);
    let mut prev = 0.0;
    for i in 0..6 {
        let t = 1.5 + 0.05 * i as f64;
        let f = pitch_at(&y, SR, t, 0.05, 319.0);
        assert!(
            i == 0 || cents(f, prev) >= -1.0,
            "glide went down at {t:.2} s: {prev:.2} → {f:.2} Hz"
        );
        prev = f;
    }
}

// ---------------------------------------------------------------- AC8

#[test]
fn ac8_every_instrument_stays_finite_and_below_full_scale() {
    let loud = |mut v: Vec<Note>| {
        v.iter_mut().for_each(|n| n.dynamics = 1.0);
        v
    };
    let outputs = [
        render_bowed(
            &loud(motif(220.0, 0.0)),
            &BowedParams::new(StringPreset::Violin),
            SR,
        ),
        render_bowed(
            &loud(motif(110.0, 0.0)),
            &BowedParams::new(StringPreset::Cello),
            SR,
        ),
        render_bowed(
            &loud(motif(55.0, 0.0)),
            &BowedParams::new(StringPreset::Contrabass),
            SR,
        ),
        render_clarinet(&loud(motif(220.0, 0.0)), &ClarinetParams::new(), SR),
    ];
    for (i, y) in outputs.iter().enumerate() {
        assert!(
            y.iter().all(|x| x.is_finite() && x.abs() < 1.0),
            "instrument {i} left (-1, 1)"
        );
        assert!(
            y.iter().any(|x| x.abs() > 0.05),
            "instrument {i} is nearly silent"
        );
    }
}

#[test]
fn ac8_ten_minutes_stay_bounded() {
    let sr = 44_100;
    let mut phrase = Vec::new();
    let mut t = 0.0;
    while t < 600.0 - 12.0 {
        phrase.extend(motif(220.0, t));
        t += 12.0;
    }
    let y = render_bowed(&phrase, &BowedParams::new(StringPreset::Violin), sr);
    let first = rms_db(&y[..secs(sr, 60.0)]);
    // The last full minute before the ring-out tail.
    let end = y.len() - secs(sr, 1.0);
    let last = rms_db(&y[end - secs(sr, 60.0)..end]);
    assert!(
        last - first <= 20.0 * 1.25f64.log10(),
        "RMS grew from {first:.2} to {last:.2} dB"
    );
}

#[test]
fn ac8_renders_are_deterministic() {
    let a = render_clarinet(&motif(220.0, 0.0), &ClarinetParams::new(), SR);
    let b = render_clarinet(&motif(220.0, 0.0), &ClarinetParams::new(), SR);
    assert_eq!(a, b);
    let a = render_bowed(
        &motif(220.0, 0.0),
        &BowedParams::new(StringPreset::Violin),
        SR,
    );
    let b = render_bowed(
        &motif(220.0, 0.0),
        &BowedParams::new(StringPreset::Violin),
        SR,
    );
    assert_eq!(a, b);
}

#[test]
fn ac8_sample_rate_independent() {
    for sr in [44_100, 48_000, 96_000] {
        let phrase = [note(hz(440.0), 0.0, 2.0, 0.6)];
        let mut v = BowedString::new(&phrase, &bowed(StringPreset::Violin), sr).expect("valid");
        let want = (2.0 * f64::from(sr)).round() as u64 + (0.35 * f64::from(sr)).round() as u64;
        assert_eq!(v.total_frames(), want, "{sr} Hz");
        let y = render(&mut v);
        assert_in_tune(&y, sr, 440.0, &format!("violin at {sr} Hz"));
        let y = render_clarinet(&[note(hz(293.7), 0.0, 2.0, 0.6)], &clarinet(), sr);
        assert_in_tune(&y, sr, 293.7, &format!("clarinet at {sr} Hz"));
    }
}

// ---------------------------------------------------------------- AC9

fn bowed_err(phrase: &[Note], p: &BowedParams, sr: u32) -> PhysicalError {
    BowedString::new(phrase, p, sr).expect_err("must be rejected")
}

fn clar_err(phrase: &[Note], p: &ClarinetParams) -> PhysicalError {
    Clarinet::new(phrase, p, SR).expect_err("must be rejected")
}

#[test]
fn ac9_invalid_input_is_rejected_with_a_typed_error() {
    let ok = [note(hz(440.0), 0.0, 1.0, 0.6)];
    let v = BowedParams::new(StringPreset::Violin);
    assert_eq!(bowed_err(&ok, &v, 0), PhysicalError::InvalidSampleRate(0));
    assert_eq!(
        bowed_err(&ok, &v, 192_001),
        PhysicalError::InvalidSampleRate(192_001)
    );
    assert_eq!(bowed_err(&[], &v, SR), PhysicalError::EmptyPhrase);
    let bad_root = [note(ratio(3, 2, -1.0), 0.0, 1.0, 0.6)];
    assert_eq!(
        bowed_err(&bad_root, &v, SR),
        PhysicalError::Ratio(RatioError::InvalidFrequency)
    );
    match bowed_err(&[note(hz(100.0), 0.0, 1.0, 0.6)], &v, SR) {
        PhysicalError::PitchOutOfRange {
            note: 0, lo, hi, ..
        } => assert_eq!((lo, hi), (196.0, 3136.0)),
        e => panic!("expected PitchOutOfRange, got {e:?}"),
    }
    assert_eq!(
        bowed_err(&[note(hz(440.0), -0.1, 1.0, 0.6)], &v, SR),
        PhysicalError::BadTiming { note: 0 }
    );
    assert_eq!(
        bowed_err(&[note(hz(440.0), 0.0, 0.0, 0.6)], &v, SR),
        PhysicalError::BadTiming { note: 0 }
    );
    let overlap = [
        note(hz(440.0), 0.0, 1.0, 0.6),
        note(hz(440.0), 0.5, 1.0, 0.6),
    ];
    assert_eq!(
        bowed_err(&overlap, &v, SR),
        PhysicalError::Overlap { note: 1 }
    );
    let out_of_order = [
        note(hz(440.0), 2.0, 1.0, 0.6),
        note(hz(440.0), 0.0, 1.0, 0.6),
    ];
    assert_eq!(
        bowed_err(&out_of_order, &v, SR),
        PhysicalError::Overlap { note: 1 }
    );
    assert_eq!(
        bowed_err(&[note(hz(440.0), 3599.0, 2.0, 0.6)], &v, SR),
        PhysicalError::TooLong(3601.0)
    );
    assert_eq!(
        bowed_err(&[note(hz(440.0), 0.0, 1.0, 1.5)], &v, SR),
        PhysicalError::DynamicsOutOfRange {
            note: 0,
            value: 1.5
        }
    );
    let mut long_glide = note(hz(440.0), 0.0, 1.0, 0.6);
    long_glide.glide_secs = 2.0;
    assert_eq!(
        bowed_err(&[long_glide], &v, SR),
        PhysicalError::GlideTooLong { note: 0 }
    );
    let mut neg_glide = long_glide;
    neg_glide.glide_secs = -0.1;
    assert_eq!(
        bowed_err(&[neg_glide], &v, SR),
        PhysicalError::GlideTooLong { note: 0 }
    );

    let mut p = v;
    p.bow_position = 0.9;
    assert_eq!(
        bowed_err(&ok, &p, SR),
        PhysicalError::ParamOutOfRange(Field::BowPosition)
    );
    let mut p = v;
    p.velocity_range = (0.3, 0.1);
    assert_eq!(
        bowed_err(&ok, &p, SR),
        PhysicalError::ParamOutOfRange(Field::VelocityRange)
    );
    let mut p = v;
    p.force_range = (0.0, 1.5);
    assert_eq!(
        bowed_err(&ok, &p, SR),
        PhysicalError::ParamOutOfRange(Field::ForceRange)
    );
    let mut p = v;
    p.vibrato.depth_cents = 500.0;
    assert_eq!(
        bowed_err(&ok, &p, SR),
        PhysicalError::ParamOutOfRange(Field::VibratoDepth)
    );

    let c = ClarinetParams::new();
    match clar_err(&[note(hz(100.0), 0.0, 1.0, 0.6)], &c) {
        PhysicalError::PitchOutOfRange { lo, hi, .. } => assert_eq!((lo, hi), CLARINET_RANGE),
        e => panic!("expected PitchOutOfRange, got {e:?}"),
    }
    let mut p = c;
    p.pressure_range = (0.5, 2.0);
    assert_eq!(
        clar_err(&ok, &p),
        PhysicalError::ParamOutOfRange(Field::PressureRange)
    );
    let mut p = c;
    p.noise = -0.1;
    assert_eq!(
        clar_err(&ok, &p),
        PhysicalError::ParamOutOfRange(Field::Noise)
    );
}

#[test]
fn ac9_non_finite_values_are_named() {
    let v = BowedParams::new(StringPreset::Violin);
    let base = note(hz(440.0), 0.0, 1.0, 0.6);
    let cases: [(Note, Field); 5] = [
        (
            Note {
                pitch: hz(f64::NAN),
                ..base
            },
            Field::Pitch,
        ),
        (
            Note {
                start_secs: f64::INFINITY,
                ..base
            },
            Field::Start,
        ),
        (
            Note {
                duration_secs: f64::NAN,
                ..base
            },
            Field::Duration,
        ),
        (
            Note {
                dynamics: f64::NAN,
                ..base
            },
            Field::Dynamics,
        ),
        (
            Note {
                glide_secs: f64::NEG_INFINITY,
                ..base
            },
            Field::Glide,
        ),
    ];
    for (n, field) in cases {
        assert_eq!(
            bowed_err(&[base, n], &v, SR),
            PhysicalError::NonFinite {
                note: Some(1),
                field
            }
        );
    }
    let mut p = v;
    p.bow_position = f64::NAN;
    assert_eq!(
        bowed_err(&[base], &p, SR),
        PhysicalError::NonFinite {
            note: None,
            field: Field::BowPosition
        }
    );
    let mut c = ClarinetParams::new();
    c.vibrato.rate_hz = f64::NAN;
    assert_eq!(
        Clarinet::new(&[base], &c, SR).expect_err("NaN"),
        PhysicalError::NonFinite {
            note: None,
            field: Field::VibratoRate
        }
    );
}

// ---------------------------------------------------------------- AC10

/// One minute of violin must render at least 10× faster than real time.
/// Run with `cargo test -p gooz-physical --release -- --ignored`.
#[test]
#[ignore = "timing measurement; run in release on the development machine"]
fn ac10_one_voice_renders_ten_times_faster_than_real_time() {
    let mut phrase = Vec::new();
    for i in 0..5 {
        phrase.extend(motif(220.0, 12.0 * f64::from(i)));
    }
    let mut v =
        BowedString::new(&phrase, &BowedParams::new(StringPreset::Violin), SR).expect("valid");
    let t = std::time::Instant::now();
    let y = render(&mut v);
    let elapsed = t.elapsed().as_secs_f64();
    let audio = y.len() as f64 / f64::from(SR);
    assert!(
        elapsed * 10.0 <= audio,
        "{audio:.1} s of audio took {elapsed:.2} s"
    );
}
