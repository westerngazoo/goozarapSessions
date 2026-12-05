# R-0061 — The cave: a second refuge scene, on a shared scene engine

- **Status:** Draft
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-05
- **Depends on:** R-0055 (trench demo in the repo, physical voices), R-0056 (flute, harp)
- **Realized by:** SPEC-0061 (Draft)
- **Verified by:** the browser checks below, a phone run of the fire mode, and the owner's verdict

## 1. Statement

A second browser scene, **"Cueva"**: night, deep inside a cave. Inside
you have a fire and water dripping from the rock, and a traveller's
gramophone playing the *Sinfonía blues n.º 1*. The cave mouth frames the
outside: a storm with rain and lightning, and **dinosaurs and other
animals passing as silhouettes** against the sky and the flashes. Their
footsteps and calls reach you late (sound is slower than light) and
muffled (by the rock and the distance).

For use on a phone at bedtime, a **fire mode** turns the whole screen into
warm firelight with no blue, dim and flickering slowly with the fire, and
fades the music and the light out over a chosen time.

Both scenes are built from **one scene engine** taken out of the trench
page. A scene supplies only its room, its wall, its outside, its
pictures and its texts.

## 2. Rationale

The owner liked the trench ("me gusta") and asked for more scenes, the
cave first (ADR-003 lists it). They then asked for animal and dinosaur
silhouettes ("que se vean sombras de animales o dinosaurios"), and for
the phone to show warm flame light in the cave, because it might help
them sleep ("tal vez ayuda a dormir"). Copying the trench page would
duplicate about 900 lines. The engine is shared instead, so the next
scenes (the ship, the wormhole) cost only their own parts.

## 3. Acceptance criteria

- **AC1 — One engine, two scenes, the trench unchanged.** `build.sh`
  makes `trinchera.html` and `cueva.html` from the shared engine and one
  scene file each. The trench keeps:
  - every control, preset and URL parameter;
  - the recording;
  - the physical voices.

  No code is duplicated between the scene files.
- **AC2 — Silhouettes outside.** At least four kinds of animal cross the
  cave mouth as dark silhouettes, each with its own moving gait (legs,
  neck, tail or wings). They are lit from behind by the sky and the
  lightning. The scene is never empty for more than about a minute.
- **AC3 — Light first, sound after.** The sound of every lightning bolt,
  footstep and call starts `d / 343 m/s` after its picture, where `d` is
  its distance. Thunder is darker and longer the further away it is. The
  footsteps of large animals are heard on the frames where their feet
  land, delayed by the same rule.
- **AC4 — Refuge acoustics.** Inside sounds are close and bright, in
  the cave's long reverb: the fire's crackle and drips that fall in the
  picture. Outside sounds pass a "depth in the cave" low-pass, the
  scene's wall control. The music never stops for events outside: at
  most a shallow dip, the owner's trench rule.
- **AC5 — Fire mode.** One button switches to a full-screen view of
  firelight:
  - **Colour:** every pixel is amber, with blue below 8 % of red.
  - **Brightness:** dim, adjustable.
  - **Flicker:** slow, in time with the crackle.
  - **Screen on:** the screen stays on while the mode runs, where the
    browser allows it.
  - **Sleep timer** (off, 15, 30, 60 or 90 minutes): fades the music,
    the noise and the light to silence and black over its last minutes.

  It is usable on a phone with one hand and leaves with one tap.
- **AC6 — Hours without a loop.** Animals, storms and calms come in
  waves from a seeded random source, so one hour does not sound like a
  repeating loop. The page runs an hour in the browser without growing
  memory.
- **AC7 — The rest carries over.** The cave scene keeps:
  - the mixer, background noise and binaural layer;
  - the Fourier view and the physical instruments;
  - video recording (files named `cueva-…`);
  - the URL parameters.

  `grabar-video.sh` records either scene. Reduced motion is respected.

## 4. Constraints & non-goals

- Procedural only (ADR-003): every sound and picture is computed, with
  no recordings and no images.
- Browser demo, outside the Rust workspace. The Rust scene model
  (R-0047–R-0049) is not replaced; this is the demo track the owner uses.
- Fire mode is a comfort feature, not a medical claim. Low warm light at
  night suppresses melatonin less than blue-rich light (Brainard et al.
  2001; Gooley et al. 2011), and that is all the page will say.
- **Not in scope:**
  - the space-ship and wormhole scenes (later requirements);
  - new instruments (R-0059, R-0060);
  - a native app.

## 5. Open questions

Recommendations in **bold**; settled when the owner reviews this PR.

1. **Setting.** **The Late Cretaceous at night, with a time traveller's
   gramophone by the fire.** The music chain stays the gramophone.
2. **Which animals.**
   - **A sauropod** (long neck, slow, deep footsteps).
   - **A tyrannosaur** (stalks, sniffs, roars).
   - **Pterosaurs** crossing the sky (screeches).
   - **A small herd of hadrosaurs** (honks from their crests).
3. **A close visit.** **Rarely, every 15–30 minutes, the tyrannosaur
   comes close to the mouth:**
   - a big silhouette, breathing, a low growl, dust trickling inside;
   - then it leaves;
   - never a loud jump scare: soft attacks, as in the trench.
4. **Weather.** **Storms and calm stretches alternate.** In the calm
   stretches you hear insects and frogs, and the sky shows stars and a
   distant volcano glow.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-05 | **The cave first; extract a shared scene engine before it** | Owner: "Cueva primero"; the engine avoids copying the trench page. |
| 2026-12-05 | **Animal and dinosaur silhouettes outside** | Owner: "que se vean sombras de animales o dinosaurios". |
| 2026-12-05 | **Fire mode: warm, dim, no blue, sleep timer** | Owner: the phone as warm flame light in the cave, "tal vez ayuda a dormir". |

## Changelog

- 2026-12-05 — created as Draft with four open questions.
