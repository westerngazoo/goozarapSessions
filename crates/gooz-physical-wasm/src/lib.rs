//! WebAssembly bridge for `gooz-physical` (R-0055 / SPEC-0055).
//!
//! Plain `extern "C"` exports, no `wasm-bindgen`. One engine per module
//! instance lives in a thread-local (`AudioWorkletProcessor` owns its
//! instance), so no export dereferences a pointer and none needs `unsafe`
//! code. JavaScript reads the voices' output through [`gp_output`]: a pointer
//! into WebAssembly memory to a buffer allocated by [`gp_init`] and never
//! moved; voice `v`'s block starts at `v × 128`.
//!
//! Every export returns 0 (or a non-negative value) on success and a negative
//! code on failure; the codes are listed in [`code`] and mirrored in
//! `js/worklet.js`. Nothing panics across the boundary.

mod engine;

use std::cell::RefCell;

pub use engine::{BLOCK, Engine, MAX_VOICES, code, error_code};

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
}

fn with_engine<T>(f: impl FnOnce(&mut Engine) -> Result<T, i32>) -> Result<T, i32> {
    ENGINE.with_borrow_mut(|e| match e {
        Some(engine) => f(engine),
        None => Err(code::NOT_INITIALISED),
    })
}

fn status(r: Result<(), i32>) -> i32 {
    r.err().unwrap_or(0)
}

// The exports below use `#[unsafe(no_mangle)]` (edition 2024 marks unmangled
// symbols unsafe because two of them could collide). SAFETY: every name is
// prefixed `gp_` and defined once in this crate, which is a leaf `cdylib`.

/// Creates the engine at `sample_rate`. Call once, at setup (allocates).
/// Returns 0, `ALREADY_INITIALISED` or `INVALID_SAMPLE_RATE`.
#[unsafe(no_mangle)]
pub extern "C" fn gp_init(sample_rate: u32) -> i32 {
    ENGINE.with_borrow_mut(|e| {
        if e.is_some() {
            return code::ALREADY_INITIALISED;
        }
        match Engine::new(sample_rate) {
            Ok(engine) => {
                *e = Some(engine);
                0
            }
            Err(c) => c,
        }
    })
}

/// Adds a live voice: 0 violin, 1 cello, 2 contrabass, 3 clarinet, 4 flute,
/// 5 harp, 6 nylon guitar. Setup only (allocates). Returns the voice index
/// (`0..MAX_VOICES`) or `NOT_INITIALISED`,
/// `NO_SUCH_VOICE` (engine full) or `UNKNOWN_KIND`.
#[unsafe(no_mangle)]
pub extern "C" fn gp_add_voice(kind: u32) -> i32 {
    match with_engine(|e| e.add_voice(kind)) {
        Ok(i) => i as i32, // < MAX_VOICES
        Err(c) => c,
    }
}

/// Queues a note on `voice`, times in seconds since `gp_init`. Never
/// allocates. Returns 0 or a note-validation code (`NON_FINITE` …
/// `GLIDE_NOT_SUPPORTED`, `NO_SUCH_VOICE`, `NOT_INITIALISED`); a rejected note changes nothing.
#[unsafe(no_mangle)]
pub extern "C" fn gp_schedule(
    voice: u32,
    hz: f64,
    start_secs: f64,
    duration_secs: f64,
    dynamics: f64,
    glide_secs: f64,
) -> i32 {
    let n = engine::note(hz, start_secs, duration_secs, dynamics, glide_secs);
    status(with_engine(|e| e.schedule(voice, &n)))
}

/// Renders `frames ≤ 128` for every voice into the output buffer. Never
/// allocates. Returns 0, `TOO_MANY_FRAMES` or `NOT_INITIALISED`.
#[unsafe(no_mangle)]
pub extern "C" fn gp_render(frames: u32) -> i32 {
    status(with_engine(|e| e.render(frames)))
}

/// Start of the output buffer (null before `gp_init`). Voice `v`'s latest
/// block is the 128 `f32` values from `v × 128`. Stable for the engine's life.
#[unsafe(no_mangle)]
pub extern "C" fn gp_output() -> *const f32 {
    with_engine(|e| Ok(e.output_ptr())).unwrap_or(std::ptr::null())
}

/// Seconds rendered since `gp_init` (negative before it).
#[unsafe(no_mangle)]
pub extern "C" fn gp_now() -> f64 {
    with_engine(|e| Ok(e.now())).unwrap_or(-1.0)
}

/// Copies `voice`'s latest block into `dst` (host-side reader for tests;
/// not exported). Returns 0, `NO_SUCH_VOICE` or `NOT_INITIALISED`.
pub fn output(voice: usize, dst: &mut [f32]) -> i32 {
    status(with_engine(|e| e.output(voice, dst)))
}
