# R-0056 — Physical-model flute and plucked strings

- **Status:** Draft
- **Milestone:** M10 — Refuge scenes (instrument synthesis, after R-0054 and R-0055)
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-04
- **Depends on:** R-0054 (`gooz-physical`), R-0055 (live voices, WASM bridge)
- **Realized by:** SPEC-0056 (Draft)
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
- **Not in scope:** brass and timpani (R-0057), piano (R-0058); strummed
  chords or polyphony inside one voice (the demo uses several voices);
  harmonics, tremolo picking, flutter-tongue.

## 5. Open questions

Recommendations in **bold**; settled when the owner reviews this PR.

1. **Plucked presets.** **Harp and nylon guitar**; or add an **electric
   guitar** (magnetic pickup position plus an amp nonlinearity — the
   "Hendrix" half of the blues symphony) now rather than in a later
   requirement.
2. **What a plucked note's duration means.** **The string is damped at
   the note's end** (like a hand on the strings), so the composer
   controls how long it rings; or plucked notes always ring out
   regardless of duration.
3. **Bends on plucked strings.** **Allowed on the guitar (string
   bending, for blue notes), not on the harp** (a harp string cannot be
   bent; a glide there is rejected as out of the instrument's technique).
4. **The demo.** **Flute joins the melody rotation, harp can take the
   Alberti, and a new "Sueño" preset (flute, harp, physical strings,
   contrabass) is tuned for studying.**

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | **Split the remaining instruments: R-0056 flute + plucked strings, R-0057 horn + timpani, R-0058 piano** | Owner: "Sí, R-0056". One new mechanism family per requirement keeps PRs reviewable. |

## Changelog

- 2026-12-04 — created as Draft with four open questions.
