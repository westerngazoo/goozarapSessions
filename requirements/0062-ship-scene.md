# R-0062 — The ship: a third refuge scene, among nebulae

- **Status:** Draft
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-05
- **Depends on:** R-0061 (shared scene engine, fire mode)
- **Realized by:** SPEC-0062 (Draft)
- **Verified by:** the browser checks below, a video recording, and the owner's verdict

## 1. Statement

A third browser scene, **"Nave"**: the observation deck of a small ship
travelling through nebulae. It is R-0053's first scene, *Viajando por el
espacio, estudiando con el clon maligno de Mozart y Hendrix*. Inside are
the console, the life-support hum, soft instrument beeps, and the
gramophone bolted to the console, playing the *Sinfonía blues n.º 1*.
Through the front window you see a slowly moving nebula, stars streaming
past, asteroid fields, a ringed planet, comets, and now and then a jump
to warp. When the ship arrives, it is in a new nebula.

Space has no air, so the outside is **silent**. You hear only what
reaches the ship's structure:
- dust and micrometeoroids striking the hull;
- the thrusters and the engine;
- the hull ticking as it heats and cools.

The page says so, as a lesson in the project's style.

## 2. Rationale

After the cave ("Sí, acepta y mergea") the owner chose the ship for the
next scene ("Nave espacial"). The shared engine (R-0061) makes it cost
only its own parts. The scene teaches the opposite of the trench and the
cave: there, light comes first and sound after; here, outside there is
no sound at all.

## 3. Acceptance criteria

- **AC1 — Built on the engine.** `build.sh` produces `nave.html` from
  `nave.js`. The engine gains nothing scene-specific, and the trench and
  cave are unchanged.
- **AC2 — The view.** Visible through the window:
  - a procedural nebula, which drifts and is different after each jump;
  - a star field streaming outward in perspective;
  - asteroids that come closer in 3-D, turning, lit from one side;
  - occasional comets and a ringed planet.

  Asteroid fields come in waves.
- **AC3 — Silent space.**
  - No outside object makes a sound by itself.
  - Only hull contacts are heard: pings, through an inharmonic modal
    bank of the hull, panned to where the hit is. Thrusters and the
    engine are heard too.
  - The outside log lists passing objects as "en silencio".
  - The wall control is "Grosor del casco": it filters what comes
    through the structure.
- **AC4 — Warp.** Every 10–20 minutes, or from a control:
  - a Shepard–Risset rising tone, an endless climb, for about 10 s;
  - the stars stretch into streaks;
  - a flash on arrival, then a new nebula palette.

  The music dips 2 dB at most and never stops.
- **AC5 — Sleep mode in every scene.** The cave's fire mode moves into
  the engine as one sleep mode (amber only, dim, wake lock, timer); each
  scene paints its own warm light:
  - the cave: its flame;
  - the ship: its cabin lamp, which breathes slowly;
  - the trench: its oil lamp.

  The colour, timer and wake-lock checks of R-0061 AC5 hold in every
  scene.
- **AC6 — The rest carries over.** The mixer, background noise and
  binaural layer, Fourier view, physical instruments, recording (files
  named `nave-…`), URL parameters, `ESCENA=nave` for `grabar-video.sh`,
  and reduced motion.

## 4. Constraints & non-goals

- Procedural only (ADR-003). The physics is real (vacuum, structure-borne
  sound, inharmonic plate modes). Hull ticks and how a warp sounds are
  artistic licence, and the page labels them as such.
- **Not in scope:** the wormhole and its gravity curve (R-0051); new
  instruments (R-0059, R-0060).

## 5. Open questions

Recommendations in **bold**; settled when the owner reviews this PR.

1. **Who is aboard.** **The same time traveller.** Their gramophone is
   bolted to the console, so the three scenes share one character and
   one music chain.
2. **Sound outside.** **Silent space, as physics says.** Only hull
   contacts, the engine and thrusters are heard. The alternative is
   cinematic sound for passing asteroids, labelled as licence.
3. **What happens.**
   - **Asteroid fields in waves.**
   - **Comets and a ringed planet now and then.**
   - **A warp jump every 10–20 minutes, plus a "Saltar" button.**
4. **Sleep mode.** **Move the cave's fire mode into the engine, so every
   scene has one.** The ship's light is an amber cabin lamp that
   breathes slowly, 6 times a minute, a pace often used for relaxed
   breathing. This is a comfort feature, not a treatment.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-05 | **The ship is the next scene** | Owner: "Nave espacial". |

## Changelog

- 2026-12-05 — created as Draft with four open questions.
