# R-0055 — Physical instruments in the browser: WASM bridge

- **Status:** Draft
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-04
- **Depends on:** R-0054 (`gooz-physical`)
- **Realized by:** SPEC-0055 (Draft)
- **Verified by:** acceptance tests derived from the ACs below, a browser smoke run, and a listening run in the demo

## 1. Statement

The trench demo (and the YouTube videos recorded from it) must be able to
**play the physical-model instruments of R-0054 live**, in place of its
oscillator voices: the same Rust code, compiled to WebAssembly and run
inside a Web Audio `AudioWorklet`.

- The demo schedules notes ahead of time, as it does today, and the
  instruments play them **legato** when notes touch, with the same
  glides and vibrato as the offline renders.
- Several instruments sound at once (a violin melody, a four-voice string
  pad, a contrabass line), each on its own output so the demo can route
  it to its hall, gramophone and Fourier view.
- The demo keeps working from a local file and from its published link:
  no server, no network fetch of the instrument code.

([ADR-004](../docs/adr/ADR-004-physical-modelling.md) §4: one source of truth.)

## 2. Rationale

The owner judged the physical models better than the demo's oscillator
violin (R-0054 A/B run) and wants them in what they actually listen to
while studying, and in the videos they publish. Re-implementing the
models in JavaScript would create a second implementation to keep in
sync; compiling the crate keeps one.

## 3. Acceptance criteria

- **AC1 — Live equals offline.** A voice fed its notes one at a time, as
  the demo will, renders **bit-identical** samples to the R-0054 phrase
  render of the same notes, for the bowed string and the clarinet.
- **AC2 — Incremental scheduling is validated.** A note that starts
  before the previous one ends, a pitch out of range, non-finite values,
  or a full note queue are rejected with a typed error (in Rust) and a
  documented error code (across the WASM boundary); the voice keeps
  playing what it already has.
- **AC3 — Real-time safe.** Scheduling a note and rendering a 128-frame
  block never allocate (counting-allocator test); a block of four voices
  renders well inside the 2.7 ms an `AudioWorklet` quantum lasts at
  48 kHz (measured in the browser smoke run).
- **AC4 — Silence when idle, no clicks.** A live voice with nothing
  scheduled outputs exact zeros; a voice that finishes a note rings out
  and returns to zeros; outputs stay finite and in `(−1, 1)`.
- **AC5 — WASM build.** The bridge crate builds for `wasm32-unknown-unknown`
  in release with no JavaScript generator dependency, and the module
  exports only the documented functions.
- **AC6 — In the demo.** The demo offers the physical violin, cello,
  contrabass and clarinet in its instrument library (the Orquesta preset
  uses them), works from `file://` and from the artifact link, shows them
  in the Fourier view, and records them in its video export. Browser
  smoke run: no console errors, measured fundamentals on the scope match
  the scheduled ratios.
- **AC7 — Docs and gates.** Every exported function documents its
  contract and error codes; the four gates are green; listening run in
  the demo with the owner's verdict.

## 4. Constraints & non-goals

- `gooz-physical` stays pure (INV-6). The bridge is a new crate that
  depends on it; nothing depends on the bridge.
- No change to the models' sound: AC1 pins it.
- **Not in scope:** new instruments, a Web MIDI keyboard, moving the
  studio (Tauri) shell to WASM, SIMD or threads in the worklet.

## 5. Open questions

Recommendations in **bold**; settled when the owner reviews this PR.

1. **Where the demo lives.** The repository is **public**. **Bring the
   demo into the repo (`demos/trinchera/`) with a build script that
   embeds the WASM**, so the instrument build and the page are
   reproducible together; or keep it in the owner's session folder and
   copy the built module in by hand. (Bringing it in publishes the demo.)
2. **Binding style.** **Plain `extern "C"` exports with one engine per
   module instance and no `wasm-bindgen`** (no new dependency, no
   generated JavaScript, no `unsafe`: the engine lives in a thread-local
   and JavaScript reads one fixed output buffer); or `wasm-bindgen`
   (rejected alternative: a dependency and generated glue that is awkward
   inside an `AudioWorkletGlobalScope`).
3. **CI.** **Add a `wasm32-unknown-unknown` release build of the bridge to
   CI** so a change to `gooz-physical` that breaks the browser build is
   caught; this edits `.github/workflows/ci.yml`.
4. **The demo's instrument choice.** **Add "físico" violin, cello,
   contrabass and clarinet to the library and make the Orquesta preset use
   them**; keep the oscillator voices for "8 bits", "Espacio" and as a
   fallback when WebAssembly is unavailable.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | **Compile `gooz-physical` to WebAssembly and run it in an `AudioWorklet`** | Owner: "Sí, puente WASM". One implementation (ADR-004 §4). |

## Changelog

- 2026-12-04 — created as Draft with four open questions.
