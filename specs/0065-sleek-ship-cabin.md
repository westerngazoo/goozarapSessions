# SPEC-0065 — The sleek ship cabin and the music tablet

- **Status:** Accepted
- **Realizes:** R-0065
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-10
- **Depends on:** SPEC-0062, SPEC-0064
- **Module(s):** `demos/escenas/nave.js` only

## 1. Motivation

The ship's interior was drawn with flat rectangles, a tin desk lamp and
the shared wooden gramophone. The owner wants a starship bridge and a
tablet. Only the cabin part of `drawWorld` changes; everything inside
the window clip stays.

## 2. Design

`drawWorld` keeps drawing the view clipped to the window, then calls
`drawCabin(g, t)` and `drawTablet(g, t)`, both new in `nave.js`.

### Cabin (`drawCabin`)

| Part | Drawing |
|------|---------|
| Walls | vertical gradient #0d1117 → #07090c; two side pillars as rounded panels with a soft cyan-grey edge |
| Window frame | bevel: 16 px #1b222b stroke, a 2 px highlight #3a4552 inside, and a light line `rgba(150,190,230,0.18)` just outside |
| Strip lights | thin glowing bars along both pillars and under the console lip, breathing very slowly (±8 % at 0.05 Hz) |
| Ceiling light | warm glow at the top centre, breathing like the old lamp (0.9 ± 0.1 at 0.6 rad/s); its reflection on the glass stays |
| Console | a sloping surface: a trapezoid from y 512 to 720 with a rounded lip, gradient #1a2029 → #0c0f14 |
| Touch panels | rounded-rect buttons in bands: amber #e8a23a, lilac #b48cd8, pale blue #8fb8de, rose #d88c8c, at 40–70 % alpha; a few blink slowly with the same seeded phases as the old status lights |
| Displays | the radar and the hull-ring bars, each in a rounded dark display with a 1.5 px glowing frame; small mono readouts (`casco f₀ 310 Hz · B 0.012`, `campo` on/off, `velocidad`) |

### Tablet (`drawTablet`)

A rounded slab (230 × 150, radius 14) at the gramophone's old place,
tilted −4°, with a thin bezel and a faint stand behind it.

- **Header:** "Sinfonía blues n.º 1" and "clon maligno de Mozart y Hendrix".
- **Disc:** a dark disc with grooves and an amber label, turning at
  `t·0.9` rad while `running`, still when paused.
- **Sound bars:** 26 bars from an `AnalyserNode` (fftSize 256, log-spaced
  bins) tapped on the music's gain (`gramGain`, before the duck and master), created lazily once the audio graph exists; flat while
  paused or silent.
- **Progress:** a thin bar through the 12-bar blues chorus (the engine's
  `eighthIndex` modulo 96 eighths), labelled with the bar and its chord
  (`compás 5/12 · IV`): the music is generated, so there is no track
  length to show.
- **Controls:** drawn play/pause glyph matching `running`.

### Words

- `subtitle`: the traveller "trae su sinfonía en una tableta, recargada
  en la consola".
- `aria`: "consola, luz de cabina y una tableta con música".
- `labels.music` "Tableta", `labels.hudMusic` "tableta".

## 3. Verification

| AC | Check |
|----|-------|
| AC1, AC2 | screenshot of the cabin, before and after |
| AC3 | `__scene` debug: the tablet's disc angle advances while running and stops on pause; analyser bars non-zero while music plays (muted master: the analyser taps before it) |
| AC4 | `grep -n gramófono demos/escenas/nave.js` finds nothing in the ship's words |
| AC5 | `git diff --stat` touches only `nave.js` among scene files; `build.sh` builds all four; sleep-mode pixel check: 0 pixels with blue > red |
| AC6 | median of the cabin + tablet draw time over 600 frames |

All browser checks run silent: master gain 0 right after entering, the
tab closed and the preview server stopped afterwards.

### Results (2026-12-10, M5, Chrome in the app's browser pane, audio muted at the destination)

| AC | Result |
|----|--------|
| AC1, AC2 | cabin redrawn: rounded pillars with strip lights, bevelled window with a light line, ceiling light, sloping console, key bank, radar, hull-ring and status displays |
| AC3 | disc turns 0.90 rad/s while running, 0 while paused; tablet bars level ≈ 0.46–0.50 while playing (analyser before the muted master), 0 paused |
| AC4 | no "gramófono" left in `nave.js`; music label "Tableta" |
| AC5 | only `nave.js` changes among scene files; `build.sh` builds all four; inside-window drawing and `paintCabinLamp` untouched; `facets()` is "3d"; no console errors |
| AC6 | cabin + tablet: median 0.2 ms, p95 0.4 ms a frame (183 frames) |
