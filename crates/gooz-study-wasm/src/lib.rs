//! WebAssembly bridge for `gooz-synth`'s study loop (R-0069 / SPEC-0069).
//!
//! Plain `extern "C"` exports, no `wasm-bindgen`. [`render`] is the safe,
//! pure core (host tests call it); [`gs_loop`] stores the loop in a
//! thread-local buffer owned by the module and [`gs_output`] points at it. The
//! page copies the samples into an `AudioBuffer` right away and never keeps
//! the pointer: the next [`gs_loop`] reuses the buffer. Nothing panics across
//! the boundary.

use std::cell::RefCell;

use gooz_synth::{KickLevel, StudyError, StudyStyle, study_loop_styled};

/// Why [`gs_loop`] returned 0, as [`gs_error`] reports it.
pub mod code {
    /// No error yet.
    pub const OK: u32 = 0;
    /// The energy was NaN, infinite or outside `[0, 1]`.
    pub const INVALID_ENERGY: u32 = 1;
    /// The bar count was zero or too large.
    pub const INVALID_BARS: u32 = 2;
    /// The sample rate was out of range.
    pub const INVALID_SAMPLE_RATE: u32 = 3;
    /// `style` is not 0 (lofi), 1 (minimal techno) or 2 (chill cumbia).
    pub const UNKNOWN_STYLE: u32 = 4;
    /// `kick` is not 0 (off), 1 (soft) or 2 (normal).
    pub const UNKNOWN_KICK: u32 = 5;
    /// An internal constant was rejected (not expected).
    pub const INTERNAL: u32 = 6;
}

thread_local! {
    static OUTPUT: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    static ERROR: RefCell<u32> = const { RefCell::new(code::OK) };
}

/// Renders a loop; `style` 0..=2 and `kick` 0..=2 as in [`code`].
///
/// # Errors
///
/// The [`code`] that says what was wrong (`UNKNOWN_STYLE`, `UNKNOWN_KICK`,
/// then the study loop's own input checks).
///
/// ```
/// use gooz_study_wasm::{code, render};
///
/// let loop_ = render(1, 0.5, 1, 7, 2, 22_050).unwrap();
/// assert!(!loop_.is_empty());
/// assert_eq!(render(9, 0.5, 1, 7, 2, 22_050), Err(code::UNKNOWN_STYLE));
/// ```
pub fn render(
    style: u32,
    energy: f32,
    kick: u32,
    seed: u32,
    bars: u32,
    rate: u32,
) -> Result<Vec<f32>, u32> {
    let style = match style {
        0 => StudyStyle::Lofi,
        1 => StudyStyle::MinimalTechno,
        2 => StudyStyle::CumbiaChill,
        _ => return Err(code::UNKNOWN_STYLE),
    };
    let kick = match kick {
        0 => KickLevel::Off,
        1 => KickLevel::Soft,
        2 => KickLevel::Normal,
        _ => return Err(code::UNKNOWN_KICK),
    };
    study_loop_styled(style, energy, kick, u64::from(seed), bars, rate).map_err(|e| match e {
        StudyError::InvalidEnergy => code::INVALID_ENERGY,
        StudyError::InvalidBars => code::INVALID_BARS,
        StudyError::InvalidSampleRate => code::INVALID_SAMPLE_RATE,
        _ => code::INTERNAL,
    })
}

// The exports use `#[unsafe(no_mangle)]` (edition 2024). SAFETY: every name is
// prefixed `gs_` and defined once in this crate, a leaf `cdylib`.

/// Renders the loop into the module's buffer and returns its length in
/// samples, or `0` on error (then [`gs_error`] says which). Allocates.
#[unsafe(no_mangle)]
pub extern "C" fn gs_loop(
    style: u32,
    energy: f32,
    kick: u32,
    seed: u32,
    bars: u32,
    rate: u32,
) -> u32 {
    match render(style, energy, kick, seed, bars, rate) {
        Ok(samples) => {
            let len = samples.len() as u32; // ≤ 32 bars at 68 BPM, 192 kHz: < 2^32
            OUTPUT.with_borrow_mut(|o| *o = samples);
            ERROR.with_borrow_mut(|e| *e = code::OK);
            len
        }
        Err(c) => {
            OUTPUT.with_borrow_mut(Vec::clear);
            ERROR.with_borrow_mut(|e| *e = c);
            0
        }
    }
}

/// The [`code`] of the last [`gs_loop`] call (`0` when it succeeded).
#[unsafe(no_mangle)]
pub extern "C" fn gs_error() -> u32 {
    ERROR.with_borrow(|e| *e)
}

/// Pointer to the last loop's samples (`f32`, mono) in WebAssembly memory;
/// valid until the next [`gs_loop`]. Copy at once.
#[unsafe(no_mangle)]
pub extern "C" fn gs_output() -> *const f32 {
    OUTPUT.with_borrow(|o| o.as_ptr())
}
