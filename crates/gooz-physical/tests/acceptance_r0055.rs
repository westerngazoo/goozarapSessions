//! R-0055 acceptance tests on the Rust side: live voices (SPEC-0055 §6).
//!
//! The browser feeds notes one at a time, ahead of time, and pulls 128-frame
//! blocks. These tests do exactly that and compare with the R-0054 phrase path.

use gooz_physical::{
    BowedParams, BowedString, Clarinet, ClarinetParams, Field, MAX_QUEUE, Note, PhysicalError,
    Pitch, Ratio, StringPreset, Voice,
};

const SR: u32 = 48_000;
const BLOCK: usize = 128;
/// How far ahead the demo schedules, in seconds.
const LOOKAHEAD: f64 = 0.6;

fn ratio(n: u64, d: u64, root_hz: f64) -> Pitch {
    Pitch::Ratio {
        ratio: Ratio::new(n, d).expect("ratio"),
        root_hz,
    }
}

/// The trench's blues motif, as in R-0054's tests, repeated twice with a gap.
fn motif_twice(root: f64) -> Vec<Note> {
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
    let mut notes = Vec::new();
    for start in [0.0, 12.0] {
        let mut t = start;
        for &(n, d, dur, glide) in &steps {
            notes.push(Note {
                pitch: ratio(n, d, root),
                start_secs: t,
                duration_secs: dur,
                dynamics: 0.7,
                glide_secs: glide,
            });
            t += dur;
        }
    }
    notes
}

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

/// Renders a live voice in 128-frame blocks, scheduling each note `LOOKAHEAD` before it starts.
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
        assert_eq!(
            v.fill(&mut out[done..end]),
            end - done,
            "a live voice always fills the block"
        );
        done = end;
    }
    out
}

#[test]
fn ac1_live_violin_equals_the_phrase_render() {
    let notes = motif_twice(220.0);
    let p = BowedParams::new(StringPreset::Violin);
    let mut phrase = BowedString::new(&notes, &p, SR).expect("valid phrase");
    let frames = phrase.total_frames() as usize;
    let offline = render_all(&mut phrase, frames);
    let live = BowedString::live(&p, SR, 64).expect("valid live voice");
    let online = render_live(
        live,
        |v, n| v.schedule(n).expect("schedulable"),
        &notes,
        frames,
    );
    assert!(
        offline.iter().any(|&x| x.abs() > 0.05),
        "the render must be sounding"
    );
    assert_eq!(online, offline, "live and offline must be sample-identical");
}

#[test]
fn ac1_live_clarinet_equals_the_phrase_render() {
    let notes = motif_twice(220.0);
    let p = ClarinetParams::new();
    let mut phrase = Clarinet::new(&notes, &p, SR).expect("valid phrase");
    let frames = phrase.total_frames() as usize;
    let offline = render_all(&mut phrase, frames);
    let live = Clarinet::live(&p, SR, 64).expect("valid live voice");
    let online = render_live(
        live,
        |v, n| v.schedule(n).expect("schedulable"),
        &notes,
        frames,
    );
    assert_eq!(online, offline, "live and offline must be sample-identical");
}

fn note(hz: f64, start: f64, dur: f64) -> Note {
    Note::new(Pitch::Hz(hz), start, dur)
}

#[test]
fn ac2_bad_notes_are_rejected_and_the_voice_keeps_playing() {
    let mut v = BowedString::live(&BowedParams::new(StringPreset::Violin), SR, 4).expect("live");
    v.schedule(&note(440.0, 0.0, 1.0)).expect("first note");
    assert_eq!(
        v.schedule(&note(440.0, 0.5, 1.0)),
        Err(PhysicalError::Overlap { note: 0 })
    );
    assert!(matches!(
        v.schedule(&note(100.0, 1.0, 1.0)),
        Err(PhysicalError::PitchOutOfRange { .. })
    ));
    assert_eq!(
        v.schedule(&note(f64::NAN, 1.0, 1.0)),
        Err(PhysicalError::NonFinite {
            note: Some(0),
            field: Field::Pitch
        })
    );
    let mut block = vec![0.0f32; 24_000];
    v.fill(&mut block); // half a second in
    assert!(
        block.iter().any(|&x| x.abs() > 0.05),
        "the first note still plays after rejections"
    );
    assert!(matches!(v.schedule(&note(440.0, 1.1, 1.0)), Ok(())));
    assert!(matches!(
        BowedString::live(&BowedParams::new(StringPreset::Violin), SR, 4)
            .expect("live")
            .schedule(&note(440.0, -1.0, 1.0)),
        Err(PhysicalError::BadTiming { note: 0 })
    ));
    // A note that should already have started is late.
    let mut late = Clarinet::live(&ClarinetParams::new(), SR, 4).expect("live");
    late.fill(&mut block);
    assert!(matches!(
        late.schedule(&note(293.7, 0.2, 1.0)),
        Err(PhysicalError::Late { .. })
    ));
    // A full queue refuses more.
    let mut full = Clarinet::live(&ClarinetParams::new(), SR, 2).expect("live");
    full.schedule(&note(293.7, 1.0, 0.5)).expect("1");
    full.schedule(&note(293.7, 2.0, 0.5)).expect("2");
    assert_eq!(
        full.schedule(&note(293.7, 3.0, 0.5)),
        Err(PhysicalError::QueueFull)
    );
}

#[test]
fn ac2_capacity_is_validated() {
    let p = BowedParams::new(StringPreset::Violin);
    for cap in [0, MAX_QUEUE + 1] {
        assert_eq!(
            BowedString::live(&p, SR, cap).expect_err("bad capacity"),
            PhysicalError::ParamOutOfRange(Field::QueueCapacity)
        );
    }
    assert_eq!(
        BowedString::live(&p, 0, 8).expect_err("bad rate"),
        PhysicalError::InvalidSampleRate(0)
    );
}

#[test]
fn ac4_idle_is_exact_silence_and_a_finished_note_returns_to_it() {
    let mut v =
        BowedString::live(&BowedParams::new(StringPreset::Contrabass), SR, 8).expect("live");
    let idle = render_all(&mut v, 10 * SR as usize);
    assert!(
        idle.iter().all(|&x| x == 0.0),
        "an idle voice is exact zeros"
    );
    v.schedule(&note(55.0, 10.5, 1.0)).expect("note");
    let rest = render_all(&mut v, 12 * SR as usize);
    assert!(rest.iter().all(|x| x.is_finite() && x.abs() < 1.0));
    assert!(rest.iter().any(|&x| x.abs() > 0.05), "the note sounds");
    let tail = &rest[rest.len() - SR as usize..];
    assert!(
        tail.iter().all(|&x| x == 0.0),
        "after ringing out the voice is exact zeros again"
    );
}
