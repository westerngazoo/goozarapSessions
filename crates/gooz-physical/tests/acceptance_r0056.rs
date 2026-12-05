//! R-0056 acceptance tests — flute and plucked strings (SPEC-0056 §6).
//!
//! Measured as in R-0054's tests. The spectrum helpers are copied from
//! `acceptance_r0054.rs` on purpose: each integration test is its own crate,
//! and moving them into a shared module would rewrite R-0054's tests for no
//! behaviour change.

use std::f64::consts::PI;

use gooz_physical::{
    Clarinet, ClarinetParams, FLUTE_RANGE, Field, Flute, FluteParams, Note, PhysicalError, Pitch,
    PluckedParams, PluckedPreset, PluckedString, Ratio, Vibrato, Voice,
};
use rustfft::FftPlanner;
use rustfft::num_complex::Complex;

const SR: u32 = 48_000;
const TOL_CENTS: f64 = 3.0;
const BLOCK: usize = 128;
const LOOKAHEAD: f64 = 0.6;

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

fn flute() -> FluteParams {
    let mut p = FluteParams::new();
    p.vibrato = Vibrato::OFF;
    p
}

fn plucked(preset: PluckedPreset) -> PluckedParams {
    let mut p = PluckedParams::new(preset);
    p.vibrato = Vibrato::OFF;
    p
}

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

fn render_flute(phrase: &[Note], p: &FluteParams, sr: u32) -> Vec<f32> {
    render(&mut Flute::new(phrase, p, sr).expect("valid phrase"))
}

fn render_plucked(phrase: &[Note], p: &PluckedParams, sr: u32) -> Vec<f32> {
    render(&mut PluckedString::new(phrase, p, sr).expect("valid phrase"))
}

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

fn interpolate(mag: &[f64], k: usize, bin_hz: f64) -> f64 {
    let (a, b, c) = (
        mag[k - 1].max(1e-30).ln(),
        mag[k].max(1e-30).ln(),
        mag[k + 1].max(1e-30).ln(),
    );
    (k as f64 + 0.5 * (a - c) / (a - 2.0 * b + c)) * bin_hz
}

fn peak_between(mag: &[f64], sr: u32, pad: usize, lo_hz: f64, hi_hz: f64) -> f64 {
    let bin_hz = f64::from(sr) / pad as f64;
    let lo = (lo_hz / bin_hz) as usize;
    let hi = (hi_hz / bin_hz).ceil() as usize;
    let k = (lo.max(1)..=hi.min(mag.len() - 2))
        .max_by(|&a, &b| mag[a].total_cmp(&mag[b]))
        .expect("band has bins");
    interpolate(mag, k, bin_hz)
}

fn pitch_at(signal: &[f32], sr: u32, start: f64, len: f64, expected_hz: f64) -> f64 {
    let pad = 1 << 19;
    let mag = spectrum(signal, sr, start, len, pad);
    peak_between(
        &mag,
        sr,
        pad,
        expected_hz * (-100.0f64 / 1200.0).exp2(),
        expected_hz * (100.0f64 / 1200.0).exp2(),
    )
}

fn partial_db(mag: &[f64], sr: u32, pad: usize, f0: f64, k: usize) -> f64 {
    let bin_hz = f64::from(sr) / pad as f64;
    let centre = k as f64 * f0;
    let lo = (centre * 0.97 / bin_hz) as usize;
    let hi = (centre * 1.03 / bin_hz) as usize;
    let peak = mag[lo..=hi].iter().fold(0.0f64, |m, &x| m.max(x));
    20.0 * peak.max(1e-30).log10()
}

/// Median magnitude in dB between `lo_hz` and `hi_hz`: the floor between partials.
fn floor_db(mag: &[f64], sr: u32, pad: usize, lo_hz: f64, hi_hz: f64) -> f64 {
    let bin_hz = f64::from(sr) / pad as f64;
    let mut band: Vec<f64> = mag[(lo_hz / bin_hz) as usize..(hi_hz / bin_hz) as usize].to_vec();
    band.sort_by(f64::total_cmp);
    20.0 * band[band.len() / 2].max(1e-30).log10()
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

/// 50 ms RMS levels in dB from `from` to `to` seconds.
fn envelope(y: &[f32], from: f64, to: f64) -> Vec<f64> {
    let w = secs(SR, 0.05);
    (secs(SR, from)..secs(SR, to))
        .step_by(w)
        .map(|i| rms_db(&y[i..i + w]))
        .collect()
}

/// The trench's blues motif (R-0054's), with its `7:5 → 3:2` glide removed when `glides` is false.
fn motif(root: f64, start: f64, glides: bool) -> Vec<Note> {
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
            x.glide_secs = if glides { glide } else { 0.0 };
            t += dur;
            x
        })
        .collect()
}

// ---------------------------------------------------------------- AC1

#[test]
fn ac1_the_flute_is_in_tune_across_its_range() {
    for f in [261.6, 523.3, 1046.5, 2093.0] {
        let y = render_flute(&[note(hz(f), 0.0, 2.0, 0.6)], &flute(), SR);
        let got = pitch_at(&y, SR, 0.6, 1.0, f);
        let c = cents(got, f);
        assert!(
            c.abs() <= TOL_CENTS,
            "flute: asked {f} Hz, got {got:.3} ({c:+.2} c)"
        );
    }
}

#[test]
fn ac1_plucked_strings_are_in_tune_across_their_range() {
    for (preset, pitches) in [
        (PluckedPreset::Harp, [65.4, 196.0, 784.0, 3136.0]),
        (PluckedPreset::NylonGuitar, [82.4, 196.0, 440.0, 987.8]),
    ] {
        for f in pitches {
            let y = render_plucked(&[note(hz(f), 0.0, 1.0, 0.6)], &plucked(preset), SR);
            let got = pitch_at(&y, SR, 0.05, 0.5, f);
            let c = cents(got, f);
            assert!(
                c.abs() <= TOL_CENTS,
                "{preset:?}: asked {f} Hz, got {got:.3} ({c:+.2} c)"
            );
        }
    }
}

// ---------------------------------------------------------------- AC2

#[test]
fn ac2_the_flute_is_an_open_tube_with_breath() {
    let f0 = 293.7;
    let pad = 1 << 19;
    let y = render_flute(&[note(hz(f0), 0.0, 2.0, 0.6)], &flute(), SR);
    let mag = spectrum(&y, SR, 0.6, 1.0, pad);
    let (a1, a2) = (
        partial_db(&mag, SR, pad, f0, 1),
        partial_db(&mag, SR, pad, f0, 2),
    );
    assert!(a2 - a1 > -15.0, "flute A2 − A1 = {:.1} dB", a2 - a1);

    let mut c = ClarinetParams::new();
    c.vibrato = Vibrato::OFF;
    let yc = render(&mut Clarinet::new(&[note(hz(f0), 0.0, 2.0, 0.6)], &c, SR).expect("valid"));
    let magc = spectrum(&yc, SR, 0.6, 1.0, pad);
    // Floors relative to each instrument's own fundamental, so loudness does not count.
    let flute_floor = floor_db(&mag, SR, pad, 2.3 * f0, 2.7 * f0) - a1;
    let clar_floor =
        floor_db(&magc, SR, pad, 2.3 * f0, 2.7 * f0) - partial_db(&magc, SR, pad, f0, 1);
    assert!(
        flute_floor - clar_floor >= 20.0,
        "breath floor: flute {flute_floor:.1} dB, clarinet {clar_floor:.1} dB (re A1)"
    );
}

// ---------------------------------------------------------------- AC3

#[test]
fn ac3_the_flute_overblows_to_the_octave() {
    let f0 = 293.7;
    let mut p = flute();
    p.pressure_range = (1.6, 1.6);
    let y = render_flute(&[note(hz(f0), 0.0, 2.0, 0.6)], &p, SR);
    let pad = 1 << 19;
    let mag = spectrum(&y, SR, 0.6, 1.0, pad);
    let got = peak_between(&mag, SR, pad, 0.7 * f0, 2.5 * f0);
    let c = cents(got, 2.0 * f0);
    assert!(
        c.abs() <= 10.0,
        "overblown flute: strongest low peak {got:.1} Hz, want {:.1} ({c:+.1} c)",
        2.0 * f0
    );
}

// ---------------------------------------------------------------- AC4

#[test]
fn ac4_plucking_at_a_quarter_removes_partials_four_and_eight() {
    let f0 = 196.0;
    let mut p = plucked(PluckedPreset::NylonGuitar);
    p.pick_position = 0.25;
    p.body = false;
    let y = render_plucked(&[note(hz(f0), 0.0, 1.0, 0.6)], &p, SR);
    let pad = 1 << 19;
    let mag = spectrum(&y, SR, 0.05, 0.5, pad);
    let db = |k| partial_db(&mag, SR, pad, f0, k);
    for k in [4, 8] {
        let neighbours = 0.5 * (db(k - 1) + db(k + 1));
        assert!(
            db(k) <= neighbours - 20.0,
            "partial {k}: {:.1} dB vs neighbours {neighbours:.1} dB",
            db(k)
        );
    }
}

// ---------------------------------------------------------------- AC5

#[test]
fn ac5_plucks_ring_down_higher_faster_and_are_damped_at_the_end() {
    let mut t60 = Vec::new();
    for f in [98.0, 784.0] {
        let y = render_plucked(
            &[note(hz(f), 0.0, 2.0, 0.6)],
            &plucked(PluckedPreset::Harp),
            SR,
        );
        let env = envelope(&y, 0.05, 1.95);
        for w in env.windows(2) {
            assert!(
                w[1] <= w[0],
                "{f} Hz: envelope rose {:.2} → {:.2} dB",
                w[0],
                w[1]
            );
        }
        // Decay rate from the first to the last window, extrapolated to 60 dB.
        let slope = (env[env.len() - 1] - env[0]) / (0.05 * (env.len() - 1) as f64);
        t60.push(-60.0 / slope);
        let at_end = rms_db(&y[secs(SR, 1.95)..secs(SR, 2.0)]);
        let after = rms_db(&y[secs(SR, 2.25)..secs(SR, 2.30)]);
        assert!(
            after <= at_end - 40.0,
            "{f} Hz: damping {at_end:.1} → {after:.1} dB in 0.25 s"
        );
    }
    assert!(
        t60[1] < t60[0],
        "T60 at 784 Hz ({:.2} s) must be shorter than at 98 Hz ({:.2} s)",
        t60[1],
        t60[0]
    );
}

// ---------------------------------------------------------------- AC6

#[test]
fn ac6_more_effort_is_brighter() {
    let c = |d| {
        let y = render_flute(&[note(hz(440.0), 0.0, 2.0, d)], &flute(), SR);
        centroid(&y, SR, 0.6, 1.0)
    };
    let (soft, loud) = (c(0.2), c(1.0));
    assert!(
        loud >= 1.10 * soft,
        "flute centroid soft {soft:.0}, loud {loud:.0}"
    );
    let c = |d| {
        let y = render_plucked(
            &[note(hz(196.0), 0.0, 1.0, d)],
            &plucked(PluckedPreset::NylonGuitar),
            SR,
        );
        centroid(&y, SR, 0.05, 0.5)
    };
    let (soft, loud) = (c(0.2), c(1.0));
    assert!(
        loud >= 1.10 * soft,
        "guitar centroid soft {soft:.0}, loud {loud:.0}"
    );
}

// ---------------------------------------------------------------- AC7

#[test]
fn ac7_flute_note_changes_are_continuous() {
    for (glide, a, b) in [
        (0.0, ratio(1, 1, 440.0), ratio(7, 6, 440.0)),
        (0.3, ratio(7, 5, 440.0), ratio(3, 2, 440.0)),
    ] {
        let mut second = note(b, 1.5, 1.5, 0.6);
        second.glide_secs = glide;
        let y = render_flute(&[note(a, 0.0, 1.5, 0.6), second], &flute(), SR);
        let before = max_step(&y[secs(SR, 1.0)..secs(SR, 1.5)]);
        assert!(before > 1e-3, "the first note must be sounding");
        let across = max_step(&y[secs(SR, 1.5)..secs(SR, 1.5 + glide + 0.1)]);
        assert!(
            across <= 1.5 * before,
            "glide={glide}: step {across} across vs {before} before"
        );
    }
}

#[test]
fn ac7_a_guitar_bend_glides_without_a_new_pluck() {
    let mut second = note(ratio(3, 2, 196.0), 1.0, 1.0, 0.6);
    second.glide_secs = 0.25;
    let phrase = [note(ratio(7, 5, 196.0), 0.0, 1.0, 0.6), second];
    let y = render_plucked(&phrase, &plucked(PluckedPreset::NylonGuitar), SR);
    // A re-pluck would raise the level; a bend keeps decaying.
    let before = rms_db(&y[secs(SR, 0.9)..secs(SR, 1.0)]);
    let after = rms_db(&y[secs(SR, 1.0)..secs(SR, 1.1)]);
    assert!(
        after <= before + 1.0,
        "bend re-plucked: {before:.1} → {after:.1} dB"
    );
    let got = pitch_at(&y, SR, 1.4, 0.5, 294.0);
    assert!(
        cents(got, 294.0).abs() <= TOL_CENTS,
        "bend landed on {got:.2} Hz"
    );
}

#[test]
fn ac7_every_new_instrument_stays_finite_and_below_full_scale() {
    let loud = |mut v: Vec<Note>| {
        v.iter_mut().for_each(|n| n.dynamics = 1.0);
        v
    };
    let outputs = [
        render_flute(&loud(motif(440.0, 0.0, true)), &FluteParams::new(), SR),
        render_plucked(
            &loud(motif(196.0, 0.0, false)),
            &PluckedParams::new(PluckedPreset::Harp),
            SR,
        ),
        render_plucked(
            &loud(motif(196.0, 0.0, true)),
            &PluckedParams::new(PluckedPreset::NylonGuitar),
            SR,
        ),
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
fn ac7_renders_are_deterministic() {
    let p = FluteParams::new();
    assert_eq!(
        render_flute(&motif(440.0, 0.0, true), &p, SR),
        render_flute(&motif(440.0, 0.0, true), &p, SR)
    );
    let p = PluckedParams::new(PluckedPreset::NylonGuitar);
    assert_eq!(
        render_plucked(&motif(196.0, 0.0, true), &p, SR),
        render_plucked(&motif(196.0, 0.0, true), &p, SR)
    );
}

#[test]
fn ac7_sample_rate_independent() {
    for sr in [44_100, 48_000, 96_000] {
        let y = render_flute(&[note(hz(587.3), 0.0, 2.0, 0.6)], &flute(), sr);
        let got = pitch_at(&y, sr, 0.6, 1.0, 587.3);
        assert!(
            cents(got, 587.3).abs() <= TOL_CENTS,
            "flute at {sr} Hz: {got:.3}"
        );
        let y = render_plucked(
            &[note(hz(220.0), 0.0, 1.0, 0.6)],
            &plucked(PluckedPreset::Harp),
            sr,
        );
        let got = pitch_at(&y, sr, 0.05, 0.5, 220.0);
        assert!(
            cents(got, 220.0).abs() <= TOL_CENTS,
            "harp at {sr} Hz: {got:.3}"
        );
    }
}

#[test]
fn ac7_invalid_input_is_rejected_with_a_typed_error() {
    let ok = [note(hz(440.0), 0.0, 1.0, 0.6)];
    match Flute::new(&[note(hz(200.0), 0.0, 1.0, 0.6)], &flute(), SR) {
        Err(PhysicalError::PitchOutOfRange {
            note: 0, lo, hi, ..
        }) => assert_eq!((lo, hi), FLUTE_RANGE),
        r => panic!("expected PitchOutOfRange, got {r:?}"),
    }
    let mut p = flute();
    p.pressure_range = (0.9, 0.8);
    assert_eq!(
        Flute::new(&ok, &p, SR).expect_err("bad range"),
        PhysicalError::ParamOutOfRange(Field::PressureRange)
    );
    p = flute();
    p.noise = f64::NAN;
    assert_eq!(
        Flute::new(&ok, &p, SR).expect_err("nan"),
        PhysicalError::NonFinite {
            note: None,
            field: Field::Noise
        }
    );
    assert_eq!(
        Flute::new(&ok, &flute(), 0).expect_err("rate"),
        PhysicalError::InvalidSampleRate(0)
    );

    let harp = plucked(PluckedPreset::Harp);
    assert_eq!(
        PluckedPreset::Harp.range(),
        (65.4, 3136.0),
        "harp range C2–G7"
    );
    assert_eq!(PluckedPreset::NylonGuitar.range(), (82.4, 987.8));
    match PluckedString::new(&[note(hz(50.0), 0.0, 1.0, 0.6)], &harp, SR) {
        Err(PhysicalError::PitchOutOfRange { note: 0, .. }) => {}
        r => panic!("expected PitchOutOfRange, got {r:?}"),
    }
    let mut bend = [
        note(hz(196.0), 0.0, 1.0, 0.6),
        note(hz(220.0), 1.0, 1.0, 0.6),
    ];
    bend[1].glide_secs = 0.2;
    assert_eq!(
        PluckedString::new(&bend, &harp, SR).expect_err("harp bend"),
        PhysicalError::GlideNotSupported { note: 1 }
    );
    assert!(
        PluckedString::new(&bend, &plucked(PluckedPreset::NylonGuitar), SR).is_ok(),
        "the guitar bends"
    );
    for bad in [0.0, 0.6, f64::NAN] {
        let mut p = harp;
        p.pick_position = bad;
        let e = PluckedString::new(&ok, &p, SR).expect_err("bad pick");
        assert!(
            matches!(
                e,
                PhysicalError::ParamOutOfRange(Field::PickPosition)
                    | PhysicalError::NonFinite {
                        field: Field::PickPosition,
                        ..
                    }
            ),
            "pick {bad}: {e:?}"
        );
    }
}

// ---------------------------------------------------------------- AC7 (live ≡ phrase, R-0055)

fn render_all(v: &mut dyn Voice, frames: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; frames];
    let mut done = 0;
    while done < frames {
        let n = v.fill(&mut out[done..(done + BLOCK).min(frames)]);
        assert!(n > 0, "voice stopped early");
        done += n;
    }
    out
}

fn render_live<V: Voice>(
    mut v: V,
    schedule: impl Fn(&mut V, &Note),
    notes: &[Note],
    frames: usize,
) -> Vec<f32> {
    let mut out = vec![0.0f32; frames];
    let (mut done, mut next) = (0, 0);
    while done < frames {
        let now = done as f64 / f64::from(SR);
        while next < notes.len() && notes[next].start_secs < now + LOOKAHEAD {
            schedule(&mut v, &notes[next]);
            next += 1;
        }
        let end = (done + BLOCK).min(frames);
        assert_eq!(v.fill(&mut out[done..end]), end - done);
        done = end;
    }
    out
}

#[test]
fn ac7_live_voices_equal_the_phrase_render() {
    let mut notes = motif(440.0, 0.0, true);
    notes.extend(motif(440.0, 12.0, true));
    let p = FluteParams::new();
    let mut phrase = Flute::new(&notes, &p, SR).expect("valid");
    let frames = phrase.total_frames() as usize;
    let offline = render_all(&mut phrase, frames);
    let online = render_live(
        Flute::live(&p, SR, 64).expect("live"),
        |v, n| v.schedule(n).expect("schedulable"),
        &notes,
        frames,
    );
    assert!(offline.iter().any(|&x| x.abs() > 0.05));
    assert_eq!(online, offline, "flute live ≠ phrase");

    for (preset, glides) in [
        (PluckedPreset::Harp, false),
        (PluckedPreset::NylonGuitar, true),
    ] {
        let mut notes = motif(196.0, 0.0, glides);
        notes.extend(motif(196.0, 12.0, glides));
        let p = PluckedParams::new(preset);
        let mut phrase = PluckedString::new(&notes, &p, SR).expect("valid");
        let frames = phrase.total_frames() as usize;
        let offline = render_all(&mut phrase, frames);
        let online = render_live(
            PluckedString::live(&p, SR, 64).expect("live"),
            |v, n| v.schedule(n).expect("schedulable"),
            &notes,
            frames,
        );
        assert!(offline.iter().any(|&x| x.abs() > 0.05));
        assert_eq!(online, offline, "{preset:?} live ≠ phrase");
    }
}

#[test]
fn ac7_a_live_harp_rejects_a_bend() {
    let mut v = PluckedString::live(&PluckedParams::new(PluckedPreset::Harp), SR, 8).expect("live");
    let mut n = note(hz(220.0), 0.5, 1.0, 0.6);
    n.glide_secs = 0.1;
    assert_eq!(
        v.schedule(&n),
        Err(PhysicalError::GlideNotSupported { note: 0 })
    );
    n.glide_secs = 0.0;
    assert_eq!(v.schedule(&n), Ok(()));
}
