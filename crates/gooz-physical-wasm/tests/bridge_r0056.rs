//! R-0056 AC8 on the host: the bridge offers the flute, the harp and the
//! nylon guitar (kinds 4–6), and the harp's refusal to bend comes back as a code.
//!
//! Each test runs on its own thread, so each gets its own thread-local engine.

use gooz_physical::{Flute, FluteParams, Note, Pitch, Voice};
use gooz_physical_wasm::{
    BLOCK, MAX_VOICES, code, gp_add_voice, gp_init, gp_now, gp_render, gp_schedule, output,
};

const SR: u32 = 48_000;

/// Renders `secs` seconds and returns each voice's peak.
fn peaks(voices: usize, secs: f64) -> Vec<f32> {
    let mut peak = vec![0.0f32; voices];
    let mut block = [0.0f32; BLOCK];
    for _ in 0..(secs * f64::from(SR)) as usize / BLOCK {
        assert_eq!(gp_render(BLOCK as u32), 0);
        for (v, p) in peak.iter_mut().enumerate() {
            assert_eq!(output(v, &mut block), 0);
            *p = block.iter().fold(*p, |m, x| m.max(x.abs()));
        }
    }
    peak
}

#[test]
fn the_new_kinds_play() {
    assert_eq!(MAX_VOICES, 16);
    assert_eq!(gp_init(SR), 0);
    assert_eq!(gp_add_voice(7), code::UNKNOWN_KIND);
    for (i, kind) in [4, 5, 6].into_iter().enumerate() {
        assert_eq!(gp_add_voice(kind), i as i32);
    }
    assert_eq!(gp_schedule(0, 587.3, 0.1, 1.0, 0.7, 0.0), 0); // flute
    assert_eq!(gp_schedule(1, 196.0, 0.1, 1.0, 0.7, 0.0), 0); // harp
    assert_eq!(gp_schedule(2, 196.0, 0.1, 0.5, 0.7, 0.0), 0); // guitar
    assert_eq!(gp_schedule(2, 220.0, 0.6, 0.5, 0.7, 0.2), 0); // a bend
    for (v, p) in peaks(3, 1.2).into_iter().enumerate() {
        assert!(p > 0.05, "voice {v} is silent (peak {p})");
        assert!(p < 1.0, "voice {v} left (-1, 1)");
    }
}

#[test]
fn a_harp_bend_is_refused_with_its_code() {
    assert_eq!(gp_init(SR), 0);
    assert_eq!(gp_add_voice(5), 0);
    assert_eq!(
        gp_schedule(0, 220.0, 0.1, 1.0, 0.6, 0.1),
        code::GLIDE_NOT_SUPPORTED
    );
    assert_eq!(gp_schedule(0, 220.0, 0.1, 1.0, 0.6, 0.0), 0);
    assert_eq!(
        gp_schedule(0, 20.0, 2.0, 1.0, 0.6, 0.0),
        code::PITCH_OUT_OF_RANGE
    );
}

#[test]
fn the_bridge_flute_renders_what_the_phrase_path_renders() {
    let notes = [
        (587.3, 0.0, 1.0, 0.0),
        (685.2, 1.0, 1.0, 0.0),
        (783.0, 2.0, 1.0, 0.2),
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
    let mut offline_voice = Flute::new(&phrase, &FluteParams::new(), SR).expect("valid");
    let frames = offline_voice.total_frames() as usize;
    let mut offline = vec![0.0f32; frames];
    offline_voice.fill(&mut offline);

    assert_eq!(gp_init(SR), 0);
    assert_eq!(gp_add_voice(4), 0);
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
}
