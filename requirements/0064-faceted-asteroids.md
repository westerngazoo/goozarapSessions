# R-0064 — 3-D faceted asteroids in the ship scene

- **Status:** Done
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-09
- **Depends on:** R-0062 (the ship scene), ADR-005 (motoreel for 3-D objects)
- **Realized by:** SPEC-0064 (Accepted)
- **Verified by:** `crates/gooz-facets-wasm` tests, the browser checks in SPEC-0064 §6, and the owner's verdict

## 1. Statement

The asteroids outside the ship's window become **real low-poly rocks**.
Each one is a seeded, jittered icosphere of 80 faces. It tumbles as it
comes closer and is lit from the nearest star with the house's faceted
look: flat faces, a few tones of warm grey or amber, the lit side up and
to the left.

They are drawn by motoreel compiled to WebAssembly (ADR-005). Everything
else about them stays as R-0062 made it:

- where they appear, how fast they come and when they pass;
- the thruster puffs and the log entries;
- the radar blips.

If the module is not available, the scene draws the flat asteroids it
draws today.

## 2. Rationale

The owner asked for 3-D objects in the scenes through motoreel ("y en
paralelo motor reel 3d"), after a spike showed it is fast enough on a
desktop: 0.3 ms per frame for 5 asteroids, 2.2 ms for 50.

The flat polygons read as cut-outs. Rocks that turn and catch the light
make the outside a place.

This is the first object through ADR-005's path. The cave's dinosaurs
would follow it.

## 3. Acceptance criteria

- **AC1 — The rock.**
  - Each asteroid is a closed mesh of 42 vertices and 80 triangles, every
    face pointing outward.
  - It is a pure function of its seed: the same seed gives the same rock,
    and different seeds give different rocks.
  - Every third seed is amber; the rest are grey.
- **AC2 — Same place as the flat asteroid.**
  - An asteroid at the scene's `(X, Y, z)` with radius `R` is centred where
    the flat one is: `CX + X/z·F`, `CY + Y/z·F`, with `F = 1.3 × 210`.
  - Its size is `R/z·F`, within the squash and jitter of AC1.
- **AC3 — Lit from the star.** Faces turned toward the upper left are
  lighter than faces turned toward the lower right.
- **AC4 — Stable tones.** A face's tone depends only on its own angle to
  the light. Adding, moving or removing *another* asteroid changes no tone
  of this one. This is the jump ADR-005 measured, which this criterion
  rules out.
- **AC5 — Order, fade and the edges of view.**
  - A nearer asteroid is painted over a farther one.
  - Each asteroid carries its own fade: R-0062's fade-in as it comes out
    of the distance.
  - An asteroid behind the eye draws nothing.
  - One crossing the eye's plane draws only finite coordinates.
- **AC6 — The bridge is safe.** Every export rejects bad input with a
  negative code, never a panic and never NaN in the output:
  - calls before `init`, or a second `init`;
  - a slot out of range;
  - a non-positive or non-finite radius;
  - a non-finite pose;
  - a zero rotation.

  The module's export list is checked by `build.sh`.
- **AC7 — In the scene.**
  - `build.sh` inlines the module into `nave.html` only.
  - The ship draws its asteroids in 3-D. Their spawn times, speeds,
    positions, sound events, log entries and radar blips are the same as
    with the flat drawing.
  - `?flat=1`, or a page built without the module, draws the flat
    asteroids.
  - The trench and the cave pages do not change.
- **AC8 — Budget.** On a desktop Chrome, drawing a dense field (12
  asteroids, more than the ship ever shows) costs at most 2 ms per frame at
  p95, including the Canvas2D fills. The phone figure is recorded when
  measured (§5) and does not block this requirement.

## 4. Constraints & non-goals

- Procedural geometry only (ADR-003, ADR-005 §4). No OBJ or Blender
  assets.
- No change to the engine page (`engine.html`), the sound or the scene's
  timing.
- **Not in scope:**
  - the cave's dinosaurs;
  - comets and the ringed planet in 3-D;
  - a WebGL path;
  - a fixed-cut finish inside motoreel (ADR-005, open question 2).

## 5. Open questions

1. **The phone budget.** The owner runs the spike's page on the phone,
   which bounds how many 3-D objects a scene may show. This does not block
   R-0064: the ship shows 1–4 asteroids.
2. **Grey and amber.** Is one amber rock in three right, or should the
   amber ones be rarer? **Settled:** one in three stays (decision log).

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-09 | **Draft opened in parallel with the phone measurement** | Owner: "y en paralelo motor reel 3d". |
| 2026-12-10 | **One amber rock in three; ADR-005 accepted; merged (#102–#105)** | Owner, after trying the ship: "una de cada tres está bien, cierra el ADR". The phone budget stays open and does not block the ship. |

## Changelog

- 2026-12-09 — created as Draft, with ADR-005 (proposed).
- 2026-12-10 — Done: amber share settled, ADR-005 accepted, merged with R-0065 (#102–#105).
