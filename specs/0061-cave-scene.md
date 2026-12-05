# SPEC-0061 — The cave scene and the shared scene engine

- **Status:** Draft. Written on the recommended answers to R-0061 §5; revised if the owner picks otherwise.
- **Realizes:** R-0061
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-05
- **Depends on:** SPEC-0055 (build, worklet), SPEC-0056
- **Module(s):** `demos/escenas/` (replaces `demos/trinchera/`)

## 1. Motivation

The trench page is one 1 070-line file in which the engine and the scene
are mixed. R-0061 needs a second scene. The engine has to come out
first, without changing the trench, and then the cave is written as data
plus a few functions.

## 2. Design

### Layout and build

```text
demos/escenas/
  engine.html        page + shared engine (one IIFE), with markers
  trinchera.js       scene: the 2049 trench
  cueva.js           scene: the Cretaceous cave
  build.sh           wasm → engine + scene → dist/<scene>.html, one per scene
  grabar-video.sh    ESCENA=trinchera|cueva (default trinchera)
```

`build.sh` inserts the scene file at `/*__SCENE__*/` **inside the
engine's closure**. The scene can then use the engine's helpers (`ctx`,
`gain`, `filt`, `noiseSrc`, `outTap`, `visual`, `log`, `rand`) with no
module plumbing. This is textual inclusion, the same mechanism that
already inlines the WASM module and the worklet. ES modules would need a
server or an import map; that breaks `file://` and the artifact link,
which R-0055 kept working on purpose.

### The scene contract

A scene file defines one `const SCENE` object. Every field is required
unless marked optional; the engine calls the functions and reads the
data.

| Field | Meaning |
|-------|---------|
| `slug`, `title`, `subtitle`, `enterLabel`, `aria` | texts: page, start button, title card, download file name |
| `labels` | `{ music, chaos, wall, outsideNote, quiet }`: slider and HUD wording |
| `defaults` | `{ preset, chaos, wall }` |
| `buildWorld()` | builds the room reverb, the wall's low-pass and the field reverb (through engine helpers), and the ambient beds; called once in `buildGraph` |
| `onEnter(now)` | resets the scene's timers |
| `tickOutside(now, chaos)` | schedules outside events: sound delayed by `d / 343`, pictures pushed to `visual` |
| `tickInside(now)` | schedules inside events (drips, crackle) |
| `drawWorld(g, t, flash)` | draws the frame; the engine adds shake, the vignette, the HUD and the Fourier view |
| `fireLight(t)` | optional: brightness `0..1` of the scene's flame, for fire mode |

The engine keeps everything else, unchanged from the trench:
- the gramophone chain;
- music, instruments and physical voices;
- the noise bed, binaural layer and mixer;
- the Fourier view, recording and URL parameters.

`parapeto` stays as a URL parameter, and `muro` is added as an alias.

### Refactor check (AC1)

The engine extraction lands with the trench only. To check that nothing
changed:
- **HTML:** the built `trinchera.html` is diffed against the old page; it
  may differ only in where code sits.
- **Audio:** a 60 s browser run records the analysers' RMS per role and
  the outside log. The same seeds must give the same events.
- **Video:** `grabar-video.sh` records one minute.

### The cave: picture

- **Frame:** the inside rock fills the picture. The mouth is an
  irregular arch, a seeded polygon smoothed with quadratic curves. The
  outside is drawn only through it, clipped.
- **Outside, back to front:**
  1. the sky (stars in calm stretches, cloud during storms) and a
     distant volcano glow;
  2. a far ridge and jungle silhouettes (cycads, tree ferns), swaying;
  3. the animals;
  4. rain streaks;
  5. lightning bolts (a midpoint-displacement polyline) and their flash,
     which lights the sky and outlines every silhouette.
- **Animals:** procedural silhouettes, built from ellipses and limb
  segments driven by a gait phase:
  - **sauropod:** neck and tail as Bézier curves that sway; a four-beat
    walk; 0.4 m/s apparent.
  - **tyrannosaur:** two legs, head bob, tail counterbalance; stalks,
    stops, sniffs.
  - **hadrosaurs:** a herd of 3–6, mixed walking and grazing.
  - **pterosaurs:** two-stroke wing flap, crossing high.

  Each animal has a distance `d` (300–2 500 m). Size and darkness scale
  with `1/d`, and further animals sit higher on the ground plane. A foot
  landing pushes a `step` event for the sound.
- **Inside:**
  - the fire, with particles and an ember glow;
  - the rock walls lit by the fire's flicker, a radial gradient driven
    by `fireLight(t)`;
  - the gramophone by the fire;
  - drips falling from the ceiling. Each one's splash is the frame its
    sound starts.

### The cave: sound

- **Room:** cave reverb RT 2.4 s, early reflections at 9, 15, 23 and
  34 ms. Inside sounds go dry and to the room.
- **Wall (`labels.wall` = "Profundidad en la cueva"):** the same low-pass
  law as the trench's parapet (`2400 · 0.12^w` Hz). Sound reaching deep
  into a cave diffracts round the mouth and loses its highs.
- **Fire:** crackle (sparse random clicks, band-passed 2–6 kHz,
  occasional pops), plus a low roar (brown noise low-passed at 400 Hz),
  panned to the fire. Its envelope also drives `fireLight`.
- **Drips:** the trench's bubble drip (van den Doel 2005), more often,
  at a few fixed spots, in time with the picture.
- **Thunder:** two parts.
  - The crack: high-passed noise, near strikes only.
  - The rumble: low-passed noise under a random amplitude curve, lasting
    `1 + d/1000` s; its low-pass falls with distance (air absorption).

  It arrives `d / 343` after the flash. Strikes run 0.4–8 km away. The
  near ones shake the picture slightly, through the ground-borne thump
  of the trench's explosions.
- **Footsteps:** a 40→25 Hz sine sweep plus low-passed noise, scaled by
  mass and `1/d`, with the ground-borne thump leading as in the trench.
- **Calls** (procedural and formant-based; the mapping to real animals
  is artistic licence, since nobody has heard a dinosaur):
  - **tyrannosaur:** a low closed-mouth rumble (40–80 Hz) through
    formant band-passes at 250, 600 and 1 400 Hz, gliding down, 2–3 s.
    The trench's soft attack rule applies.
  - **hadrosaur:** a crest honk, a 110–180 Hz tone through a nasal
    resonance at about 500 Hz.
  - **pterosaur:** an FM screech at 1.5–3 kHz.
  - **sauropod:** a slow sub-bass groan at 30–45 Hz with an
    amplitude-modulated rumble.
- **Calm stretches:** insects (amplitude-modulated noise bands at
  4–6 kHz) and frogs (short pulsed tones at 300–800 Hz) outside, under
  the wall.
- **Close visit** (every 15–30 min, seeded): the tyrannosaur walks in
  front of the mouth at 30–60 m, sniffs and growls. Dust trickles inside
  (the trench's debris). The music dips by at most −2 dB.

### Fire mode (AC5)

- A full-screen canvas showing only firelight: a slowly drifting radial
  glow and a few soft flame tongues (noise-shaped).
- **Colour** is computed in the warm range only: `r = L`,
  `g = 0.45·L`, `b ≤ 0.06·L`, so blue stays below 8 % of red.
- **Brightness:** a slider at 5–60 %, default 25 %. CSS `filter` is not
  used, because colour is exact in the drawing.
- **Flicker:** follows the fire envelope (the same signal as the
  crackle), smoothed to under 1 Hz, so the light never strobes.
- **Screen:** the Screen Wake Lock API, where available, is released on
  exit. Fullscreen through `requestFullscreen`; on iOS, which has no
  element fullscreen, the canvas fills the viewport instead.
- **Sleep timer:** 0 (off), 15, 30, 60 or 90 min. Over the last
  `min(10 min, half the time)`, master gain and light fall along a
  cosine to 0. Then audio is suspended, the wake lock is released and
  the screen stays black.
- **Controls:** one tap shows the controls (brightness, timer, leave);
  they fade after 4 s.

### Amendments from the implementation (2026-12-05)

Measured in the browser while building; each keeps the design and fixes
a detail the draft guessed.

1. **Engine extras.**
   - The gramophone's drawing is shared (`drawGramophone`), since both
     refuges have one.
   - Pages get a `viewport` meta tag. The trench page never had one, so
     on a phone it rendered 980 px wide.
   - A scene may place the Fourier view in videos (`scopeAt`); the cave
     puts it top left, because its fire is bottom left.
2. **Fire mode has no blue at all** (`b = 0`, not `b ≤ 0.06·L`). With
   8-bit rounding, the dimmest pixels measured `b/r = 0.11`. Measured now:
   no pixel with blue, on a desktop and a 375×812 viewport.
3. **Fire mode defaults to 35 % brightness, with flames sized on the
   short side.** At 25 % the flame was barely visible on a phone held
   upright. Flame gradients fade to the same amber at alpha 0: canvas
   interpolates unpremultiplied, so fading to transparent black darkened
   the edges.
4. **The first close visit comes after 4–7 minutes**, then every 15–30,
   so it happens in a normal listening session.
5. **Animals enter at the edge of the mouth.** If the outside empties, a
   new animal arrives within 5–15 s. The plain and the mist are drawn
   lighter than any silhouette; with a dark ground the animals were
   invisible.
6. **The chaos slider is "Vida afuera"**: animal and lightning rates. At
   0 the outside is empty and only the rain is left.
7. **Ducking:** a near strike and the close visit dip the music to 0.8
   of its level (−1.9 dB), and it recovers within seconds.

## 3. Non-goals

The Rust scene model, new instruments, the other scenes, offline
rendering of video.

## 4. Open questions

None of its own; R-0061 §5 is assumed at its recommendations.

## 5. Acceptance criteria mapping

- **AC1:**
  - both pages build;
  - the trench refactor check above;
  - a `grep` that no scene function body is repeated across scene files.
- **AC2 / AC3:** a browser run with debug hooks.
  - A `visual`/`log` dump over 10 minutes shows at least four animal
    kinds and no empty stretch longer than 60 s.
  - For every event, the sound start minus the picture time equals
    `d / 343` within 10 ms.
- **AC4:**
  - the wall slider moves the outside low-pass, read back from the node;
  - no music bus ducks deeper than 2 dB, from a gain trace.
- **AC5:**
  - the fire canvas's pixels sampled: `max(b / r) < 0.08`;
  - the timer at 1 min (a test hook) reaches silence and black, and
    releases the wake lock;
  - a phone viewport run (375×812).
- **AC6:** a 60 min run in the browser with the heap sampled every
  5 min; no upward trend beyond 10 %.
- **AC7:**
  - URL parameters and recording run on `cueva.html`;
  - `ESCENA=cueva grabar-video.sh 1` gives a 1-minute MP4.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-05 | Textual inclusion of the scene into the engine's closure | Keeps `file://` and the artifact link working (no modules, no fetch); same mechanism as the WASM inlining. |
| 2026-12-05 | Refactor lands first, trench only, in its own PR | One concern per PR; the trench must not change. |

## Changelog

- 2026-12-05 — created as Draft.
- 2026-12-05 — amendments from the implementation.
