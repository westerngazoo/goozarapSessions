//! R-0055 acceptance tests through the exported functions (SPEC-0055 §6),
//! run on the host: the same functions the AudioWorklet calls. Each test runs
//! on its own thread, so each gets a fresh thread-local engine.

use gooz_physical::{BowedParams, BowedString, Note, Pitch, StringPreset, Voice};
use gooz_physical_wasm::{
    BLOCK, MAX_VOICES, code, gp_add_voice, gp_init, gp_now, gp_output, gp_render, gp_schedule,
    output,
};

const SR: u32 = 48_000;

#[test]
fn nothing_works_before_init_and_init_is_once() {
    assert_eq!(gp_render(128), code::NOT_INITIALISED);
    assert_eq!(gp_add_voice(0), code::NOT_INITIALISED);
    assert_eq!(
        gp_schedule(0, 440.0, 0.0, 1.0, 0.6, 0.0),
        code::NOT_INITIALISED
    );
    assert!(gp_output().is_null());
    assert!(gp_now() < 0.0);
    assert_eq!(gp_init(0), code::INVALID_SAMPLE_RATE);
    assert_eq!(gp_init(192_001), code::INVALID_SAMPLE_RATE);
    assert_eq!(gp_init(SR), 0);
    assert_eq!(gp_init(SR), code::ALREADY_INITIALISED);
    assert!(!gp_output().is_null());
}

#[test]
fn voices_are_added_by_kind_up_to_the_limit() {
    assert_eq!(gp_init(SR), 0);
    assert_eq!(gp_add_voice(9), code::UNKNOWN_KIND);
    for i in 0..MAX_VOICES {
        assert_eq!(gp_add_voice((i % 4) as u32), i as i32);
    }
    assert_eq!(gp_add_voice(0), code::NO_SUCH_VOICE);
    assert_eq!(
        gp_schedule(MAX_VOICES as u32, 440.0, 0.0, 1.0, 0.6, 0.0),
        code::NO_SUCH_VOICE
    );
    assert_eq!(gp_render(129), code::TOO_MANY_FRAMES);
}

#[test]
fn ac1_the_bridge_renders_what_the_phrase_path_renders() {
    // A legato violin line with a glide, scheduled one note at a time 0.6 s ahead.
    let notes: Vec<(f64, f64, f64, f64)> = vec![
        (220.0, 0.0, 1.0, 0.0),
        (256.666_666_666_666_7, 1.0, 1.0, 0.0),
        (308.0, 2.0, 1.2, 0.0),
        (330.0, 3.2, 1.2, 0.25),
        (385.0, 4.4, 1.4, 0.0),
        (220.0, 6.5, 1.5, 0.0),
    ];
    let phrase: Vec<Note> = notes
        .iter()
        .map(|&(hz, start, dur, glide)| Note {
            pitch: Pitch::Hz(hz),
            start_secs: start,
            duration_secs: dur,
            dynamics: 0.7,
            glide_secs: glide,
        })
        .collect();
    let mut offline_voice =
        BowedString::new(&phrase, &BowedParams::new(StringPreset::Violin), SR).expect("valid");
    let frames = offline_voice.total_frames() as usize;
    let mut offline = vec![0.0f32; frames];
    offline_voice.fill(&mut offline);

    assert_eq!(gp_init(SR), 0);
    assert_eq!(gp_add_voice(0), 0);
    let mut online = Vec::with_capacity(frames);
    let (mut next, mut block) = (0, [0.0f32; BLOCK]);
    while online.len() < frames {
        while next < notes.len() && notes[next].1 < gp_now() + 0.6 {
            let (hz, start, dur, glide) = notes[next];
            assert_eq!(gp_schedule(0, hz, start, dur, 0.7, glide), 0);
            next += 1;
        }
        let n = BLOCK.min(frames - online.len());
        assert_eq!(gp_render(n as u32), 0);
        assert_eq!(output(0, &mut block[..n]), 0);
        online.extend_from_slice(&block[..n]);
    }
    assert!(offline.iter().any(|&x| x.abs() > 0.05));
    assert_eq!(online, offline);
    assert!((gp_now() - frames as f64 / f64::from(SR)).abs() < 1e-9);
}

#[test]
fn ac2_rejections_come_back_as_codes() {
    assert_eq!(gp_init(SR), 0);
    assert_eq!(gp_add_voice(3), 0); // clarinet
    assert_eq!(gp_schedule(0, 293.7, 0.1, 1.0, 0.6, 0.0), 0);
    assert_eq!(gp_schedule(0, 293.7, 0.5, 1.0, 0.6, 0.0), code::OVERLAP);
    assert_eq!(
        gp_schedule(0, 50.0, 2.0, 1.0, 0.6, 0.0),
        code::PITCH_OUT_OF_RANGE
    );
    assert_eq!(
        gp_schedule(0, f64::NAN, 2.0, 1.0, 0.6, 0.0),
        code::NON_FINITE
    );
    assert_eq!(gp_schedule(0, 293.7, 2.0, 0.0, 0.6, 0.0), code::BAD_TIMING);
    assert_eq!(gp_schedule(0, 293.7, 2.0, 1.0, 1.5, 0.0), code::DYNAMICS);
    assert_eq!(gp_schedule(0, 293.7, 2.0, 1.0, 0.6, 3.0), code::GLIDE);
    let mut peak = 0.0f32;
    let mut block = [0.0f32; BLOCK];
    for _ in 0..(SR as usize / BLOCK) {
        assert_eq!(gp_render(128), 0);
        assert_eq!(output(0, &mut block), 0);
        peak = block.iter().fold(peak, |m, x| m.max(x.abs()));
    }
    assert!(
        peak > 0.05,
        "the accepted note still plays after the rejections"
    );
    assert_eq!(gp_schedule(0, 293.7, 0.5, 0.2, 0.6, 0.0), code::OVERLAP);
    assert_eq!(gp_schedule(0, 293.7, 1.15, 0.2, 0.6, 0.0), 0);
    for _ in 0..(SR as usize / BLOCK) {
        assert_eq!(gp_render(128), 0);
    }
    assert_eq!(gp_schedule(0, 293.7, 1.5, 0.2, 0.6, 0.0), code::LATE);
}
