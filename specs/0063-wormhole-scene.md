# SPEC-0063 — The wormhole scene: one gravity curve bends time

- **Status:** Accepted
- **Realizes:** R-0063 (and, in the browser, R-0051)
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-09
- **Depends on:** SPEC-0062
- **Module(s):** `demos/escenas/` (`agujero.js`; `grabar-video.sh` comment)

## 1. Motivation

This is the fourth scene on the shared engine, and R-0051's idea made
audible. The whole scene hangs on one function of time, so the lesson
("time depends on where you are") is in the code's shape as well as on
the page.

## 2. Design

### The curve

`u(t) ∈ [0, 1]` is how deep the capsule is in the well. It is keyframes
joined by smoothsteps. From it:

| Quantity | Formula | At the throat (u = 1) |
|----------|---------|-----------------------|
| Dilation | `D = 1/√(1 − K·u)`, `K = 1 − 1/D_max²`, `D_max = 3/2` (Schwarzschild: `r_s/r = K·u`) | 3:2 exactly |
| Radio pitch | pips at `800·D` Hz, call sign at `440·ratio·D` | a just fifth up |
| Radio tempo | a station second every `1/D` s: `τ = ∫D dt`, integrated in 5 ms steps 150 ms ahead | 1.5 pips/s |
| Echo | a delay line after the radio, delay `0.08 + 1.1·(D − 1)` s, level `0.45·u` | 0.63 s |
| Static and the well's rumble | `0.25·c·(0.3 + 0.7u)` and `0.2·u²` | loudest |
| Lens | throat radius `r_T = 5 + 205·u^1.5` px, Einstein radius `θ_E = 1.35·r_T` | fills the porthole |
| Star colour | blackbody at `T·D` (Tanner Helland's fit), brightness × `(0.75 + 0.25·D²)` | bluer, brighter |
| Station clock | its hands read `τ` | runs 1.5× |

`r_s` = 300 000 km (about 10⁵ solar masses), so the tidal acceleration
at the throat is about 0.05 g. It is used only for the distances in the
log.

### The trip

Planned with `planTrip(now, approach, u₀)`:

- an approach to `u = 0.25` (240 s the first time, then 300–420 s);
- the fall to 1, which takes `max(20, 90·(1 − u_from)/0.75)` s;
- 20 s in the throat; the crossing happens in the middle of it;
- a 75 s climb back to 0.

The next trip comes 240–600 s after the climb, so a cycle lasts about
13–19 minutes.

"Cruzar el agujero" replans from the current `u` with no approach. Once
the throat is reached, it is ignored.

### Picture

- **The cabin:**
  - wood panelling and a brass porthole (radius 205 px);
  - two clocks, **A BORDO** (`t`) and **ESTACIÓN** (`τ`), with their
    difference in seconds;
  - the radio, with a dial whose needle shows `D` from 1:1 to 3:2, and
    the echo delay;
  - a desk lamp;
  - the curve plotted on paper, from `t − 3 min` to `t + 7 min`, with a
    dot for now;
  - the gramophone.
- **A sky:**
  - 650 stars, between 2800 and 12000 K;
  - a band of 900 faint points;
  - a two-armed spiral galaxy of 500 points;
  - a background tint.

  Each point is in one of 12 temperature bins, so a frame needs only 12
  colours.
- **This side:** each point is lensed by the point-lens equation
  (Einstein 1936):
  - θ± = (β ± √(β² + 4θ_E²))/2;
  - the magnifications are (μ ± 1)/2;
  - the secondary image is drawn only outside the throat.
- **The other side:** the next sky, squashed into the throat by
  `r' = r_T·tanh(r/420)`, with a rim of light at the Einstein ring.
- **Crossing:** a flash, then the skies swap: the next sky becomes this
  side, and a new sky is made. For 12 s the new sky unfolds from the
  squashed mapping to the true one. The unfold starts from the mapping
  that was just on screen, so only the flash hides the change.

### Sound

- **Cabin:** pink noise low-passed at 600 Hz.
- **Radio chain:**
  - high-pass at 300 Hz, band-pass at 1.4 kHz, then a soft tanh;
  - the output splits into a direct path and the echo, both through
    `outTap`, so the wall slider ("Tono de la radio") is its tone knob;
  - static is band-passed noise.
- **Station signal:**
  - a pip each station second: 35 ms, or 120 ms on the tens;
  - every 30 station seconds, the call sign 1 : 7/6 : 3/2 : 7/4 on
    triangle and sine.

  Every duration is divided by `D`.
- **Creaks:** when `u > 0.35`, a narrow band-pass noise sweeping down,
  at a rate that grows as `u²`.
- **Crossing:**
  - an 8 s rising noise rush;
  - a whoomp falling from 60 to 28 Hz;
  - `duckGain` to 0.8 (−1.9 dB), then back.
- **Proper time:** nothing in the scene touches the music's tempo or
  pitch, and nothing touches the on-board clock.

## 3. Acceptance criteria mapping

- **AC1:**
  - `build.sh` writes `agujero.html`. The other three pages rebuild.
  - The PR changes only `agujero.js`, documentation, and one comment in
    `grabar-video.sh`.
- **AC2:**
  - Debug hooks (`?debug=1`, `window.__scene`):
    - `dilation(0) = 1`;
    - `1200·log₂(dilation(1)/1.5) = 0` cents;
    - over a 40 s fall from u = 0.6, 53 pips (mean D ≈ 1.3).
  - Code review: `u` is the only input to the radio, lens, colour and
    station clock.
- **AC3:** code review: the scene never writes the music scheduler,
  `BPM`, `musicBus` or the gramophone chain. Its only write is a
  `duckGain` dip, and 0.8 is −1.94 dB.
- **AC4:** browser screenshots:
  - the throat at u = 0.6 with the other sky and the galaxy inside;
  - the porthole filled in the throat;
  - the new sky unfolding after the crossing.
- **AC5:** browser run of a forced crossing:
  - the log reads "agujero de gusano a la vista", then "cayendo hacia
    el cuello", then "cruzando el cuello · reloj ×1.500";
  - the station clock ends +29 s ahead.
- **AC6:**
  - Sleep mode: 0 pixels with blue (1009×768).
  - `ESCENA=agujero grabar-video.sh 1` gives a 60 s 1080p MP4 (H.264/AAC); the curve sits under the radio, clear of the Fourier view.
  - With reduced motion, the sky stops turning and the wormhole stops
    wobbling.
  - A frame takes 1.7 ms median (M-series Mac, pane hidden).

## 4. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-09 | Points, not textures, for the skies | Lensing moves each point exactly; textures would need a per-pixel warp the 2-D canvas cannot do cheaply. |
| 2026-12-09 | The radio carries the curve, not the gramophone | Proper time is the lesson (R-0063 Q1, accepted by the owner). |

## Changelog

- 2026-12-09 — created as Draft with the implementation, for the owner to try.
- 2026-12-09 — Accepted with R-0063 (#100).
