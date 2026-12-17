# SPEC-0068 — Classical pieces as data

- **Status:** Draft
- **Realizes:** R-0068
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-16
- **Depends on:** SPEC-0066
- **Module(s):** `demos/escenas/` (`piezas/*.txt` data, `piezas/parser.js` pure parser and its tests, `piezas/midi_to_piece.py`, `build.sh`, `foco.js`; `engine.html`: the `SCENE.music` hook)

## 1. Motivation

See R-0068. The blues is generated bar by bar; a classical piece is a fixed
score, so the engine needs a small player for fixed notes.

## 2. Design

- **Format.** One line per voice: `voice: bar | note dur note dur ... |`.
  A note is a name and octave (`C4`, `F#3`, `r` for rest); a duration is in
  sixteenths. The header gives title, composer, tempo, metre and the source
  score. Plain text, so the diff is reviewable against the score.
- **Parser (`piezas.js`).** Pure: text in, `{title, tempo, voices:[{role,
  notes:[{t, hz, len}]}]}` out, or a typed error with line number. No audio,
  no DOM. Tested in node with no mocks.
- **Player.** In the scene: a scheduler like `scheduleMusic`, with the same
  0.6 s look-ahead, that calls the existing `play(role, hz, t, dur)` for each
  voice. Equal temperament: `hz = 440 · 2^((midi−69)/12)`. The scheduler
  runs on the audio clock, so pausing the page pauses the piece.
- **Roles.** Melody → flute or piano per the preset; accompaniment → harp
  or piano; bass → the bass. Soft velocities, no accents.
- **Between pieces.** The music bus fades down and up over 4 s; no gap
  longer than 3 s.
- **UI (focus only).** "Música": Sinfonía · Clásicas · Alternar; a piece
  selector; the overall volume of R-0067 covers it.
- **Phases.** (1) format, parser, player, Gymnopédie n.º 1. (2) Bach C
  prelude, Träumerei, Clair de lune.

## 3. Verification

1. Node tests for the parser: a valid piece parses, a malformed one is
   rejected with its line, and each shipped piece has the expected number of
   bars and notes.
2. Provenance table complete for every piece (AC1), reviewed by the owner.
3. Browser, silent: the piece starts, the note names in the HUD follow the
   score for the first bars, pause stops it, the selector switches pieces
   with no console errors. The other four scenes still build and run.
4. Owner's ear: is it calm, is the piano acceptable.

## 4. Results

Phase 1 (2026-12-16, M5, in-app browser, silent):

- Node tests: 6 pass (note names, unfolding with repeats and endings, a tie clipped at its segment, malformed input rejected with its line, every shipped piece has provenance and an old-enough composer, Gymnopédie n.º 1 = 78 bars unfolded, 447 notes). `build.sh` runs them and fails the build if they fail.
- The notes come from Mutopia's public-domain MIDI of the same engraving, converted by `piezas/midi_to_piece.py`; the melody of bars 5-31 was also decoded by hand from the LilyPond source and matches.
- Browser: choosing "Clásicas (piano)" starts the piece; the HUD follows bar by bar (about 3 s per bar at 60 bpm); no console errors; the other scenes still build.
- Not verified: the owner's ear (piano timbre, level against the rain), the second pass and the gap before the loop, a long run.

## 5. Open questions

As R-0068 §5.

## Changelog

- 2026-12-16 — Draft.
- 2026-12-16 — Phase 1 built: Gymnopédie n.º 1 (engine hook `SCENE.music`, parser, tests, selector "Música"). Piece lines are `bar: t=Note/len`, not `voice: bar | ... |`; it keeps chords and ties exact when generated from the MIDI.
