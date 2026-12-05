# R-0056 — Physical-model flute and plucked strings

- **Status:** Done
- **Milestone:** M10 — Refuge scenes (instrument synthesis, after R-0054 and R-0055)
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-04
- **Depends on:** R-0054 (`gooz-physical`), R-0055 (live voices, WASM bridge)
- **Realized by:** SPEC-0056 (Accepted)
- **Verified by:** acceptance tests derived from the ACs below, an A/B listening run, and the demo

## 1. Statement

`gooz-physical` must gain the two exciters it lacks:

- **Air jet — a flute.** A jet of breath flips in and out of an open
  tube; the tube's resonance steers the jet. Open at both ends, so every
  harmonic is reinforced (unlike the clarinet), with audible breath.
- **Pluck — plucked strings**, with presets for **harp** and **nylon
  guitar**. A string released from a finger's shape rings down on its
  own (it is not self-sustained like the bow), coloured by where it was
  plucked, how hard, and the body it sits on.

Both play phrases and live voices exactly as R-0054/R-0055's instruments
do (same `Note`, same `Voice` contract, same `schedule`), so the browser
bridge and the demo can use them at once.

## 2. Rationale

After the bowed string and the clarinet ("better" in the owner's A/B and
"Bien" in the demo), the owner asked for more instruments. Jet and pluck
complete the four classic excitation mechanisms (bow, reed, jet, pluck;
McIntyre, Schumacher & Woodhouse 1983), and they give the study music a
soft melodic voice (flute) and an arpeggio voice that can stand in for
the piano (harp).

## 3. Acceptance criteria

- **AC1 — In tune.** Sustained flute notes and plucked notes (measured
  just after the attack) are within **±3 cents** of the requested pitch
  across each instrument's range.
- **AC2 — The flute is an open tube.** A low flute note has its even
  partials present (A₂ within 15 dB of A₁ — contrast the clarinet's
  40–60 dB gap) and broadband breath noise between the partials.
- **AC3 — The flute overblows.** Raising the blowing pressure well past
  the playing range makes the tube jump to its second mode: the measured
  fundamental doubles (an octave up), as on the real instrument.
- **AC4 — Pluck position is audible.** A string plucked at 1/4 of its
  length loses its 4th and 8th partials: each at least **20 dB** below the
  mean of its neighbours (body off).
- **AC5 — Plucks ring down, higher notes faster.** After the attack a
  plucked note decays monotonically; its T60 at a high pitch is shorter
  than at a low pitch; at the note's end the string is damped (≥ 40 dB
  down within 0.25 s).
- **AC6 — Effort changes the timbre.** A louder flute note and a harder
  pluck have a higher spectral centroid (≥ 10 %) than soft ones.
- **AC7 — Same contracts as R-0054/R-0055.** Legato and glides without
  discontinuities (flute), deterministic, sample-rate independent,
  finite and in `(−1, 1)`, typed errors for every invalid input,
  allocation-free after construction, live renders identical to phrase
  renders.
- **AC8 — In the browser.** The WASM bridge offers the new kinds; the
  demo's library gains them; the module still builds for `wasm32` in CI.
- **AC9 — Listening, docs, gates.** Renders of the blues motif on flute,
  harp and guitar; the four gates green; the owner's A/B verdict.

## 4. Constraints & non-goals

- Same crate, same purity (INV-6), same `Note`/`Voice` contracts.
- **Not in scope:** brass and timpani (R-0059), piano (R-0060); strummed
  chords or polyphony inside one voice (the demo uses several voices);
  harmonics, tremolo picking, flutter-tongue.

## 5. Open questions

None. The four questions were settled on the recommendations (decision log).

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | **Split the remaining instruments: R-0056 flute + plucked strings, R-0057 horn + timpani, R-0058 piano** | Owner: "Sí, R-0056". One new mechanism family per requirement keeps PRs reviewable. |
| 2026-12-04 | **Plucked presets: harp and nylon guitar; electric guitar later** | Owner accepted the recommendation ("Sí, acepto y sigue"). |
| 2026-12-04 | **A plucked string is damped at the note's end** | The composer controls the ring; same `Note` meaning as the other instruments. |
| 2026-12-04 | **Bends on the guitar, rejected on the harp** | A harp string cannot be bent; a glide there is a typed error. |
| 2026-12-04 | **Demo: flute in the melody rotation, harp/guitar in the Alberti, new "Sueño" preset** | Owner accepted the recommendation. |

## Changelog

- 2026-12-04 — created as Draft with four open questions.
- 2026-12-04 — Accepted; questions settled on the recommendations.
- 2026-12-05 — Implemented (SPEC-0056 amendments).
- 2026-12-05 — Done: owner's verdict after listening, "Sí, mergea" (AC9).
- 2026-12-05 — Horn + timpani renumbered R-0057 → R-0059 and piano R-0058 → R-0060: R-0057 went to the study loop for Akademos (#90). The decision log keeps the original numbers.
