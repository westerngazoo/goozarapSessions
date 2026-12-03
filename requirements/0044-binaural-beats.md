# R-0044 — Binaural beats

- **Status:** Accepted
- **Milestone:** M9 — Fourier sound lab
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-03
- **Depends on:** R-0001 (`Ratio::to_hz`, for a carrier given as a ratio)
- **Realized by:** SPEC-0044 (Draft, awaiting cross-review)
- **Verified by:** acceptance tests derived from the ACs below, plus a listening run

## 1. Statement

The project must be able to **render a binaural beat**: a sine at the
carrier `f` in the left ear and a sine at `f + Δ` in the right ear, for a
duration the user chooses, written to a **stereo WAV file**.

- The carrier is given in Hz **or** as a ratio over a root
  (`3:2 × 220 Hz`), so binaural tones speak the same language as the
  rest of the engine.
- The beat `Δ` is either fixed or **glides linearly** from `Δ₁` to `Δ₂`
  over the render (e.g. 10 Hz → 4 Hz).
- The render fades in and out and never starts or stops abruptly.
- A command-line example renders a file without the studio UI.

This is the first user of the new pure crate `gooz-spectral`
([ADR-001](../docs/adr/ADR-001-fourier-direction.md)), the project's
**first stereo output**, and the "inside" bed of the refuge scenes
planned for M10.

## 2. Rationale

The beat between two close tones (`|f₁ − f₂|`) is the simplest piece of
Fourier sound there is, and with one tone per ear it becomes a binaural
beat, which exists only in the listener's brain (Oster, 1973). It is
small, fully measurable by FFT, needs no ML or recordings, and gives the
Fourier direction a first deliverable the owner can listen to.

## 3. Acceptance criteria

- **AC1 — Each ear at its frequency.** The FFT peak of the left channel
  is at `f`, and the right channel's is at `f + Δ`, within a tolerance
  pinned in SPEC-0044.
- **AC2 — The beat is Δ.** The measured difference between the
  channels' peaks is `Δ`. With a glide, a window at the start measures
  `Δ₁`, a window at the end measures `Δ₂`, and the measured `Δ`
  between them changes monotonically.
- **AC3 — Left and right are never swapped.** In the written WAV,
  channel 0 carries the carrier `f` and channel 1 carries `f + Δ`. (A
  swap is inaudible as a beat, so only a test can catch it.)
- **AC4 — Carrier as a ratio.** A carrier given as `Ratio × root_hz`
  renders the same samples as the equivalent carrier given in Hz.
- **AC5 — No clicks.** The render fades in and out; the first and last
  samples of each channel are 0. Phase is continuous throughout,
  including during a glide: no sample-to-sample step exceeds the
  largest step a sine at that frequency and level can make.
- **AC6 — Safe level.** Every sample is finite. The peak equals the
  configured level (default −12 dBFS) within a tolerance, and is never
  above full scale (`|x| ≤ 1.0`).
- **AC7 — Deterministic and sample-rate independent.** The same
  parameters render identical samples. Rendering at 44.1 kHz and at
  48 kHz yields the same measured frequencies and the same duration in
  seconds.
- **AC8 — Typed errors, no panics.** Each of these is rejected with a
  typed error, not clamped and not a panic: a sample rate of 0;
  non-finite parameters; a carrier outside 20–1000 Hz; a `Δ` (or
  `Δ₁`/`Δ₂`) outside 0.5–40 Hz; `f + Δ` at or above Nyquist; a
  duration of 0 or above 60 minutes; fades longer than half the
  duration; a level outside (0, 1].
- **AC9 — Adversarial output path.** Writing the WAV to an invalid or
  unwritable path returns a typed error and leaves no partial file
  claimed as success.
- **AC10 — CLI, docs, gates.** A CLI example renders a WAV from carrier,
  `Δ` (or `Δ₁`/`Δ₂`), duration and output path, and prints a note that
  binaural beats need headphones. Every public item is documented with
  its formula. The four gates are green, and the listening run (render
  the example, listen on headphones) is done before sign-off.

## 4. Constraints & non-goals

- `gooz-spectral` is pure: no device, no file I/O, depends only on
  `gooz-ratio`. Writing the WAV lives outside it (decided in the spec).
- Offline render only; the audio callback is not involved (R2 not at
  stake).
- **No health, brainwave or entrainment claims** in code, docs, CLI
  output or UI (CLAUDE.md, Domain notes).
- **Not in scope:** live playback and the studio panel (a later
  requirement, alongside R-0046), isochronic tones, a pink-noise bed,
  stacking several binaural layers, non-linear glide curves.

## 5. Open questions

None — settled in the decision log.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-03 | **Scope: library + stereo WAV + CLI example.** Live playback and the UI panel come later | The engine and `Mixdown` are mono today; a stereo live path and a UI panel are each their own change. A rendered file is enough to listen to and to verify by FFT. |
| 2026-12-03 | **Out-of-range parameters are rejected with a typed error**, never clamped | Silent clamping hides caller mistakes and makes the measured output disagree with the request. |
| 2026-12-03 | **Carrier 20–1000 Hz; Δ 0.5–40 Hz** | Binaural beats are perceived poorly above ~1 kHz carriers, and above ~30–40 Hz the two tones stop fusing into one beat. |
| 2026-12-03 | **Linear Δ glide in v1** | The most common use of binaural content, and it exercises R7 (phase continuity) from the first requirement. |
| 2026-12-03 | **Defaults: −12 dBFS peak, 5 s fades, 60 min maximum** | Conservative listening level on headphones; long enough fades to never startle; a bound that keeps buffers reasonable (60 min stereo at 48 kHz ≈ 1.4 GB as f32, so the spec must address memory). |

## Changelog

- 2026-12-03 — created and accepted (owner took the recommended answers to all five open questions).
