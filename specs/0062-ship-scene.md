# SPEC-0062 — The ship scene, and sleep mode in the engine

- **Status:** Draft. Written on the recommended answers to R-0062 §5.
- **Realizes:** R-0062
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-05
- **Depends on:** SPEC-0061
- **Module(s):** `demos/escenas/` (`engine.html`, `nave.js`, `cueva.js`, `trinchera.js`)

## 1. Motivation

Third scene on the shared engine. The cave's fire mode becomes an engine
feature first, so every scene has a sleep mode without copying it.

## 2. Design

### Sleep mode in the engine (lands first, in its own PR)

The overlay, controls, timer, wake lock and fade move from `cueva.js` to
the engine unchanged. A scene opts in with:

| Field | Meaning |
|-------|---------|
| `sleep.label` | button text ("Modo fogata (para dormir)", "Luz de cabina (para dormir)", "Lámpara (para dormir)") |
| `sleep.paint(g, w, h, t, level, amber)` | draws one frame of the scene's warm light at `level` (brightness × timer fade), using `amber(k, warm, a)`, which returns `(255k, 255k·warm, 0, a)`: no blue by construction |

The cave passes its flame painter. The trench paints its oil lamp: one
glow, a small flame, a slow flicker. The ship paints a cabin lamp whose
glow breathes at 0.1 Hz, between 70 and 100 %.

### The ship: picture

- **Frame:**
  - the cabin fills the picture: hull ribs and dim panels;
  - the front window is a wide rounded hexagon in the upper two thirds;
  - the console runs along the bottom, with small blinking lights and
    two dim screens (a radar sweep, a waveform);
  - the gramophone is bolted at the right.
- **Nebula:** fBm value noise (5 octaves), computed once per palette on
  a 320×180 offscreen canvas and drawn scaled and slowly rotating. Each
  palette has three colours plus darkness. The next palette is
  precomputed, and after a jump the two crossfade over 4 s.
- **Stars:** 400 points in 3-D (x, y, z) moving toward the viewer at the
  ship's speed and projected `x' = cx + f·x/z`. They are respawned far
  away when they pass. Brightness grows as `1/z`. During warp each star
  is drawn as a streak from its previous to its current projection,
  with speed ×40.
- **Asteroids:** irregular polygons (8–12 seeded vertices) at a 3-D
  position, spinning, shaded by a fixed star direction: lit half amber,
  dark half near black. They spawn in fields (waves of 2–5 minutes) and
  pass to the sides of the ship.
- **Comets:** a nucleus with a dust tail that points away from the star.
- **Ringed planet:** a disc with a terminator and an elliptical ring,
  crossing slowly every 6–12 minutes.

### The ship: sound

- **Inside:**
  - life support: two detuned low tones (50/100 Hz) plus air from a vent
    (pink noise low-passed at 900 Hz);
  - instrument beeps: rare soft sine pairs at 1–2 kHz;
  - the ship's room reverb: RT 0.7 s, metal.
- **Engine:** brown noise low-passed at 110 Hz and a 32 Hz sine, its
  level following thrust (higher in warp).
- **Hull bank:** six band-pass modes with inharmonic partials
  `fₖ = f₀·k·√(1 + B k²)`, where `f₀` is 310 Hz and `B` is 0.012 (plate
  stiffness; Fletcher & Rossing ch. 3). Decay is 0.4–1.5 s, through the
  wall low-pass.
- **What reaches the hull:**
  - a micrometeoroid is a 1 ms impulse into the bank, panned by where it
    hits, often inside an asteroid field;
  - dust is a soft high-passed tick shower;
  - a thruster puff is a 0.2–0.5 s noise burst with a low thump, fired
    when the ship dodges a close asteroid.
- **Hull ticks:** sparse, after warp and on leaving a field. A short
  impulse into a damped copy of the bank. Thermal stress is the licence.
- **Warp (Shepard–Risset):** ten octave-spaced sines with a Gaussian
  amplitude over log frequency. All of them glide up one octave in 10 s
  while the envelope stays fixed, so the climb seems endless (Shepard
  1964; Risset). The engine swells, a flash marks arrival, and the music
  dips at most −2 dB.
- **Silence outside:** each passing object is logged as `en silencio`
  with no arrival time. The note under "Afuera" explains vacuum and
  structure-borne sound.

### Amendments from the implementation (2026-12-05)

1. **Silent log entries.** The engine's outside log can mark an entry
   `silent`. It then shows "en silencio" instead of an arrival time, and
   the HUD skips it.
2. **Asteroids are slower** (1.4–3.8 units/s from 32 units, one unit
   being 100 m). At 4–9 units/s they crossed the window in under 10 s,
   too fast to look at. A pass closer than 2.4 × 1.6 units fires a
   thruster puff and a console chime, and is logged as "asteroide muy
   cerca · esquivado".
3. **The warp is not logged:** it is the ship's own event, not something
   outside.
4. **Defaults:** the Cámara preset (physical clarinet, cello, strings and
   contrabass), "Tráfico espacial" at 50 %, the hull at 35 %. The Fourier
   view sits bottom left in videos, clear of the window.
5. **Console details:** a radar with the asteroids as blips, a screen
   with the hull's six partials, status lights, a desk lamp and bolts on
   the gramophone.

## 3. Acceptance criteria mapping

- **AC1:** both other pages rebuild; a statement-level diff shows only the
  sleep-mode move.
- **AC2:** browser run with debug hooks: a nebula, stars, asteroids, a
  comet and the planet (forced) seen in screenshots.
- **AC3:** no outside node is scheduled for a passing object (code
  review, plus a debug counter); hull pings follow field density; the log
  shows "en silencio".
- **AC4:** warp forced from the button, with screenshots of the streaks;
  the music bus gain trace dips by no more than 2 dB.
- **AC5:** sleep mode in all three scenes: 0 pixels with blue, the timer
  test hook reaching black and pause.
- **AC6:** `ESCENA=nave grabar-video.sh 1` gives a 1080p MP4.

## 4. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-05 | Sleep mode moves into the engine before the ship lands | Avoids copying it into each scene; one concern per PR. |

## Changelog

- 2026-12-05 — created as Draft.
- 2026-12-05 — amendments from the implementation.
