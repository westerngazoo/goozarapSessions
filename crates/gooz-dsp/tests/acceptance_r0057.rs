//! R-0057 acceptance tests for the signal primitives (AC8), realized by
//! SPEC-0057 §2.3–§2.5: one-pole [`LowPass`] / [`HighPass`] with a looped
//! mode, [`mix_wrapped`] and [`stage_loudness`].
//!
//! Filter magnitudes are checked against the closed-form response of the
//! one-pole, `|H(ω)| = a / |1 − (1 − a)·e^(−jω)|`, computed here from the
//! formula SPEC-0057 pins, not from the code under test.

use std::f64::consts::TAU;

use gooz_dsp::{DspError, HighPass, LowPass, mix_wrapped, stage_loudness};

const RATE: u32 = 48_000;

fn sine(hz: f64, secs: f64, rate: u32) -> Vec<f32> {
    let n = (secs * f64::from(rate)) as usize;
    (0..n)
        .map(|i| (TAU * hz * i as f64 / f64::from(rate)).sin() as f32)
        .collect()
}

/// Peak magnitude over the second half (past the filter's transient).
fn settled_peak(buf: &[f32]) -> f64 {
    buf[buf.len() / 2..]
        .iter()
        .fold(0.0f64, |m, &x| m.max(f64::from(x).abs()))
}

fn db(x: f64) -> f64 {
    20.0 * x.log10()
}

/// The one-pole low-pass magnitude at `hz`, from SPEC-0057 §2.3.
fn lowpass_magnitude(cutoff: f64, hz: f64, rate: u32) -> f64 {
    let a = 1.0 - (-TAU * cutoff / f64::from(rate)).exp();
    let w = TAU * hz / f64::from(rate);
    let (re, im) = (1.0 - (1.0 - a) * w.cos(), (1.0 - a) * w.sin());
    a / (re * re + im * im).sqrt()
}

/// A deterministic noise-like period (an LCG), to stand in for a loop.
fn period(len: usize, seed: u64) -> Vec<f32> {
    let mut state = seed;
    (0..len)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((state >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
        })
        .collect()
}

// --- LowPass / HighPass -----------------------------------------------------

#[test]
fn ac8_lowpass_passes_dc_and_attenuates_a_decade_up_by_about_20_db() {
    let cutoff = 200.0;
    let mut dc = vec![0.7f32; RATE as usize];
    LowPass::new(cutoff, RATE)
        .expect("valid")
        .process(&mut dc)
        .expect("finite");
    assert!((dc[dc.len() - 1] - 0.7).abs() < 1e-6);

    let mut tone = sine(10.0 * cutoff, 1.0, RATE);
    LowPass::new(cutoff, RATE)
        .expect("valid")
        .process(&mut tone)
        .expect("finite");
    let measured = db(settled_peak(&tone));
    let expected = db(lowpass_magnitude(cutoff, 10.0 * cutoff, RATE));
    assert!(
        (measured - expected).abs() < 0.1,
        "{measured} vs {expected} dB"
    );
    assert!((-21.0..-19.0).contains(&measured), "{measured} dB");
}

#[test]
fn ac8_lowpass_is_about_minus_3_db_at_its_cutoff() {
    let cutoff = 300.0;
    let mut tone = sine(cutoff, 1.0, RATE);
    LowPass::new(cutoff, RATE)
        .expect("valid")
        .process(&mut tone)
        .expect("finite");
    let measured = db(settled_peak(&tone));
    assert!((measured + 3.0).abs() < 0.2, "{measured} dB");
}

#[test]
fn ac8_highpass_removes_dc_and_passes_a_decade_up() {
    let cutoff = 40.0;
    let mut dc = vec![0.5f32; RATE as usize];
    HighPass::new(cutoff, RATE)
        .expect("valid")
        .process(&mut dc)
        .expect("finite");
    assert!(dc[dc.len() - 1].abs() < 1e-6);

    let mut tone = sine(10.0 * cutoff, 1.0, RATE);
    HighPass::new(cutoff, RATE)
        .expect("valid")
        .process(&mut tone)
        .expect("finite");
    let measured = db(settled_peak(&tone));
    assert!((-0.5..0.1).contains(&measured), "{measured} dB");
}

#[test]
fn ac8_highpass_is_the_complement_of_the_lowpass() {
    let input = period(4_096, 9);
    let (mut low, mut high) = (input.clone(), input.clone());
    LowPass::new(1_000.0, RATE)
        .expect("valid")
        .process(&mut low)
        .expect("finite");
    HighPass::new(1_000.0, RATE)
        .expect("valid")
        .process(&mut high)
        .expect("finite");
    for ((x, l), h) in input.iter().zip(&low).zip(&high) {
        assert!((x - (l + h)).abs() < 1e-6);
    }
}

#[test]
fn ac8_block_by_block_equals_one_call() {
    let input = period(10_000, 3);
    let mut whole = input.clone();
    let mut lp = LowPass::new(2_400.0, 22_050).expect("valid");
    lp.process(&mut whole).expect("finite");

    let mut blocks = input;
    let mut lp = LowPass::new(2_400.0, 22_050).expect("valid");
    for block in blocks.chunks_mut(128) {
        lp.process(block).expect("finite");
    }
    assert_eq!(whole, blocks);
}

/// Filtering a period looped must equal the steady state reached by filtering
/// the periodic signal for a long time — here, the last of 400 repetitions.
#[test]
fn ac8_looped_mode_equals_the_periodic_steady_state() {
    let one = period(1_000, 5);
    for cutoff in [40.0, 2_400.0, 9_000.0] {
        let mut long: Vec<f32> = one.iter().copied().cycle().take(400 * one.len()).collect();
        LowPass::new(cutoff, 22_050)
            .expect("valid")
            .process(&mut long)
            .expect("finite");
        let steady = &long[long.len() - one.len()..];

        let mut looped = one.clone();
        LowPass::new(cutoff, 22_050)
            .expect("valid")
            .process_looped(&mut looped)
            .expect("finite");
        for (i, (a, b)) in looped.iter().zip(steady).enumerate() {
            assert!((a - b).abs() < 1e-5, "{cutoff} Hz, sample {i}: {a} vs {b}");
        }

        let mut long_hp: Vec<f32> = one.iter().copied().cycle().take(400 * one.len()).collect();
        HighPass::new(cutoff, 22_050)
            .expect("valid")
            .process(&mut long_hp)
            .expect("finite");
        let mut looped_hp = one.clone();
        HighPass::new(cutoff, 22_050)
            .expect("valid")
            .process_looped(&mut looped_hp)
            .expect("finite");
        for (a, b) in looped_hp.iter().zip(&long_hp[long_hp.len() - one.len()..]) {
            assert!((a - b).abs() < 1e-5, "high-pass {cutoff} Hz: {a} vs {b}");
        }
    }
}

#[test]
fn ac8_looped_mode_on_an_empty_buffer_is_a_no_op() {
    let mut empty: [f32; 0] = [];
    assert_eq!(
        LowPass::new(100.0, RATE)
            .expect("valid")
            .process_looped(&mut empty),
        Ok(())
    );
}

#[test]
fn ac8_rejected_filter_settings() {
    for cutoff in [0.0, -40.0, f64::NAN, f64::INFINITY, 24_000.0, 30_000.0] {
        assert_eq!(
            LowPass::new(cutoff, RATE),
            Err(DspError::InvalidCutoff),
            "{cutoff}"
        );
        assert_eq!(
            HighPass::new(cutoff, RATE),
            Err(DspError::InvalidCutoff),
            "{cutoff}"
        );
    }
    assert_eq!(LowPass::new(100.0, 0), Err(DspError::InvalidSampleRate));
    assert_eq!(HighPass::new(100.0, 0), Err(DspError::InvalidSampleRate));
}

#[test]
fn ac8_a_non_finite_sample_is_rejected_and_changes_nothing() {
    let warm = period(256, 1);
    let next = period(256, 2);

    let mut reference = LowPass::new(500.0, RATE).expect("valid");
    reference.process(&mut warm.clone()).expect("finite");
    let mut expected = next.clone();
    reference.process(&mut expected).expect("finite");

    let mut lp = LowPass::new(500.0, RATE).expect("valid");
    lp.process(&mut warm.clone()).expect("finite");
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut poisoned = vec![0.1, bad, 0.2];
        assert_eq!(lp.process(&mut poisoned), Err(DspError::NonFiniteSample));
        assert_eq!(poisoned[0], 0.1, "buffer touched");
        assert_eq!(
            lp.process_looped(&mut poisoned),
            Err(DspError::NonFiniteSample)
        );
        let mut hp = HighPass::new(500.0, RATE).expect("valid");
        assert_eq!(hp.process(&mut poisoned), Err(DspError::NonFiniteSample));
        assert_eq!(
            hp.process_looped(&mut poisoned),
            Err(DspError::NonFiniteSample)
        );
    }
    // The state survived: the next good block matches the reference.
    let mut got = next;
    lp.process(&mut got).expect("finite");
    assert_eq!(got, expected);
}

// --- mix_wrapped ------------------------------------------------------------

#[test]
fn ac8_mix_wrapped_folds_a_tail_back_onto_the_start() {
    let mut lp = [0.0f32; 5];
    mix_wrapped(&mut lp, &[1.0, 1.0, 1.0], 3, 2.0).expect("valid");
    assert_eq!(lp, [2.0, 0.0, 0.0, 2.0, 2.0]);
}

#[test]
fn ac8_mix_wrapped_folds_a_tail_longer_than_the_loop_many_times() {
    let mut lp = [0.0f32; 3];
    let src: Vec<f32> = (1..=10).map(|i| i as f32).collect();
    mix_wrapped(&mut lp, &src, 7, 1.0).expect("valid");
    // Offset 7 mod 3 = 1: samples land on 1,2,0,1,2,0,1,2,0,1.
    assert_eq!(
        lp,
        [3.0 + 6.0 + 9.0, 1.0 + 4.0 + 7.0 + 10.0, 2.0 + 5.0 + 8.0]
    );
}

#[test]
fn ac8_mix_wrapped_of_an_empty_source_changes_nothing() {
    let mut lp = [0.5f32; 3];
    mix_wrapped(&mut lp, &[], 2, 1.0).expect("valid");
    assert_eq!(lp, [0.5; 3]);
}

#[test]
fn ac8_rejected_wrapped_mixes() {
    assert_eq!(
        mix_wrapped(&mut [], &[1.0], 0, 1.0),
        Err(DspError::EmptySignal)
    );
    let mut lp = [0.25f32; 4];
    for gain in [f32::NAN, f32::INFINITY] {
        assert_eq!(
            mix_wrapped(&mut lp, &[1.0], 0, gain),
            Err(DspError::InvalidLevel)
        );
    }
    assert_eq!(
        mix_wrapped(&mut lp, &[1.0, f32::NAN], 0, 1.0),
        Err(DspError::NonFiniteSample)
    );
    assert_eq!(lp, [0.25; 4], "dst touched on error");
}

// --- stage_loudness ---------------------------------------------------------

fn rms(buf: &[f32]) -> f64 {
    (buf.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>() / buf.len() as f64).sqrt()
}

#[test]
fn ac8_stage_loudness_reaches_the_rms_target_when_the_peak_allows() {
    let mut tone: Vec<f32> = sine(220.0, 1.0, RATE).iter().map(|x| x * 0.01).collect();
    let gain = stage_loudness(&mut tone, 0.1, 0.631).expect("valid");
    assert!((rms(&tone) - 0.1).abs() < 1e-4, "{}", rms(&tone));
    assert!(gain > 1.0);
}

#[test]
fn ac8_stage_loudness_stops_at_the_peak_ceiling() {
    let mut spiky = vec![0.001f32; 1_000];
    spiky[500] = 0.9;
    let gain = stage_loudness(&mut spiky, 0.1, 0.631).expect("valid");
    let peak = spiky.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    assert!(peak <= 0.631, "{peak}");
    assert!((peak - 0.631).abs() < 1e-6);
    assert!((gain - 0.631 / 0.9).abs() < 1e-6);
    assert!(rms(&spiky) < 0.1);
}

#[test]
fn ac8_rejected_loudness_stagings() {
    let original = vec![0.2f32, -0.1, 0.05];
    for (target, ceiling) in [
        (0.0, 0.5),
        (0.1, 0.0),
        (-0.1, 0.5),
        (0.1, 1.5),
        (f32::NAN, 0.5),
        (0.1, f32::INFINITY),
    ] {
        let mut buf = original.clone();
        assert_eq!(
            stage_loudness(&mut buf, target, ceiling),
            Err(DspError::InvalidLevel),
            "{target} / {ceiling}"
        );
        assert_eq!(buf, original);
    }
    assert_eq!(
        stage_loudness(&mut [], 0.1, 0.5),
        Err(DspError::EmptySignal)
    );
    let mut poisoned = vec![0.2f32, f32::NAN];
    assert_eq!(
        stage_loudness(&mut poisoned, 0.1, 0.5),
        Err(DspError::NonFiniteSample)
    );
    assert_eq!(poisoned[0], 0.2);
    let mut silence = vec![0.0f32; 64];
    assert_eq!(
        stage_loudness(&mut silence, 0.1, 0.5),
        Err(DspError::Silent)
    );
    assert_eq!(silence, vec![0.0; 64]);
}

#[test]
fn ac8_new_errors_are_displayable() {
    assert!(DspError::InvalidCutoff.to_string().contains("Nyquist"));
    assert!(DspError::InvalidLevel.to_string().contains("(0, 1]"));
}
