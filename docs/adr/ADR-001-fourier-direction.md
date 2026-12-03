# ADR-001 · The project re-centres on Fourier / spectral sound design

**Status**: accepted 2026-12-03 (owner decision, Gustavo Delgadillo).

## Context

goozarap began as a Bizarrap-style rap-session studio. M1–M3 (ratio
core, voice-to-riff, sessions), the core of M7 (describe → music) and
most of M8 (the instrument) are done. M4 (influence models) is half
done; M5 (rap copilot) and M6 (Advanced Mode) have not started.

The owner wants the project to become a more mathematical sound lab —
"more Fourier": sounds built and explained as sums of sinusoids, with
**binaural beats** and **space-travel soundscapes** as the first
targets.

## Decision

1. Open **M9 — Fourier sound lab** as the next milestone. First
   requirements: R-0044 binaural beats, R-0045 space soundscapes,
   R-0046 spectrum view.
2. Add a pure crate `gooz-spectral` for Fourier synthesis, depending
   only on `gooz-ratio` (partials can sit on the ratio grid).
3. **Pause M4, M5 and M6.** Their requirements stay in `ROADMAP.md`
   with status `Paused`; nothing is deleted. Merged M4 code
   (R-0014–R-0016) stays and keeps passing the gates.
4. Open branches (`R-0033-808-bass`, `R-0043-studio-view`) are not
   abandoned; they are finished or parked by separate decision.

## Rationale

- The ratio core already *is* Fourier-friendly: a harmonic partial
  `k·f₀` is the ratio `k:1`. Spectral synthesis extends the existing
  math instead of replacing it.
- Binaural beats and space sounds are pure synthesis: no ML, no
  training data, no copyright questions, and every result is testable
  by measuring its spectrum.
- Pausing M4/M5 frees the project from its two largest risks (on-device
  training time, live transcription) while the direction is explored.

## Consequences

- Product framing moves from "rap studio" to "the math of sound";
  README and CLAUDE.md say so.
- Binaural content carries a headphones requirement and no health
  claims (CLAUDE.md, Domain notes).
- A new absolute rule (R6, no aliasing) becomes load-bearing.

## Alternatives considered

- **New milestone alongside M4/M5, nothing paused.** Rejected: two
  open fronts for one owner splits attention; the pause is reversible.
- **Separate new repository.** Rejected: the ratio core, DSP, engine
  and session format are exactly what a spectral lab needs.
