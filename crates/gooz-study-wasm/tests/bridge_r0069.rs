//! R-0069 / SPEC-0069 §3.1: the bridge's contract, through the exports the
//! page calls (`gs_loop`, `gs_error`, `gs_output`) and the pure core.

use gooz_study_wasm::{code, gs_error, gs_loop, gs_output, render};

const RATE: u32 = 22_050;

fn copy_out(len: u32) -> Vec<f32> {
    // SAFETY: `gs_output` points at `len` samples that `gs_loop` just stored
    // and nothing has touched since (single-threaded test).
    unsafe { std::slice::from_raw_parts(gs_output(), len as usize) }.to_vec()
}

#[test]
fn a_loop_has_the_length_of_its_bars_and_is_sound() {
    let len = gs_loop(0, 0.5, 2, 1, 8, RATE);
    assert!(len > 0);
    assert_eq!(gs_error(), code::OK);
    let out = copy_out(len);
    assert_eq!(out.len(), len as usize);
    assert!(
        out.iter().all(|s| s.is_finite() && s.abs() < 0.708),
        "finite, under -3 dBFS"
    );
    // 8 bars at 77 BPM: 8 * 4 * 60 / 77 s.
    let want = (8.0 * 4.0 * 60.0 / 77.0 * f64::from(RATE)).round() as u32;
    assert_eq!(len, want);
}

#[test]
fn the_same_seed_gives_the_same_loop_and_another_differs() {
    let a = render(1, 0.25, 1, 42, 4, RATE).unwrap();
    assert_eq!(a, render(1, 0.25, 1, 42, 4, RATE).unwrap());
    assert_ne!(a, render(1, 0.25, 1, 43, 4, RATE).unwrap());
}

#[test]
fn the_seam_is_no_bigger_than_the_loops_largest_inner_step() {
    for style in 0..3 {
        let a = render(style, 0.5, 1, 9, 4, RATE).unwrap();
        let inner = a
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max);
        let seam = (a[0] - a[a.len() - 1]).abs();
        assert!(seam <= inner, "style {style}: seam {seam} > {inner}");
    }
}

#[test]
fn bad_input_returns_zero_and_a_code() {
    for (args, want) in [
        ((0, 0.5, 2, 1, 4, 0), code::INVALID_SAMPLE_RATE),
        ((0, 0.5, 2, 1, 0, RATE), code::INVALID_BARS),
        ((0, 1.5, 2, 1, 4, RATE), code::INVALID_ENERGY),
        ((0, f32::NAN, 2, 1, 4, RATE), code::INVALID_ENERGY),
        ((7, 0.5, 2, 1, 4, RATE), code::UNKNOWN_STYLE),
        ((0, 0.5, 7, 1, 4, RATE), code::UNKNOWN_KICK),
    ] {
        let (s, e, k, seed, b, r) = args;
        assert_eq!(gs_loop(s, e, k, seed, b, r), 0, "{args:?}");
        assert_eq!(gs_error(), want, "{args:?}");
    }
    // A good call clears the error again.
    assert!(gs_loop(0, 0.5, 2, 1, 1, RATE) > 0);
    assert_eq!(gs_error(), code::OK);
}
