# R-0063 — The wormhole: a fourth refuge scene, where one gravity curve bends time

- **Status:** Draft
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-09
- **Depends on:** R-0062 (scene engine with sleep mode)
- **Realizes in the browser:** R-0051 (gravity/time curve), whose first scene is this one
- **Realized by:** SPEC-0063 (Draft)
- **Verified by:** the browser checks below, a video recording, and the owner's verdict

## 1. Statement

A fourth browser scene, **"Agujero de gusano"**. The time traveller's
capsule is wood and brass with a round porthole. The gramophone plays
the *Sinfonía blues n.º 1*, and two clocks hang on the wall: one says
**a bordo**, the other **estación**. A radio receives the time signal
of the station left behind: a pip every second and a call sign every
half minute.

Through the porthole a wormhole slowly grows. It is a sphere that shows
another sky inside it. Around it the stars bend into an Einstein ring.
The capsule falls into the wormhole's gravity well, crosses the throat,
and comes out under a different sky. Then the trip starts again.

**One curve, `u(t)`, says how deep the capsule is in the well, and it
drives everything (R-0051):**

- the dilation factor `D = 1/√(1 − K·u)`, which peaks at **3:2** in
  the throat;
- the **pitch** of the radio (× D);
- its **tempo** (station seconds arrive D times per second);
- its **echo** (the signal also arrives by a second path around the
  throat, later);
- the **picture**: the lensing, the starlight's blueshift (temperature
  × D), the station clock running fast, and a plot of the curve itself
  on the desk.

The gramophone and the on-board clock **never change**. In your own
time, a second lasts a second, and the page says so as the lesson.

## 2. Rationale

The owner chose the wormhole after the ship ("Agujero de gusano").
R-0051 has waited in the backlog for this scene. The shared engine
makes it cost only its own parts. It teaches what the other scenes
cannot:
- the trench and the cave teach that light comes before sound;
- the ship teaches that the vacuum is silent;
- the wormhole teaches that **time itself depends on where you are**.

## 3. Acceptance criteria

- **AC1 — On the engine.** `build.sh` produces `agujero.html` from
  `agujero.js`. The engine gains nothing scene-specific, and the other
  three scenes are unchanged.
- **AC2 — One curve.** A single function of time `u(t)` exists, and
  pitch, tempo, echo, lensing, blueshift and the station clock all read
  from it. Nothing else changes them.
  - `D(u = 0) = 1` and `D(u = 1) = 3/2` to within 0.1 cents.
  - Station pips are scheduled at the instants where
    `∫D dt` crosses each integer.
- **AC3 — The music is proper time.** The gramophone, the symphony's
  tempo and pitch, and the on-board clock do not depend on `u`. Crossing
  the throat dips the music by 2 dB at most, and it never stops.
- **AC4 — The view.**
  - A wormhole sphere that shows another sky (its own stars, band and
    spiral galaxy), with point-lens images of the stars around it:
    primary and secondary, forming an Einstein ring.
  - Star colours follow a blackbody at temperature × D.
  - Crossing the throat swaps the skies, and every trip reaches a new
    sky.
- **AC5 — The trip.** A trip comes every 12–20 minutes: a slow approach,
  a fall of about 90 s, about 20 s in the throat, and about 75 s
  climbing out. A **"Cruzar el agujero"** button starts the fall now.
  Each stage is logged, in silence.
- **AC6 — The rest carries over.** Sleep mode, with the radio dial as
  its warm light; the mixer, background noise and binaural layer;
  Fourier view; physical instruments; recording (files named
  `agujero-…`); URL parameters; `ESCENA=agujero` for `grabar-video.sh`;
  and reduced motion.

## 4. Constraints & non-goals

- Procedural only (ADR-003).
- The physics is labelled honestly:
  - the dilation formula is Schwarzschild's;
  - the lens is the point-lens equation;
  - the colour is a shifted blackbody.
- These are artistic licence, and the page says so:
  - a traversable (Ellis) wormhole has no such well; we give it one so
    it can be heard;
  - the trip is compressed in time;
  - the capsule creaking under tidal stress.
- **Not in scope:**
  - warping the symphony itself (see Q1);
  - 3-D meshes (the motoreel line, R-0064);
  - an offline or Rust render of R-0051, which stays in the backlog for
    the R-0047 scene model.

## 5. Open questions

- **Q1 — Does the curve bend the symphony too?**
  - Recommendation: **no**. Your own music is proper time, so bending it
    would teach the wrong lesson. The radio carries the curve instead.
  - The alternative is a "licencia" switch that bends the gramophone
    too, like in films.
- **Q2 — How deep is the well?**
  - Recommendation: a **peak at 3:2**, so the station's call sign lands
    a just fifth above, in tune with the symphony.
  - Alternatives: 7:4, which is more dramatic and dissonant, or 2:1, an
    octave, where the radio overlaps the melody.
- **Q3 — How often is there a trip?**
  - Recommendation: **every 12–20 minutes**, quiet in between, so the
    scene works for study and sleep.
  - The alternative is a shorter cycle for videos.
- **Q4 — The station's sound.**
  - Recommendation: **soft pips and a four-note call sign on the blues
    ratios**, with a slider that silences it (0 % = only the music and
    the cabin).

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-09 | **The wormhole is the next scene, and it realizes R-0051** | Owner: "Agujero de gusano". |

## Changelog

- 2026-12-09 — created as Draft with four open questions; implemented on the recommendations for the owner to try.
