# R-0066 — Focus: a rainy room for reading, maths and coding

- **Status:** Draft
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-15
- **Depends on:** R-0061 (shared scene engine)
- **Realized by:** SPEC-0066 (Draft)
- **Verified by:** the browser checks in SPEC-0066 §3 and the owner's verdict

## 1. Statement

A fifth browser scene, **"Foco, cuarto con lluvia"**: a night room with
rain on the window, a desk with a maths notebook and a laptop with a
little code, and a large time disc on the wall. It is for reading,
maths and coding, for people who lose focus to sudden sounds and
sudden movement.

Its one rule is that **nothing happens that you did not ask for**:

- no random events: no storms, thunder, comets, visits or jumps;
- no sudden sounds: the rain is one steady bed, the music is soft, and
  the end-of-block bell swells in over 1.4 s instead of striking;
- no sudden movement: the rain on the glass drifts slowly, everything
  else is still, and reduced motion freezes the rain;
- time is **visible**: a disc that empties slowly shows the work or rest
  block, and **you** start and stop the blocks.

The scene makes no medical claim. It is a calm place with controls, not
a treatment.

## 2. Rationale

The owner asked for a focus scene "anti TDAH y autismo para
concentrarme en mates y coding", and said what breaks their focus:
"los sonidos súbitos, y movimientos bruscos de pantalla" (they read
on screen). They chose the figurative room ("me gusta tu idea de lo
figurativo"). Steady noise helps some people with ADHD a little and not
others, so every aid is a control. A predictable, identical scene helps
with routine and sensory load.

## 3. Acceptance criteria

- **AC1 — Built on the engine.** `build.sh` produces `foco.html` from
  `foco.js`. The engine gains one opt-in flag, `SCENE.calm`; the other
  four scenes are byte-for-byte unchanged in behaviour.
- **AC2 — Calm sound.**
  - The rain is steady (two pink loops, band-limited), with no drips or
    events, and its level follows the "Lluvia" control.
  - With `calm` the engine plays no record crackle and a flatter touch
    on the beat (accent ×1.12, velocity jitter ±4 %).
  - The default music is the dream set (flute, harp, strings, bass), at
    40 %, with no percussion.
- **AC3 — Calm picture.** The room is drawn once; only the rain drops
  (slow, dim) and the disc change. No screen shake, flashes or
  flicker; reduced motion freezes the rain.
- **AC4 — The time disc.**
  - The user picks work (15, 25, 45 or 50 min) and rest (5, 10 or
    15 min), and starts and stops the blocks with one button.
  - The disc shows what is left as a wedge that shrinks to 12 o'clock;
    large numbers show the time left; work is amber and rest is teal;
    in the last two minutes of work the number warms steadily, with no
    pulsing.
  - At the end of a block a soft bell sounds (a slow swell; it can be
    switched off) and the next block begins on its own, until stopped.
  - Pausing the page pauses the timer.
- **AC5 — Sleep mode and the rest carry over.** The sleep mode (amber
  only), the mixer, noise bed, Fourier view, recording (files named
  `foco-…`), URL parameters and reduced motion work as in every scene.
- **AC6 — Words.** The page says what the scene is and does not claim
  to treat anything.

## 4. Constraints & non-goals

- Procedural only (ADR-003); no images, fonts or dependencies added.
- The binaural layer stays off and is not advertised: the evidence for it
  is thin (R-0044 keeps it as an option).
- **Not in scope:** task lists, statistics, saving settings between
  visits, a second room.

## 5. Open questions

None. The owner's verdict after trying it decides Accepted.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-15 | **A figurative rainy room; sudden sound and movement are what to remove; blocks you start yourself** | Owner: "los sonidos súbitos, y movimientos bruscos de pantalla … voy a estar leyendo y sí me gusta … lo figurativo". |

## Changelog

- 2026-12-15 — created as Draft.
