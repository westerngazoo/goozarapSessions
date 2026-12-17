# SPEC-0069 — The study loop as a WebAssembly module for the scenes

- **Status:** In progress (ear pending)
- **Realizes:** R-0069
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-16
- **Depends on:** SPEC-0057, SPEC-0070, SPEC-0066, SPEC-0068
- **Module(s):** `crates/gooz-study-wasm` (new), `demos/escenas/` (`build.sh`, `foco.js`)

## 1. Motivation

See R-0069. `gooz_synth::study_loop(energy, seed, bars, sample_rate)` returns
a seamless mono loop (`Vec<f32>`, finite, staged to −20 dBFS RMS under a
−4 dBFS peak). Akademos plays it in an `AudioBufferSourceNode`; the scenes need
the same.

## 2. Design

- **Crate `gooz-study-wasm`.** `crate-type = ["cdylib", "rlib"]`, like
  `gooz-facets-wasm`. A plain C ABI (no `wasm-bindgen`), a pure-Rust core that
  the host tests call:
  - `gs_loop(style: u32, energy: f32, kick: u32, seed: u32, bars: u32, rate: u32) -> u32` renders the
    loop into a buffer owned by the module and returns its length in samples,
    or `0` on error (and `gs_error() -> u32` says which);
  - `gs_output() -> *const f32` points at it; the page copies it into an
    `AudioBuffer` and does not keep the pointer.
  The unsafe edge is the two pointer lines; everything else is safe Rust.
- **Page side (`foco.js`).** One small file-local helper, no engine change:
  - decode the inlined module (marker `"__GOOZ_STUDY_B64__"`, replaced by
    `build.sh` only in scenes that contain it), render at 22 050 Hz, 8 bars;
  - play it with `loop = true` into the scene's music bus through a gain;
    "Otra" and a new energy render a second loop and crossfade the two over
    1.4 s starting on the next bar line (bar length from the buffer: duration / 8);
  - the existing `SCENE.music` hook returns `true` in this mode so the blues
    scheduler stays quiet; leaving the mode fades out over 1.5 s and stops.
- **Controls.** The "Música" select (R-0068) gets "Estudio (lofi)"; the panel
  adds "Estilo", "Calma ↔ Energía" (5 steps, 0, .25, .5, .75, 1), "Kick" and "Otra",
  shown only in this mode.
- **`build.sh`.** Add the crate to the `cargo build -p` list, add its export
  check (`gs_loop`, `gs_error`, `gs_output`), and the marker replacement next
  to the 3-D module's.
- **Seed.** A `u32` from the page's own random source on each "Otra"; the same
  seed and energy always give the same loop (the host test pins one).

## 3. Verification

1. `cargo test -p gooz-study-wasm`: length, finite and under −3 dBFS, same
   seed → same loop, bad rate → error code, seam step ≤ the loop's largest
   inner step, a bar count of zero rejected.
2. `build.sh` passes its export check; `foco.html` contains the module, the
   other four pages do not.
3. Browser, silent: Estudio starts the loop (one looping source), "Otra"
   and the energy steps crossfade with no console errors, the master level is
   steady, leaving the mode stops the source, the other scenes still run.
4. Owner's ear: is it calm at Calma, do the drums bother, is the level right
   against the rain.

## 4. Results

Run 2026-12-16 (crate and build; the scene's Estudio mode is the next PR):

1. `cargo test -p gooz-study-wasm`: length of 8 bars at 77 BPM exact, finite and under −3 dBFS, same seed → same loop and another differs, seam ≤ largest inner step for the three styles, six bad inputs give 0 and their code, a good call clears it.
2. `build.sh` builds the module and passes its export check (`gs_loop`, `gs_error`, `gs_output`); the marker `"__GOOZ_STUDY_B64__"` is replaced only in scenes that contain it (none yet).

3. Browser, silent (zero-gain destination, `?debug=1`): Estudio starts one looping source (26.48 s = 8 bars at 72.5 BPM); a style change (16.07 s, techno), the energy at 4 (15.48 s), «Otra» (new seed) each swap with no console or page errors; leaving the mode stops the source. The other four pages do not contain the module.

Not yet run: the owner's ear (step 4); how long a render blocks the page on a phone; the crossfade heard.

## 5. Open questions

As R-0069 §5.

## Changelog

- 2026-12-16 — Draft.
- 2026-12-16 — `gs_loop` takes the style and the kick level (R-0070).
