//! R-0044 acceptance tests — binaural beats (SPEC-0044 §6).
//!
//! Frequencies are measured, never assumed: a Hann-windowed FFT over a one
//! second window with Gaussian (log-parabolic) peak interpolation.

use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use gooz_ratio::RatioError;
use gooz_session::{SessionError, write_stereo_wav};
use gooz_spectral::{
    Beat, Binaural, BinauralParams, Carrier, DEFAULT_LEVEL, Param, Ratio, SpectralError,
};
use rustfft::FftPlanner;
use rustfft::num_complex::Complex;

const SR: u32 = 48_000;
const BLOCK: usize = 4096;
/// AC1 / AC2 (fixed) / AC7 tolerance, in Hz.
const TOL_HZ: f64 = 0.05;
/// AC2 glide tolerance, in Hz.
const GLIDE_TOL_HZ: f64 = 0.1;

// ---------------------------------------------------------------- helpers

fn params(carrier_hz: f64, beat: Beat, duration_secs: f64, fade_secs: f64) -> BinauralParams {
    let mut p = BinauralParams::new(Carrier::Hz(carrier_hz), beat, duration_secs);
    p.fade_secs = fade_secs;
    p
}

fn expected_frames(duration_secs: f64, sr: u32) -> usize {
    (duration_secs * f64::from(sr)).round() as usize
}

/// Renders a whole binaural signal by pulling blocks, as the writer does.
fn render(p: &BinauralParams, sr: u32) -> (Vec<f32>, Vec<f32>) {
    let mut b = Binaural::new(p, sr).expect("valid params must construct");
    let want = expected_frames(p.duration_secs, sr);
    assert_eq!(b.total_frames(), want as u64, "total_frames = round(d·sr)");
    let (mut left, mut right) = (Vec::with_capacity(want), Vec::with_capacity(want));
    let (mut l, mut r) = (vec![0.0f32; BLOCK], vec![0.0f32; BLOCK]);
    loop {
        let n = b.fill(&mut l, &mut r);
        if n == 0 {
            break;
        }
        left.extend_from_slice(&l[..n]);
        right.extend_from_slice(&r[..n]);
    }
    assert_eq!(left.len(), want, "the render must produce every frame");
    (left, right)
}

/// Peak frequency of `signal` in a one-second window centred at `centre_secs`.
fn peak_hz(signal: &[f32], sr: u32, centre_secs: f64) -> f64 {
    let n = sr as usize;
    let start = ((centre_secs * f64::from(sr)) as usize).saturating_sub(n / 2);
    assert!(
        start + n <= signal.len(),
        "window must lie inside the signal"
    );
    let mut buf: Vec<Complex<f64>> = (0..n)
        .map(|i| {
            let w = 0.5 - 0.5 * (2.0 * PI * i as f64 / (n - 1) as f64).cos();
            Complex::new(f64::from(signal[start + i]) * w, 0.0)
        })
        .collect();
    FftPlanner::new().plan_fft_forward(n).process(&mut buf);
    let mag: Vec<f64> = buf[..n / 2].iter().map(|c| c.norm()).collect();
    let k = (1..mag.len() - 1)
        .max_by(|&a, &b| mag[a].total_cmp(&mag[b]))
        .expect("spectrum has bins");
    let (a, b, c) = (mag[k - 1].ln(), mag[k].ln(), mag[k + 1].ln());
    let delta = 0.5 * (a - c) / (a - 2.0 * b + c);
    (k as f64 + delta) * f64::from(sr) / n as f64
}

fn peak_abs(signal: &[f32]) -> f32 {
    signal.iter().fold(0.0f32, |m, &x| m.max(x.abs()))
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gooz-r0044-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn partial_of(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".partial");
    PathBuf::from(s)
}

fn assert_err(p: &BinauralParams, sr: u32, matches: impl Fn(&SpectralError) -> bool, what: &str) {
    match Binaural::new(p, sr) {
        Err(e) if matches(&e) => {}
        Err(e) => panic!("{what}: wrong error {e:?}"),
        Ok(_) => panic!("{what}: must be rejected, was accepted"),
    }
}

// ---------------------------------------------------------------- AC1

#[test]
fn ac1_each_ear_sits_at_its_frequency() {
    let (l, r) = render(&params(200.0, Beat::Fixed(6.0), 10.0, 1.0), SR);
    let (fl, fr) = (peak_hz(&l, SR, 5.0), peak_hz(&r, SR, 5.0));
    assert!((fl - 200.0).abs() < TOL_HZ, "left at {fl} Hz, want 200");
    assert!((fr - 206.0).abs() < TOL_HZ, "right at {fr} Hz, want 206");
}

// ---------------------------------------------------------------- AC2

#[test]
fn ac2_fixed_beat_is_the_difference_between_the_ears() {
    let (l, r) = render(&params(330.0, Beat::Fixed(7.5), 10.0, 1.0), SR);
    let beat = peak_hz(&r, SR, 5.0) - peak_hz(&l, SR, 5.0);
    assert!((beat - 7.5).abs() < TOL_HZ, "beat {beat} Hz, want 7.5");
}

#[test]
fn ac2_glide_moves_the_beat_from_start_to_end_monotonically() {
    let (from, to, d) = (10.0, 4.0, 60.0);
    let p = params(200.0, Beat::Glide { from, to }, d, 0.5);
    let (l, r) = render(&p, SR);
    let n = l.len() as f64;
    let expected = |t: f64| from + (to - from) * (t * f64::from(SR)) / (n - 1.0);
    let measured = |t: f64| peak_hz(&r, SR, t) - peak_hz(&l, SR, t);

    for t in [1.0, d - 1.0] {
        let (m, e) = (measured(t), expected(t));
        assert!(
            (m - e).abs() < GLIDE_TOL_HZ,
            "at {t} s beat {m} Hz, want {e}"
        );
    }
    let series: Vec<f64> = (0..10)
        .map(|i| measured(1.0 + i as f64 * (d - 2.0) / 9.0))
        .collect();
    for w in series.windows(2) {
        assert!(
            w[1] <= w[0] + 0.02,
            "glide must decrease monotonically: {series:?}"
        );
    }
}

// ---------------------------------------------------------------- AC3

#[test]
fn ac3_the_wav_puts_the_carrier_in_channel_0_and_never_swaps() {
    let dir = scratch_dir("ac3");
    let path = dir.join("binaural.wav");
    let p = params(250.0, Beat::Fixed(10.0), 4.0, 0.5);
    let mut b = Binaural::new(&p, SR).expect("valid params");
    let total = b.total_frames();

    let written = write_stereo_wav(&path, SR, |l, r| b.fill(l, r)).expect("write must succeed");
    assert_eq!(written, total, "every frame is written");

    let mut reader = hound::WavReader::open(&path).expect("file exists");
    let spec = reader.spec();
    assert_eq!(spec.channels, 2);
    assert_eq!(spec.bits_per_sample, 24, "24-bit PCM (SPEC-0044 decision)");
    assert_eq!(spec.sample_rate, SR);
    let scale = f64::from(1 << 23);
    let samples: Vec<f32> = reader
        .samples::<i32>()
        .map(|s| (f64::from(s.expect("sample")) / scale) as f32)
        .collect();
    let ch0: Vec<f32> = samples.iter().step_by(2).copied().collect();
    let ch1: Vec<f32> = samples.iter().skip(1).step_by(2).copied().collect();
    assert!(
        (peak_hz(&ch0, SR, 2.0) - 250.0).abs() < TOL_HZ,
        "channel 0 carries f"
    );
    assert!(
        (peak_hz(&ch1, SR, 2.0) - 260.0).abs() < TOL_HZ,
        "channel 1 carries f + Δ"
    );
    assert!(
        !partial_of(&path).exists(),
        "no .partial left after success"
    );
    let _ = std::fs::remove_dir_all(dir);
}

// ---------------------------------------------------------------- AC4

#[test]
fn ac4_a_ratio_carrier_renders_the_same_samples_as_its_hz() {
    let ratio = Ratio::new(3, 2).expect("3:2");
    let mut by_ratio = params(0.0, Beat::Fixed(6.0), 2.0, 0.25);
    by_ratio.carrier = Carrier::Ratio {
        ratio,
        root_hz: 220.0,
    };
    let by_hz = params(330.0, Beat::Fixed(6.0), 2.0, 0.25);
    assert_eq!(
        render(&by_ratio, SR),
        render(&by_hz, SR),
        "3:2 × 220 Hz ≡ 330 Hz"
    );
}

// ---------------------------------------------------------------- AC5

#[test]
fn ac5_first_and_last_samples_are_zero() {
    let (l, r) = render(&params(200.0, Beat::Fixed(6.0), 3.0, 0.5), SR);
    for (name, ch) in [("left", &l), ("right", &r)] {
        assert_eq!(ch.first().copied(), Some(0.0), "{name} starts at 0");
        assert_eq!(ch.last().copied(), Some(0.0), "{name} ends at 0");
    }
}

#[test]
fn ac5_no_sample_step_exceeds_what_a_sine_and_the_fade_allow() {
    // Worst case: the highest carrier, the widest glide, a short fade, 44.1 kHz.
    let sr = 44_100;
    let (carrier, fade) = (1000.0, 0.5);
    let p = params(
        carrier,
        Beat::Glide {
            from: 40.0,
            to: 0.5,
        },
        5.0,
        fade,
    );
    let (l, r) = render(&p, sr);
    let a = f64::from(DEFAULT_LEVEL);
    let sr_f = f64::from(sr);
    let f_max = carrier + 40.0;
    let bound = a * (2.0 * PI * f_max / sr_f + PI / (2.0 * fade * sr_f)) * (1.0 + 1e-6) + 1e-6;
    for (name, ch) in [("left", &l), ("right", &r)] {
        let worst = ch
            .windows(2)
            .map(|w| f64::from((w[1] - w[0]).abs()))
            .fold(0.0, f64::max);
        assert!(
            worst <= bound,
            "{name}: step {worst} exceeds bound {bound} — a click"
        );
    }
}

// ---------------------------------------------------------------- AC6

#[test]
fn ac6_default_level_is_minus_12_dbfs_finite_and_never_above_full_scale() {
    let (l, r) = render(&params(200.0, Beat::Fixed(6.0), 4.0, 0.5), SR);
    let a = DEFAULT_LEVEL;
    for (name, ch) in [("left", &l), ("right", &r)] {
        assert!(
            ch.iter().all(|x| x.is_finite()),
            "{name}: every sample finite"
        );
        let plateau = &ch[SR as usize..3 * SR as usize];
        let peak = peak_abs(plateau);
        assert!(
            peak >= 0.99 * a && peak <= a + 1e-6,
            "{name}: plateau peak {peak}, want ≈{a}"
        );
        assert!(peak_abs(ch) <= 1.0, "{name}: never above full scale");
    }
}

#[test]
fn ac6_full_level_still_stays_within_full_scale() {
    let mut p = params(440.0, Beat::Fixed(4.0), 2.0, 0.25);
    p.level = 1.0;
    let (l, r) = render(&p, SR);
    for ch in [&l, &r] {
        let peak = peak_abs(ch);
        assert!((0.99..=1.0).contains(&peak), "peak {peak} at level 1.0");
    }
}

// ---------------------------------------------------------------- AC7

#[test]
fn ac7_the_same_params_render_identical_samples() {
    let p = params(200.0, Beat::Glide { from: 8.0, to: 3.0 }, 3.0, 0.5);
    assert_eq!(render(&p, SR), render(&p, SR));
}

#[test]
fn ac7_frequencies_and_duration_do_not_depend_on_the_sample_rate() {
    let p = params(200.0, Beat::Fixed(6.0), 10.0, 1.0);
    for sr in [44_100, 48_000] {
        let (l, r) = render(&p, sr);
        assert_eq!(l.len(), expected_frames(10.0, sr));
        assert!(
            (peak_hz(&l, sr, 5.0) - 200.0).abs() < TOL_HZ,
            "left at {sr} Hz"
        );
        assert!(
            (peak_hz(&r, sr, 5.0) - 206.0).abs() < TOL_HZ,
            "right at {sr} Hz"
        );
    }
}

// ---------------------------------------------------------------- AC8

#[test]
fn ac8_sample_rate_must_be_positive_and_sane() {
    let p = params(200.0, Beat::Fixed(6.0), 10.0, 1.0);
    assert_err(
        &p,
        0,
        |e| matches!(e, SpectralError::InvalidSampleRate(0)),
        "sr 0",
    );
    assert_err(
        &p,
        192_001,
        |e| matches!(e, SpectralError::InvalidSampleRate(_)),
        "sr 192001",
    );
}

#[test]
fn ac8_non_finite_parameters_are_named() {
    let ok = params(200.0, Beat::Fixed(6.0), 10.0, 1.0);
    let cases: Vec<(BinauralParams, Param)> = vec![
        (
            BinauralParams {
                carrier: Carrier::Hz(f64::NAN),
                ..ok
            },
            Param::Carrier,
        ),
        (
            BinauralParams {
                carrier: Carrier::Ratio {
                    ratio: Ratio::new(3, 2).expect("3:2"),
                    root_hz: f64::INFINITY,
                },
                ..ok
            },
            Param::Carrier,
        ),
        (
            BinauralParams {
                beat: Beat::Fixed(f64::INFINITY),
                ..ok
            },
            Param::Beat,
        ),
        (
            BinauralParams {
                beat: Beat::Glide {
                    from: f64::NAN,
                    to: 4.0,
                },
                ..ok
            },
            Param::Beat,
        ),
        (
            BinauralParams {
                beat: Beat::Glide {
                    from: 8.0,
                    to: f64::NAN,
                },
                ..ok
            },
            Param::Beat,
        ),
        (
            BinauralParams {
                duration_secs: f64::NAN,
                ..ok
            },
            Param::Duration,
        ),
        (
            BinauralParams {
                fade_secs: f64::NEG_INFINITY,
                ..ok
            },
            Param::Fade,
        ),
        (
            BinauralParams {
                level: f32::NAN,
                ..ok
            },
            Param::Level,
        ),
    ];
    for (p, param) in cases {
        assert_err(
            &p,
            SR,
            |e| *e == SpectralError::NonFinite(param),
            &format!("{param:?}"),
        );
    }
}

#[test]
fn ac8_ratio_carrier_with_a_bad_root_reports_the_ratio_error() {
    for root_hz in [0.0, -220.0] {
        let mut p = params(0.0, Beat::Fixed(6.0), 10.0, 1.0);
        p.carrier = Carrier::Ratio {
            ratio: Ratio::new(3, 2).expect("3:2"),
            root_hz,
        };
        assert_err(
            &p,
            SR,
            |e| *e == SpectralError::Ratio(RatioError::InvalidFrequency),
            &format!("root {root_hz}"),
        );
    }
}

#[test]
fn ac8_carrier_outside_20_to_1000_hz_is_rejected() {
    for hz in [19.9, 1000.1, 0.0, -200.0] {
        let p = params(hz, Beat::Fixed(6.0), 10.0, 1.0);
        assert_err(
            &p,
            SR,
            |e| matches!(e, SpectralError::CarrierOutOfRange(_)),
            &format!("{hz} Hz"),
        );
    }
    let mut p = params(0.0, Beat::Fixed(6.0), 10.0, 1.0);
    p.carrier = Carrier::Ratio {
        ratio: Ratio::new(5, 1).expect("5:1"),
        root_hz: 220.0,
    };
    assert_err(
        &p,
        SR,
        |e| *e == SpectralError::CarrierOutOfRange(1100.0),
        "5:1 × 220 Hz",
    );
}

#[test]
fn ac8_beat_outside_half_to_40_hz_is_rejected_including_glide_ends() {
    for beat in [
        Beat::Fixed(0.4),
        Beat::Fixed(40.1),
        Beat::Glide { from: 0.2, to: 4.0 },
        Beat::Glide {
            from: 10.0,
            to: 41.0,
        },
    ] {
        let p = params(200.0, beat, 10.0, 1.0);
        assert_err(
            &p,
            SR,
            |e| matches!(e, SpectralError::BeatOutOfRange(_)),
            &format!("{beat:?}"),
        );
    }
}

#[test]
fn ac8_a_tone_at_or_above_nyquist_is_rejected() {
    let p = params(1000.0, Beat::Fixed(40.0), 10.0, 1.0);
    assert_err(
        &p,
        2000,
        |e| *e == SpectralError::AboveNyquist(1040.0),
        "1040 Hz at sr 2000",
    );
}

#[test]
fn ac8_duration_must_be_within_zero_and_an_hour() {
    for d in [0.0, -1.0, 3600.5] {
        let p = params(200.0, Beat::Fixed(6.0), d, 0.01);
        assert_err(
            &p,
            SR,
            |e| matches!(e, SpectralError::DurationOutOfRange(_)),
            &format!("{d} s"),
        );
    }
}

#[test]
fn ac8_fade_must_be_at_least_10_ms_and_at_most_half_the_duration() {
    for fade in [0.0, -1.0, 0.009, 5.01] {
        let p = params(200.0, Beat::Fixed(6.0), 10.0, fade);
        assert_err(
            &p,
            SR,
            |e| matches!(e, SpectralError::FadeOutOfRange(_)),
            &format!("fade {fade}"),
        );
    }
}

#[test]
fn ac8_level_must_be_within_zero_exclusive_and_one() {
    for level in [0.0f32, -0.1, 1.01] {
        let mut p = params(200.0, Beat::Fixed(6.0), 10.0, 1.0);
        p.level = level;
        assert_err(
            &p,
            SR,
            |e| matches!(e, SpectralError::LevelOutOfRange(_)),
            &format!("level {level}"),
        );
    }
}

#[test]
fn ac8_checks_run_in_the_documented_order() {
    let p = params(f64::NAN, Beat::Fixed(99.0), -1.0, -1.0);
    assert_err(
        &p,
        0,
        |e| matches!(e, SpectralError::InvalidSampleRate(0)),
        "sample rate first",
    );
    assert_err(
        &p,
        SR,
        |e| *e == SpectralError::NonFinite(Param::Carrier),
        "then non-finite",
    );
}

#[test]
fn ac8_the_edges_of_every_range_are_accepted() {
    let cases = [
        params(20.0, Beat::Fixed(0.5), 10.0, 1.0),
        params(1000.0, Beat::Fixed(40.0), 10.0, 1.0),
        params(
            200.0,
            Beat::Glide {
                from: 0.5,
                to: 40.0,
            },
            3600.0,
            0.01,
        ),
        params(200.0, Beat::Fixed(6.0), 10.0, 5.0),
    ];
    for p in cases {
        assert!(Binaural::new(&p, SR).is_ok(), "{p:?} must be accepted");
    }
    let mut full = params(200.0, Beat::Fixed(6.0), 10.0, 1.0);
    full.level = 1.0;
    assert!(
        Binaural::new(&full, SR).is_ok(),
        "level 1.0 must be accepted"
    );
}

// ------------------------------------------------- fill contract (SPEC §2)

#[test]
fn fill_writes_the_shorter_slice_and_returns_zero_when_done() {
    let p = params(200.0, Beat::Fixed(6.0), 0.1, 0.01);
    let mut b = Binaural::new(&p, SR).expect("valid params");
    let (mut l, mut r) = (vec![0.0f32; 100], vec![0.0f32; 50]);
    assert_eq!(
        b.fill(&mut l, &mut r),
        50,
        "mismatched slices write the shorter length"
    );
    let mut total = 50u64;
    let (mut l, mut r) = (vec![0.0f32; BLOCK], vec![0.0f32; BLOCK]);
    loop {
        let n = b.fill(&mut l, &mut r);
        if n == 0 {
            break;
        }
        total += n as u64;
    }
    assert_eq!(total, b.total_frames(), "exactly total_frames are produced");
    assert_eq!(
        b.fill(&mut l, &mut r),
        0,
        "an exhausted renderer keeps returning 0"
    );
}

// ---------------------------------------------------------------- AC9

#[test]
fn ac9_a_missing_directory_is_a_typed_error_and_leaves_nothing() {
    let dir = scratch_dir("ac9-missing");
    let path = dir.join("no-such-dir").join("out.wav");
    let result = write_stereo_wav(&path, SR, |_l: &mut [f32], _r: &mut [f32]| 0);
    assert!(
        matches!(result, Err(SessionError::Export(_))),
        "got {result:?}"
    );
    assert!(
        !path.exists() && !partial_of(&path).exists(),
        "nothing written"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn ac9_a_zero_sample_rate_is_a_typed_error() {
    let dir = scratch_dir("ac9-sr");
    let path = dir.join("out.wav");
    let result = write_stereo_wav(&path, 0, |_l: &mut [f32], _r: &mut [f32]| 0);
    assert!(
        matches!(result, Err(SessionError::Export(_))),
        "got {result:?}"
    );
    assert!(
        !path.exists() && !partial_of(&path).exists(),
        "nothing written"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[test]
fn ac9_a_read_only_directory_is_a_typed_error_and_leaves_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch_dir("ac9-readonly");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).expect("chmod");
    let path = dir.join("out.wav");
    let result = write_stereo_wav(&path, SR, |_l: &mut [f32], _r: &mut [f32]| 0);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("chmod back");
    assert!(
        matches!(result, Err(SessionError::Export(_))),
        "got {result:?}"
    );
    assert!(
        !path.exists() && !partial_of(&path).exists(),
        "nothing written"
    );
    let _ = std::fs::remove_dir_all(dir);
}
