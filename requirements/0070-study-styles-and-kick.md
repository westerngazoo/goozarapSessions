# R-0070 — Study loop: minimal techno, cumbia, and a kick you control

- **Status:** In progress
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-16
- **Depends on:** R-0057 (the study loop), R-0002 (Euclidean drum lanes)
- **Realized by:** SPEC-0070 (Draft)
- **Verified by:** the tests in SPEC-0070 §3 and the owner's ear

## 1. Statement

`gooz_synth::study_loop` today makes one thing: a lofi bed. Extend it with a
**style** and a **kick level**, keeping the same promises (seamless loop, mono,
finite, staged under −4 dBFS, same seed → same loop):

- **Styles:** `Lofi` (today's, unchanged), **`MinimalTechno`**, **`CumbiaChill`**.
  Later, if the owner wants them: dub techno, deep house.
- **Kick:** `Off`, `Soft`, `Normal`.
- **Chill and repetitive on purpose:** a few elements, one pattern that
  barely changes, slow movement only (a filter that opens over bars). No
  fills, no risers, no breaks: nothing that arrives suddenly.

## 2. Rationale

The owner liked the lofi bed Akademos plays and asked for repetitive, chill
genres "como lo hizo Akademos": minimal techno, cumbia and the like, and the
ability to control the kick. A steady, repeated pattern asks little of the
listener, which suits reading, maths and code; and a kick that is soft or
absent removes the most percussive sound.

## 3. Acceptance criteria

- **AC1 — Lofi unchanged.** `study_loop(energy, seed, bars, rate)` and its
  output are bit-for-bit what they are today (R-0057's tests still pass).
  The new entry point is additive: `study_loop_styled(style, energy, kick, seed, bars, rate)`.
- **AC2 — Minimal techno.** About 118–124 BPM; a four-on-the-floor kick (one
  per beat); an off-beat closed hat; one short bass note per beat on the
  root; a single repeating minor-seventh stab in just ratios; no melody. Energy
  moves only the filter and the density of the hat.
- **AC3 — Cumbia chill.** About 88–96 BPM; the cumbia bass pattern (root and
  fifth alternating on beats 1 and 3, with a pickup); a güiro-like shaker on
  the off-sixteenths; a soft off-beat chord (keys); the kick on 1 and 3.
- **AC4 — The kick.** `Off`: no kick event. `Soft`: attack ≥ 8 ms, the click
  removed, peak ≤ 60 % of `Normal`'s. `Normal`: as the lofi kick today.
- **AC5 — The promises hold for every style, energy and kick level.** Tests
  sweep the grid: the length is exact, every sample finite and under −3 dBFS,
  the seam step no larger than the loop's largest inner step, same seed → same
  loop, different seeds differ.
- **AC6 — No health claim, no recordings, no network.**

## 4. Constraints & non-goals

- No change to Akademos or its pinned `rev`; it keeps calling `study_loop`.
- No new dependency in `gooz-synth`.
- Not a genre encyclopedia: each style is a handful of lanes, honest about
  being a simple, soft version.

## 5. Open questions

- Exact tempi and the cumbia pattern's details: I'll write them from the
  genre's known shape; the owner's ear is the judge.
- Which genres after the first three.

## 6. Decision log

- 2026-12-16 — proposed on the owner's request ("créame ese kick" and "mete
  minimal techno, cumbia, techno... repetitivos y chill"); the new entry point
  is additive so Akademos is untouched.

## Changelog

- 2026-12-16 — Draft.
