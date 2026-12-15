# ADR-005 · 3-D faceted objects in the refuge scenes, drawn by motoreel

**Status**: accepted 2026-12-10. Proposed 2026-12-09 at the owner's request
("y en paralelo motor reel 3d"). The owner tried the 3-D ship and closed the
ADR ("una de cada tres está bien, cierra el ADR"). The phone measurement
(open question 1) was not reported; it stays a per-device limit to measure
before any scene shows more than the ship's 1–4 rocks.

## Context

The refuge scenes (ADR-003) draw in Canvas2D, procedurally. Their outside
objects are flat:

- the ship's asteroids are 8–12-sided polygons with a gradient;
- the cave's dinosaurs are silhouettes.

They read as cut-outs, not as rocks or animals.

The owner has a second Rust project, **motoreel**
(`https://github.com/westerngazoo/motoreel`). It is a motor-native
animation engine on **garust** (`https://github.com/westerngazoo/garust`),
the owner's geometric-algebra crate. Among other things it has:

- validated meshes (`Mesh`);
- a pinhole camera;
- depth ordering by separating planes;
- the low-poly «Facetas» finish, which lights each face by Lambert and
  paints it from a small tone ramp.

A spike on 2026-12-09 tested whether motoreel could draw low-poly objects
live in the scenes. It lives outside this repository, in
`~/code/lab/2026-12-motoreel-wasm`. It compiled motoreel to wasm32 with plain
`extern "C"` exports, in the same style as `gooz-physical-wasm`. It drew
seeded 80-face asteroids into a polygon buffer that Canvas2D paints. What it
measured:

| What | Result |
|---|---|
| Time per frame, Chrome 158 on an Apple M5 (CPU p50) | 0.3 ms at 5 asteroids · 0.9 ms at 20 · 2.2 ms at 50 · 4.5 ms at 100; rAF held 16.7 ms throughout |
| wasm compared with native | 1.4–2× slower |
| Module size | 150 KB raw, 54 KB gzip; ~200 KB as base64 inlined in a page |
| Tone stability | motoreel's batch banding makes tones jump at the ship's counts (1–4 asteroids); see Decision 3 |
| Phones | **not measured yet** (open question 1) |

## Decision

1. **motoreel draws the scenes' 3-D objects, compiled to WebAssembly in a
   new leaf crate, `crates/gooz-facets-wasm`.** It follows
   `gooz-physical-wasm` (ADR-004 §4, R-0055):
   - no `wasm-bindgen`;
   - one instance in a thread-local;
   - no `unsafe` beyond `#[unsafe(no_mangle)]`;
   - negative codes instead of panics.

   The scene's JavaScript keeps owning motion and events: it writes each
   object's pose (position, rotation, fade). Rust turns the posed meshes into
   ordered, shaded polygons in canvas pixels. Canvas2D fills them. The page
   inlines the module as base64 (`build.sh`), so it still works from
   `file://`.

2. **Dependencies: `motoreel` and `garust`, by git revision, never by
   path.**
   - Only `gooz-facets-wasm` depends on them; INV-6 gains that line.
   - motoreel is taken with `default-features = false`. The kernel's only
     dependency is then garust; its typesetting feature stays out.
   - The garust revision equals the one motoreel's own root manifest pins,
     so the graph holds one garust.
   - A bump is a deliberate change in its own PR, re-running the crate's
     tests.
   - Licences are compatible: motoreel and garust are MIT OR Apache-2.0,
     goozarap is MIT.

3. **Tones come from fixed cuts, not from motoreel's batch quantiles.**
   - **The problem.** «Facetas» splits a frame's faces into tone bands of
     equal population over the whole batch (rf-marca's `cuantizar`). A face
     can therefore change tone because another object entered or left. The
     spike measured this at 60 fps:
     - with 3 asteroids, 14.5 frames a minute saw more than 10 % of the
       faces change tone at once, and the worst frame 18 %;
     - with fixed cuts, no frame did.
   - **The rule here.** The crate takes the equal-population cuts of one
     reference asteroid, once, and keeps them. Each face's band then
     depends only on its own angle to the light.
   - **No motoreel change is needed.** It uses motoreel's public pieces:
     `lambert`, `Faceted::prim` and `Scene::surfaces`, whose surface ids
     carry the object index. The same index gives each object its own fade.
   - **Upstream.** A fixed-cut finish inside motoreel can be proposed later,
     as a motoreel requirement.
4. **Geometry stays procedural (ADR-003 §3).**
   - Asteroids are seeded icospheres: 42 vertices and 80 faces, squashed and
     jittered.
   - Later objects, such as the cave's dinosaurs, are built in Rust from
     seeded convex parts.
   - Loading hand-modelled assets is **not** decided here. motoreel can read
     OBJ, and it has a Blender props pipeline. Using either would add ~24 KB
     gzip of reader and an asset that is not computed, so it needs its own
     ADR.
5. **The flat drawing stays as the fallback.** If the module is missing or
   fails to start, a scene keeps its 2-D objects. Positions, timing, sound
   events and logs never depend on the 3-D path.

## Why

- **One source of truth for 3-D**, as ADR-004 chose for instruments.
  Writing a second projector and shader in JavaScript would duplicate
  motoreel, and the two would drift apart.
- **It fits the scenes as they are.** The polygon buffer is plain data:
  - the scene's own Canvas2D code paints it under the window clip, between
    the stars and the cabin;
  - no WebGL context is needed;
  - nothing changes in the engine page.
- **The math stays visible.** It is a pinhole projection, Lambert's cosine
  law and a stated banding rule, with no black-box renderer.

## Consequences

- **First external git dependencies in the workspace.**
  - CI fetches motoreel and garust from GitHub.
  - `cargo test --workspace` compiles them.
  - CI's wasm step gains a second crate.
- **`nave.html` grows by ~200 KB** of base64. Pages that use no 3-D object
  do not carry the module.
- **No new audio path.** Nothing here runs on the audio thread, and INV-1,
  INV-4 and INV-5 are untouched. INV-2 (bit-identical renders) is about
  audio. Pictures are deterministic per target, but wasm's `sin`/`cos` may
  differ from native in the last ulp.
- **The polygon count has a ceiling.** Canvas2D gets expensive beyond a
  few thousand polygons per frame. If a scene needs more, the same buffer
  can feed WebGL later.

## Alternatives considered

- **Hand-written 3-D in JavaScript.** Rejected: a second implementation of
  what motoreel already does, tested, and the reason ADR-004 compiled Rust
  instruments to wasm.
- **three.js or another WebGL engine.** Rejected: a large dependency for a
  few hundred faces; a different look (smooth, textured) from the house's
  low-poly finish; and its geometry would not be ours.
- **Copying motoreel's source into this repository.** Rejected: a fork
  that drifts.
- **Path dependencies, as in the spike.** Rejected: they break CI and every
  worktree. motoreel itself moved garust from a path to a git rev for this
  reason (its R-0024).
- **motoreel's batch quantiles as they are.** Rejected for the scenes: they
  pop at low object counts (Decision 3).

## Open questions

1. **Phone budget (not measured at acceptance).** The owner will run the spike's page on the phone with
   `?bench=1&ns=5,20,50,100`. That gives the per-device limit for objects on
   screen.
   - The ship shows 1–4 asteroids, so it is far below every desktop figure.
   - Until the result arrives, R-0064 caps the pool at 64 slots and does not
     add more objects than the ship has today.
2. **A fixed-cut finish in motoreel.** Should Decision 3 move upstream
   once a second consumer needs it? This is the owner's call, and would be
   a motoreel requirement.
3. **The dinosaurs' route.** Procedural convex parts in Rust are the
   default (Decision 4). The OBJ/Blender route needs its own ADR if it is
   ever wanted.
