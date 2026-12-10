# R-0065 — The ship's cabin, sleek: smooth panels and a music tablet

- **Status:** Done
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-10
- **Depends on:** R-0062 (the ship), R-0064 (3-D asteroids, same file)
- **Realized by:** SPEC-0065 (Accepted)
- **Verified by:** the browser checks below and the owner's verdict

## 1. Statement

The ship's cabin looks like a starship's bridge, not a workshop. The
view out of the window stays as it is. Inside:

- smooth, rounded panels with soft strip lights instead of flat grey
  rectangles and bare ribs;
- a window framed by a smooth bevel with a faint light line;
- a sloping console with rounded touch panels in soft colour bands,
  small readouts, and the radar and hull-ring screens as flat displays;
- a warm ceiling light in place of the desk lamp;
- a slim **music tablet** propped on the console in place of the
  gramophone. It shows the *Sinfonía blues n.º 1*, a disc that turns
  while the music plays, a progress bar and a waveform that follows the
  sound.

The other scenes keep their gramophone: it belongs to their era.

## 2. Rationale

After trying R-0064 the owner said the outside looks good but the
cabin looks too rustic, and the gramophone should be a tablet, "más
tipo Star Trek". The style is our own: inspired by that kind of bridge,
without copying any series' interface, which is a trademark, and this
repository is public.

## 3. Acceptance criteria

- **AC1 — Sleek cabin.** No bare ribs, bolts or flat grey slabs: rounded
  panels, a bevelled window with a light line, strip lights, and a
  sloping console with rounded touch panels and colour bands.
- **AC2 — Displays kept.** The radar (sweep and asteroid blips) and the
  hull-ring bars stay, as framed flat displays.
- **AC3 — Music tablet.** A tablet replaces the gramophone in the ship
  only. It shows the work's title, a disc turning while the music plays
  (still while paused), a progress bar, and a waveform drawn from the
  music's own output.
- **AC4 — Words follow.** The ship's subtitle, aria text and music labels
  name the tablet, not the gramophone.
- **AC5 — Nothing else moves.** The view (nebula, stars, faceted and
  flat asteroids, comets, planet, warp), the sound, sleep mode (amber,
  no blue) and the other three scenes are unchanged. The engine's
  `drawGramophone` is untouched.
- **AC6 — Cost.** The cabin costs under 2 ms a frame on the M5 (median).

## 4. Constraints & non-goals

- Procedural canvas drawing only (ADR-003); no images or fonts added.
- Dark panels with soft lights, chosen for study, sleep and video
  (owner: "Sí, arranca" on the dark default).
- **Not in scope:** the other scenes' interiors; new sounds.

## 5. Open questions

None.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-10 | **Sleek dark cabin and a music tablet, ship only, stacked on R-0064** | Owner: "la cabina se ve muy rustica también el fonógrafo, que sea tablet, más tipo Star Trek"; accepted the plan with "Sí, arranca". |

## Changelog

- 2026-12-10 — created as Draft.
- 2026-12-10 — Done: merged with R-0064 (#102–#105) on the owner's "mergea".
