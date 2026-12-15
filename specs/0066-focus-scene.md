# SPEC-0066 — The focus scene

- **Status:** Draft
- **Realizes:** R-0066
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-15
- **Depends on:** SPEC-0061
- **Module(s):** `demos/escenas/` (`foco.js` new; `engine.html`: the `calm` flag)

## 1. Motivation

A scene whose whole design is the absence of surprises. It reuses the
engine; the only engine change is an opt-in `SCENE.calm` flag for two
things a scene cannot reach from outside.

## 2. Design

### Engine: `SCENE.calm`

| Where | Normal | `calm` |
|-------|--------|--------|
| record crackle gain (`crG`) | 0.5 | 0 |
| Alberti accent on the beat | ×1.41 | ×1.12 |
| Alberti velocity jitter | 0.85 + 0.30·u | 0.96 + 0.08·u |

The random draw `hum()` is still called once in each case, so the
music's timing stays in step. Without the flag nothing changes.

### Sound (`foco.js`)

- `buildWorld`: two looping pink noises (10 s and 13.7 s, seeds 71 and
  73), high-passed at 450 Hz and low-passed at 6.5 kHz, through
  `outTap(0.5, 1, 0.12)`, so the "Ventana" control muffles the rain.
  Gain `0.32·c` with a 1.5 s time constant (the "Lluvia" control).
- No `tickInside` events, no outside log lines.
- The music level starts at 40 %; preset "sueno".
- Bell: sines at f, 2.01f and 3.02f (levels 1, 0.25, 0.08, peak 0.03),
  `env` attack 1.4 s, release constant 0.9 s, oscillator stopped 9 s
  after its start. End of work: 523.25 Hz then 392 Hz, 1.8 s apart;
  end of rest: 392 then 523.25.

### Timer

States `idle | work | rest`, `phaseStart`, `phaseTotal`, on the audio
clock (`clock()`), so pausing the page pauses the timer. `tickInside`
advances to the next phase at `phaseStart + phaseTotal` and starts the
next one **from that exact time**, so it does not drift. The controls
are a new box after the engine's pause control: work and rest selects, a
"campanita" checkbox and one start/stop button, which enters the scene if
it is not running.

### Picture (1280×720)

- Static layer, drawn once to an offscreen canvas (and again when the
  fonts load): wall, window with a still out-of-focus city, desk,
  lamp pool, notebook (e^{iπ}+1=0, Σ1/n²=π²/6, ∫1/x dx=ln x,
  gcd(a,b)=gcd(b,r)), laptop with a Euclid `gcd` in Rust, mug, speaker.
- Per frame: 70 rain drops sliding at 14–34 px/s, alpha 0.16–0.30, and
  110 still beads, clipped to the window; the disc.
- Disc: centre (930, 235), radius 100, 12 ticks, wedge ending at 12
  o'clock. Numbers 40 px mono; state line 15 px.
- Sleep mode: a steady warm glow (`amber()`), no breathing.

## 3. Verification

| AC | Check |
|----|-------|
| AC1 | `build.sh` writes five pages; only `engine.html` changes among shared files, by the two `calm` lines; the other scenes do not set `calm` |
| AC2 | master RMS over 15 s of steady playback: mean 0.024, no jumps beyond the first read; RMS around a chime: max 0.033, largest step 0.008 per 45 ms |
| AC3 | screenshots; `__scene.drops()` is 70 |
| AC4 | start, skip to 3 s before the end: phase moves to rest with `blocks = 1`; pausing the page: the timer stops (Δ 0); stop button: back to idle |
| AC5 | no console errors |
| AC6 | the subtitle and the outside note |

All browser checks ran silent (the destination muted by a zero gain), the
tab was closed and the server stopped afterwards.

## 4. Results (2026-12-15, M5, in-app browser)

AC1–AC6 pass as above. Not verified: a long session, a phone, the owner's
ear and eye.
