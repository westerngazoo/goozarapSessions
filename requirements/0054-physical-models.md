# R-0054 — Physical-model instruments: bowed string and clarinet

- **Status:** Draft
- **Milestone:** M10 — Refuge scenes (the "orchestral instrument synthesis" piece split out of R-0052)
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-04
- **Depends on:** R-0001 (`Ratio::to_hz`, for pitches given as ratios), R-0044 (`write_stereo_wav`, for the listening renders)
- **Realized by:** SPEC-0054 (Draft)
- **Verified by:** acceptance tests derived from the ACs below, plus an A/B listening run

## 1. Statement

The project must be able to **render acoustic instruments by simulating
their physics**, starting with two:

- a **bowed string**, with presets for **violin, cello and contrabass**;
- a **clarinet**.

Each instrument plays a **phrase** — a list of notes with pitch (in Hz or
as a ratio over a root), start, duration, dynamics and an optional glide
into the note — as one continuous performance: consecutive notes are
**legato** (the string or air column keeps vibrating while its length
changes), and a glide is a real portamento, not a crossfade. Vibrato
comes from the player modulating the length, as on the real instrument.

The timbre is not drawn by hand: it must **emerge from the model** (a
digital waveguide excited by a nonlinear bow or reed, then radiated
through a body), so that it responds to dynamics the way the instrument
does.

A command-line example renders a phrase per instrument to a WAV file for
listening ([ADR-004](../docs/adr/ADR-004-physical-modelling.md)).

## 2. Rationale

The owner listened to the trench demo's oscillator orchestra and found
the instruments not faithful. Spectral imitation misses the mechanism —
stick–slip bowing, a reed beating against the mouthpiece — that gives an
acoustic instrument its attack, noise, legato and response to effort.
Physical modelling keeps the project's rule that sound is computed and
explainable, and it is the base for the orchestra of R-0052/R-0053 and
for the videos the owner wants to publish.

## 3. Acceptance criteria

- **AC1 — In tune.** For every instrument, at pitches spread across its
  range, the measured fundamental of a sustained note is within
  **±3 cents** of the requested pitch (the loop filters' delay is
  compensated, not ignored).
- **AC2 — Ratios are exact.** A note given as `Ratio × root` renders the
  same samples as the same pitch given in Hz; an interval of `7:4`
  between two notes measures as `7:4` within ±3 cents.
- **AC3 — The bowed string oscillates like a bowed string.** A sustained
  violin note has a harmonic spectrum whose partials 1–8 are all present
  and fall off roughly as `1/n` (Helmholtz motion: the bridge force is
  close to a sawtooth), within tolerances pinned in SPEC-0054.
- **AC4 — The clarinet sounds like a closed tube.** A sustained low-
  register clarinet note has its odd partials (1, 3, 5) stronger than the
  even partials between them (2, 4) by a margin pinned in SPEC-0054.
- **AC5 — Physics thresholds.** Below its blowing threshold the clarinet
  does not speak (the output decays to silence); above it, it does. With
  zero bow velocity the string does not sound.
- **AC6 — Dynamics change the timbre, not only the level.** A louder
  note is brighter: its spectral centroid is higher than a soft note's at
  the same pitch.
- **AC7 — Legato and glide are continuous.** Across a note change or a
  glide the output has no discontinuity: no sample-to-sample step larger
  than the largest step the instrument makes within a sustained note; a
  glide's measured pitch moves monotonically from the old note to the
  new one.
- **AC8 — Safe and deterministic.** Every sample is finite and
  `|x| ≤ 1.0`; a 10-minute render stays bounded (no growth, no
  blow-up); the same phrase renders identical samples; rendering at
  44.1, 48 and 96 kHz gives the same measured pitches and duration.
- **AC9 — Typed errors, no panics.** Rejected with a typed error, never
  clamped and never a panic: sample rate 0 or above 192 kHz; non-finite
  values; a pitch outside the instrument's range; overlapping notes
  (the instruments are monophonic); a negative start, a duration of 0 or
  a phrase longer than 60 minutes; dynamics outside `[0, 1]`; a glide
  longer than its note.
- **AC10 — Real-time capable.** One voice renders at least **10× faster
  than real time** on the development machine (a single fixed
  measurement in an `#[ignore]` bench, so CI never flakes on it).
  Nothing allocates after construction.
- **AC11 — Listening, docs, gates.** A CLI example renders a phrase
  (the blues motif from the trench, `7:5 → 3:2` bend included) for each
  instrument to a WAV. Every public item documents its contract and the
  physics it models, with prior art cited. The four gates are green.
  Sign-off includes an **A/B listening run** against the demo's
  oscillator violin and the owner's verdict.

## 4. Constraints & non-goals

- `gooz-physical` is pure: no device, no file I/O, depends only on
  `gooz-ratio` (if the crate decision in §5 stands). WAV writing stays in
  `gooz-session`, used by the example as a dev-dependency.
- Offline render; the live audio callback is not involved, but the
  models are written to the R2 standard (no allocation, no locks after
  construction) because the WASM bridge will run them live.
- Mono output per instrument. Placement, rooms and mixing are R-0048/R-0052.
- **Not in scope:** flute, harp/guitar (extended Karplus-Strong), brass,
  timpani, piano; polyphony and double stops; the WASM/AudioWorklet
  bridge to the demo; low-level real-time control curves (bow force and
  velocity per sample from outside); measured body impulse responses.

## 5. Open questions

Recommendations in **bold**; settled when the owner reviews this PR.

1. **Where does it live?** **A new pure crate `gooz-physical`** (depends
   only on `gooz-ratio`), or a module inside `gooz-synth`. Recommended:
   `gooz-synth` is note-list renderers that also pull in `gooz-dsp`
   (analysis); the physical models are a distinct, numerically delicate
   concern with their own tests, and keeping them pure lets the WASM
   build stay small.
2. **Control model in v1.** **A phrase of notes (pitch, start, duration,
   dynamics, glide) mapped internally to bow force/velocity or breath
   pressure**, or exposing the raw physical controls. Recommended: notes
   are what the composer and the demo have; raw controls come later.
3. **Body model.** **A modal filter bank (a handful of resonators at the
   violin family's body modes)**, or convolution with a measured body
   response (which would need a licence-clean recording). Recommended:
   computed and cheap, and good enough to judge in the A/B run.
4. **The fidelity bar.** **Objective physical signatures (AC3–AC6) plus
   the owner's A/B verdict** against the current oscillator violin.
   There is no automatic "realism" metric worth trusting.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | **Physical modelling, not samples**, for the project's acoustic instruments | Owner choice after hearing the oscillator orchestra; keeps "sound is computed" ([ADR-004](../docs/adr/ADR-004-physical-modelling.md)). |
| 2026-12-04 | **Start with violin (bowed string family) and clarinet** | Owner: "Sí, arranca" on that proposal. Bow and reed are the two classic self-sustained exciters (McIntyre, Schumacher & Woodhouse 1983); together they cover strings and woodwinds. |

## Changelog

- 2026-12-04 — created as Draft with four open questions.
