# R-0068 — Classical pieces, played by our own instruments

- **Status:** In progress (phase 1: Gymnopédie n.º 1)
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-16
- **Depends on:** R-0066 (focus scene), R-0054 (physical instruments)
- **Realized by:** SPEC-0068 (Draft)
- **Verified by:** the checks in SPEC-0068 §3 and the owner's ear

## 1. Statement

The focus scene can play **public-domain classical pieces** as background,
instead of (or alternating with) the "Sinfonía blues n.º 1". The notes are
written into the repo as data and played live by the engine's own
instruments (piano, harp, flute, strings). **No recording is ever used.**

## 2. Rationale

The owner wants classical music in the background and notes that it has no
copyright. The composition does not; **a recording does**, and so can a
modern edition's editorial additions. Playing the bare notes with our own
synthesis avoids both. The scenes are meant for YouTube, so the licence
question has to be answered for the whole world, not one country.

## 3. Acceptance criteria

- **AC1 — Provenance.** Every piece has a table row: composer, death year,
  first publication, and the source score its notes were read from. A piece
  is admitted only if the composer's **life + 100 years is over** (the
  longest common term; Mexico is one): in 2026 that means a death in 1925
  or earlier. The notes must come from the composer's own published
  score, not a modern edited one. This is a working
  rule, not legal advice.
- **AC2 — Notes as data.** Each piece is a plain data file (one voice per
  line, text notation) read by a pure parser. The parser has tests: a valid
  piece, a malformed one, and the bar/note counts of each shipped piece.
- **AC3 — Played by the engine.** A piece plays through the existing
  instrument roles and the scene's overall volume; nothing new is sampled
  or downloaded. Tuning is equal temperament for these pieces (the blues
  keeps its just ratios).
- **AC4 — Calm.** Soft, slow, no sudden dynamics, and a gentle swell-in
  and fade between pieces. The focus rules of R-0066 still hold.
- **AC5 — A control.** In the focus scene: "Música" = Sinfonía / Clásicas /
  Alternar, and a piece selector. The melody selector of R-0067 applies to
  the Sinfonía only.
- **AC6 — Other scenes unchanged.** Opt-in per scene; the other four
  behave as before.

## 4. Constraints & non-goals

- No recordings, no downloads, no network. No pieces under copyright.
- Not a full score player: one hand-checked arrangement per piece, simple
  voicings.
- Phase 1 ships one piece (to prove the format); phase 2 adds three more.

## 5. Open questions

- Which pieces? Candidates, all by composers whose life + 100 years is over:
  Bach, Prelude in C (BWV 846); Satie, Gymnopédie n.º 1 (d. 1925: free from
  1 Jan 2026); Debussy, Clair de lune (d. 1918);
  Schumann, Träumerei; Chopin, Nocturne Op. 9 n.º 2.
- Is the owner's ear fine with synthesised piano for these?

## 6. Decision log

- 2026-12-16 — proposed after the owner asked for classical background.
  The cut-off and the "no recordings" rule are mine; the owner confirmed them on 2026-12-16 and asked to start with Gymnopédie n.º 1.

## Changelog

- 2026-12-16 — Draft.
- 2026-12-16 — Phase 1 started: Gymnopédie n.º 1. The cut-off is stated as "life + 100 years over" (died ≤ 1925 in 2026), which includes Satie.
