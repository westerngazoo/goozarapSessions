# ADR-003 · Refuge scenes: audio-visual worlds where you are safe inside

**Status**: accepted 2026-12-03 (owner decision, Gustavo Delgadillo).

## Context

ADR-001 re-centred the project on Fourier sound design. The owner then
asked for something larger: rendered **scenes**, sound *and* video —
a trip through space, nebulae, a safe cave with dinosaurs outside, a
war trench, entering a wormhole portal where "all the gravity changes"
— worlds where the listener feels **safe while the world outside is
chaotic**.

## Decision

1. Open **M10 — Refuge scenes** after M9's first bricks. A scene is a
   timeline of three layers:
   - **Inside** — near, steady, warm: fire crackle, drips, breath, the
     binaural bed (R-0044).
   - **The wall** — the material between you and the world (rock,
     trench roof, ship hull): **occlusion** (material low-pass) plus the
     reverb of *your* space.
   - **Outside** — far, chaotic, muffled: roars, footsteps, thunder,
     artillery, asteroids, rendered with **distance** (attenuation,
     high-frequency loss, delay).
2. Sounds are **procedural** (filtered noise, formants, partial banks),
   consistent with "sound is computed". Realism beyond synthesis comes
   from **user-supplied, licence-clean recordings** loaded into the
   existing sampler (R-0039) and passed through the same wall and
   distance — never from a model that generates audio.
3. Video is **procedural too** (fractal-noise nebulae, starfields,
   firelight, distant flashes), **driven by the same scene timeline**,
   so every outside event has its visual. Proposed stack: `wgpu`
   shaders render frames offline; an external `ffmpeg` binary encodes
   MP4. Not adopted until a **spike** (30 s nebula with audio) measures
   render time — 60 min at 1080p30 is ~108 000 frames.
4. A **gravity/time curve** can drive a whole scene (R-0051): it warps
   pitch and tempo of every layer (gravitational time dilation,
   `f_obs = f · √(1 − r_s/r)`; Morris–Thorne wormholes: `f · e^{Φ(r)}`),
   makes the hull's partials inharmonic under tidal stress
   (`fₖ = k·f₀·(1 + β k²)`), and adds the double-path echo of
   gravitational lensing — and bends the video the same way. The
   formulas are real physics; mapping them to sound is labelled
   artistic licence.
5. R-0045 (space soundscapes) stays in M9 as the **sound primitives**
   (Shepard–Risset warp, rumble, sidebands); the space-travel scene in
   M10 composes them.

6. **Symphonic music is synthesized and lives inside the world**
   (R-0052, owner decision 2026-12-03). Classical *compositions* are in
   the public domain, but *recordings* carry their own copyright, so
   music is rendered by the engine from public-domain scores (e.g.
   IMSLP, Mutopia — licence checked per file and recorded in the scene)
   rather than taken from recordings. Because the engine renders from a
   score, the same path plays **original pieces written for a scene**
   (by the owner, or composed with the M7 describe → music pipeline),
   which are ours outright and make each scene unique. It plays
   **diegetically**: from a
   gramophone, a radio or a ship's speaker, through a speaker model and
   the room's acoustics, and ducks under outside events — a waltz inside
   while bombs fall outside reinforces the refuge. Accepted risk: a
   convincing synthesized orchestra is a large effort and can sound
   "MIDI-like"; the diegetic speaker filter softens that, and the work
   is split into several requirements before it is specified.

## Rationale

- The "safe inside" feeling has a concrete acoustic recipe — near and
  bright inside, far and muffled outside (the "rain on a roof" effect)
  — so it can be specified and tested by measuring spectra and levels.
- Everything stays inspectable and deterministic: a scene is data, a
  render is a function of that data and a seed.
- Procedural visuals avoid licensing and keep video and audio on one
  clock.

## Consequences

- **First video in the project** and two new dependencies proposed
  (`wgpu`, external `ffmpeg`); each needs its own discussion per the
  dependency rule before landing.
- **Stereo becomes standard**, starting with R-0044.
- Still **no health claims**: a scene is a sound-and-image experience,
  not therapy.

## Alternatives considered

- **Stock footage / downloaded loops.** Rejected: licensing, no sync
  with the audio timeline, not "computed".
- **Live preview only (WebGL in the Tauri UI).** Deferred: useful for
  previewing, but the deliverable the owner wants is a rendered video
  file; the spike decides whether preview and render share shaders.
- **Neural video or audio generation.** Rejected, as in ADR-001.
