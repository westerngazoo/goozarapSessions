# R-0069 — The study loop in the focus scene

- **Status:** Draft
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-16
- **Depends on:** R-0057 (the study loop), R-0066 (focus scene), R-0068 (the "Música" selector)
- **Realized by:** SPEC-0069 (Draft)
- **Verified by:** the checks in SPEC-0069 §3 and the owner's ear

## 1. Statement

The focus scene gets a third music, **"Estudio (lofi)"**: the study loop that
Akademos plays (R-0057 / Akademos R-0125), generated in the browser by the
same Rust code, with its **Calma ↔ Energía** control and its **"Otra"** button
(a new seed). It starts on Calma, off until the user chooses it, and fades in.

## 2. Rationale

The owner heard the music Akademos makes and liked it ("me gustó"), after
saying the blues melody distracts them. Today that loop plays only in
Akademos; the scenes use another engine (JavaScript plus the physical
instruments), so they cannot reach it. A small WebAssembly module, built the
way `gooz-physical-wasm` and `gooz-facets-wasm` are, brings the same code to
the scenes: one source of truth for the study music, no copy to keep in step.

## 3. Acceptance criteria

- **AC1 — Same code.** A new crate `gooz-study-wasm` wraps `gooz_synth::study_loop`
  (path dependency: same repository). No music logic is rewritten in JavaScript.
- **AC2 — Built like the others.** `build.sh` compiles it for `wasm32`, checks
  its exports against the documented list, and inlines it (base64) only in the
  scenes that ask for it, with a marker like the 3-D module's. The other four
  scenes are byte-for-byte unchanged in behaviour.
- **AC3 — The module is right.** Host tests call the same functions the page
  calls: the length is `bars × bar length`, every sample is finite and under
  −3 dBFS, the same seed gives the same loop, a bad sample rate is rejected,
  and the loop's seam is continuous (the step across the wrap is no larger
  than the largest step inside the loop).
- **AC4 — Played as a loop.** In the focus scene, "Música" = Sinfonía / Clásicas /
  **Estudio**. Estudio plays the loop through an `AudioBufferSourceNode` with
  `loop = true` on the scene's music bus, so the overall volume and the rain
  controls work as before. It never starts on its own.
- **AC5 — Controls.** "Calma ↔ Energía" (five steps, default Calma) and
  "Otra" (a new seed, crossfaded in on a bar line, never a cut). Changing the
  energy renders a new loop and crossfades it in the same way.
- **AC6 — Calm.** A 1.5 s fade-in and a fade-out when leaving the mode; no
  click at the seam; the R-0066 rules hold (nothing sudden).
- **AC7 — Honest about the drums.** The loop has a kick and a hi-hat even on
  Calma (2 and 4 per bar). The panel says so; whether they bother the owner is
  the first thing to hear (open question 1).

## 4. Constraints & non-goals

- No change to Akademos or to the `rev` it pins. This crate reads `gooz-synth`
  as it is at the time of building.
- No recordings and no network: the loop is generated on the page.
- Not in the other four scenes (they can ask for the module later).
- No health claim.

## 5. Open questions

1. **Drums.** If the kick and hi-hat distract, Phase 2 adds a "sin batería"
   option to `gooz-synth` (a change to its public API, so its own requirement).
   Until the owner has listened, nothing changes there.
2. **Render time.** Akademos measured about 0.1–0.5 s for a loop at 22.05 kHz.
   If the main thread stutters on the phone, render in a worker (phase 2).
3. Remember the energy and the seed between visits? Akademos does, never the
   on-state. Default here: no (the scene is meant to be identical each time).

## 6. Decision log

- 2026-12-16 — proposed after the owner asked to check Akademos' music and
  said they liked it. Path dependency on `gooz-synth` (same repo) rather than
  a git `rev`: ADR-005's by-rev rule is for other repositories.

## Changelog

- 2026-12-16 — Draft.
