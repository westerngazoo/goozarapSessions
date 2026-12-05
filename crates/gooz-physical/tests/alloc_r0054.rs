//! R-0054 AC10: nothing allocates after construction (R2 standard, so the
//! future live/WASM path can call `fill` from an audio callback).
//!
//! A counting global allocator wraps the system one; this file is its own test
//! binary so no other test's allocations interfere, and it has one test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use gooz_physical::{
    BowedParams, BowedString, Clarinet, ClarinetParams, Flute, FluteParams, Note, Pitch,
    PluckedParams, PluckedPreset, PluckedString, Ratio, StringPreset, Voice,
};

struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: delegates every call to `System`, which upholds the `GlobalAlloc`
// contract; the counter is a relaxed atomic with no effect on the allocation.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: same layout the caller passed, forwarded unchanged.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` came from `System.alloc` with this `layout` (via `alloc` above).
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn fill_never_allocates() {
    let r = |n, d| Pitch::Ratio {
        ratio: Ratio::new(n, d).expect("ratio"),
        root_hz: 220.0,
    };
    let mut phrase = vec![
        Note::new(r(1, 1), 0.0, 1.0),
        Note::new(r(7, 6), 1.0, 1.0),
        Note::new(r(3, 2), 2.5, 1.0),
    ];
    phrase[2].glide_secs = 0.3;
    // The flute plays it an octave up (its range starts at C4).
    let high: Vec<Note> = phrase
        .iter()
        .map(|n| match n.pitch {
            Pitch::Ratio { ratio, .. } => Note {
                pitch: Pitch::Ratio {
                    ratio,
                    root_hz: 440.0,
                },
                ..*n
            },
            Pitch::Hz(_) => *n,
        })
        .collect();
    let mut voices: Vec<Box<dyn Voice>> = vec![
        Box::new(
            BowedString::new(&phrase, &BowedParams::new(StringPreset::Violin), 48_000)
                .expect("valid"),
        ),
        Box::new(Clarinet::new(&phrase, &ClarinetParams::new(), 48_000).expect("valid")),
        // R-0056: the flute and the bending guitar (the harp cannot take this phrase's glide).
        Box::new(Flute::new(&high, &FluteParams::new(), 48_000).expect("valid")),
        Box::new(
            PluckedString::new(
                &phrase,
                &PluckedParams::new(PluckedPreset::NylonGuitar),
                48_000,
            )
            .expect("valid"),
        ),
    ];
    let mut block = vec![0.0f32; 512];
    for v in &mut voices {
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        while v.fill(&mut block) > 0 {}
        let after = ALLOCATIONS.load(Ordering::Relaxed);
        assert_eq!(after, before, "fill allocated {} times", after - before);
    }

    // R-0055 AC3: scheduling into and rendering live voices never allocates either.
    let mut violin =
        BowedString::live(&BowedParams::new(StringPreset::Violin), 48_000, 64).expect("live");
    let mut clarinet = Clarinet::live(&ClarinetParams::new(), 48_000, 64).expect("live");
    let mut flute = Flute::live(&FluteParams::new(), 48_000, 64).expect("live");
    let mut harp =
        PluckedString::live(&PluckedParams::new(PluckedPreset::Harp), 48_000, 64).expect("live");
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    for (i, n) in phrase.iter().enumerate() {
        violin.schedule(n).expect("schedulable");
        clarinet.schedule(n).expect("schedulable");
        flute.schedule(&high[i]).expect("schedulable");
        let mut plain = *n;
        plain.glide_secs = 0.0;
        harp.schedule(&plain).expect("schedulable");
        for _ in 0..(i + 1) * 100 {
            violin.fill(&mut block[..128]);
            clarinet.fill(&mut block[..128]);
            flute.fill(&mut block[..128]);
            harp.fill(&mut block[..128]);
        }
    }
    let after = ALLOCATIONS.load(Ordering::Relaxed);
    assert_eq!(
        after,
        before,
        "live schedule/fill allocated {} times",
        after - before
    );
}
