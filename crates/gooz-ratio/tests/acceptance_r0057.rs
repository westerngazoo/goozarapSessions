//! R-0057 acceptance tests for the swing primitive (AC8), realized by
//! SPEC-0057 §2.2: `φ(i) = (i + δ(i)) / n`, `δ = 2s − 1` on odd steps.

use gooz_ratio::{BeatError, Swing};

const EPS: f64 = 1e-12;

#[test]
fn ac8_straight_swing_is_the_plain_grid() {
    for step in 0..32 {
        let phase = Swing::STRAIGHT.phase(step, 16).expect("16 steps");
        assert_eq!(phase, f64::from(step) / 16.0, "step {step}");
    }
}

#[test]
fn ac8_swing_delays_only_the_off_beats() {
    let swing = Swing::new(0.58).expect("in range");
    for step in 0..16u32 {
        let phase = swing.phase(step, 16).expect("16 steps");
        let straight = f64::from(step) / 16.0;
        if step % 2 == 0 {
            assert_eq!(phase, straight, "on-beat step {step} moved");
        } else {
            // 0.16 of a sixteenth late: 2·0.58 − 1.
            assert!((phase - straight - 0.16 / 16.0).abs() < EPS, "step {step}");
        }
    }
}

#[test]
fn ac8_two_thirds_is_the_triplet_shuffle() {
    let shuffle = Swing::new(2.0 / 3.0).expect("in range");
    // Each eighth (two sixteenths) splits 2:1, as an eighth-note triplet.
    let off = shuffle.phase(1, 16).expect("16 steps");
    assert!((off - (2.0 / 3.0) * (2.0 / 16.0)).abs() < EPS);
}

#[test]
fn ac8_steps_past_the_bar_continue_into_the_next() {
    let swing = Swing::new(0.6).expect("in range");
    let first = swing.phase(1, 16).expect("16 steps");
    let next_bar = swing.phase(17, 16).expect("16 steps");
    assert!((next_bar - first - 1.0).abs() < EPS);
}

#[test]
fn ac8_the_accepted_range_is_closed_from_straight_to_three_quarters() {
    assert_eq!(Swing::new(0.5).map(Swing::fraction), Ok(0.5));
    assert_eq!(Swing::new(0.75).map(Swing::fraction), Ok(0.75));
}

#[test]
fn ac8_rejected_swing_fractions() {
    for bad in [
        0.499,
        0.751,
        0.0,
        1.0,
        -0.5,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(Swing::new(bad), Err(BeatError::InvalidSwing), "{bad}");
    }
}

#[test]
fn ac8_a_bar_of_zero_steps_is_rejected() {
    assert_eq!(Swing::STRAIGHT.phase(0, 0), Err(BeatError::EmptyGrid));
    assert_eq!(
        Swing::new(0.58).expect("in range").phase(3, 0),
        Err(BeatError::EmptyGrid)
    );
}

#[test]
fn ac8_invalid_swing_is_a_displayable_error() {
    let message = BeatError::InvalidSwing.to_string();
    assert!(
        message.contains("0.5") && message.contains("0.75"),
        "{message}"
    );
}
