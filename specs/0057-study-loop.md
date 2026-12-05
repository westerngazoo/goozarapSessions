# SPEC-0057 — Study loop: a seamless lofi bed with one «calma ↔ energía» control

- **Status:** Draft — implemented on branch `R-0057-study-loop` for the owner's
  review; the owner accepts it (or amends it) with that branch
- **Realizes:** R-0057
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-04
- **Depends on:** SPEC-0001, SPEC-0002, SPEC-0007, SPEC-0009, SPEC-0033
- **Module(s):** `crates/gooz-ratio` (`swing.rs`), `crates/gooz-dsp`
  (`filter.rs`, `looping.rs`, `level.rs`), `crates/gooz-synth` (`drums.rs`:
  one-shot hits; `study/`: the arrangement)

## 1. Motivation

Realize R-0057: the study bed Akademos R-0125 plays in the browser, and the
primitives its spike had to write as glue (spike: goozarap branch
`akademos-study-music` @ `98796ac`, `scratch/study-loop/src/lib.rs`).

## 2. Design

### 2.1 Where each piece lives

Each primitive goes to the crate whose concern it is; the arrangement goes to
`gooz-synth`, because it is an instrument render built from that crate's voices,
and because Akademos pins `gooz-ratio` and `gooz-synth` (R-0125 P6). No new
dependency; INV-6 is unchanged (`gooz-synth` already depends on `gooz-dsp` and
`gooz-ratio`).

| Primitive | Crate | Why there |
|---|---|---|
| `Swing` | `gooz-ratio` | Rhythm math: where a step lands in a bar, no audio. |
| `LowPass`, `HighPass` | `gooz-dsp` | The crate promises filters and has none (its manifest). |
| `mix_wrapped` | `gooz-dsp` | A signal operation on buffers: mix into a loop, tails fold back. |
| `stage_loudness` | `gooz-dsp` | A signal operation on buffers: RMS target under a peak ceiling. |
| `render_hit` | `gooz-synth` | The kit's voices live there; `render_beat` renders only whole bars. |
| `study_loop`, `StudyLoop`, `StudyKnobs` | `gooz-synth` | The arrangement, from the crate's own voices. |

### 2.2 Swing (`gooz-ratio`)

Steps come in pairs; the off-beat of each pair is delayed. With swing fraction
`s` (where the off-beat lands inside its pair: `0.5` straight, `2/3` triplet),
step `i` of `n` lands at bar phase

```
φ(i) = (i + δ(i)) / n,   δ(i) = 0 for even i,   δ(i) = 2s − 1 for odd i.
```

`Swing::new(s)` accepts `s ∈ [0.5, 0.75]` (`BeatError::InvalidSwing`
otherwise, NaN included): the range of Roger Linn's MPC swing (50–75 %), the
prior art for swing as one number. `phase(step, steps)` rejects `steps = 0`
(`EmptyGrid`); a step past the bar continues into the next one (phase ≥ 1).

### 2.3 Filters (`gooz-dsp`)

One-pole low-pass, `y[n] = y[n−1] + a·(x[n] − y[n−1])`,
`a = 1 − e^(−2π f_c / f_s)` (Smith, *Introduction to Digital Filters*, the
one-pole section; computed with `expm1` for accuracy at low cutoffs). The
high-pass is its complement, `x − lowpass(x)`, so a high-pass is a low-pass
inside (no duplicated recurrence). 6 dB/oct each; the master low-pass
cascades three (18 dB/oct, §2.8). State is `f64`; buffers are `f32`.

- `LowPass::new(cutoff_hz, sample_rate)` / `HighPass::new(…)`: rejects a zero
  sample rate (`InvalidSampleRate`) and a cutoff that is not finite, not
  positive, or at/above Nyquist (`InvalidCutoff`, new; R6).
- `process(&mut self, buf)`: filters in place, carrying state across calls (so
  a caller may filter block by block). Rejects a non-finite sample
  (`NonFiniteSample`) before touching buffer or state.
- `process_looped(&mut self, buf)`: filters `buf` **as one period of a
  periodic signal**, so the result loops without a seam. The state is set to the
  periodic steady state in closed form: one pass from zero gives `y₀ₑ`, the
  output at the end with zero initial state; with `p = 1 − a`, the periodic
  initial state solves `y = pᴺ·y + y₀ₑ`, so `y = y₀ₑ / (1 − pᴺ)`, and
  `1 − pᴺ = −expm1(−2π f_c N / f_s)`. Exact (to rounding) for any cutoff, one
  extra read-only pass. The spike primed on the last 8 192 samples instead,
  which is approximate and depends on the cutoff.

### 2.4 Wrap-around mixing (`gooz-dsp`)

`mix_wrapped(dst, src, at, gain)`: `dst[(at + i) mod N] += gain · src[i]` for
every `i` — a tail that rings past the end of a loop folds back onto its
start, as often as it is longer than the loop. Rejects an empty `dst`
(`EmptySignal`), a non-finite gain (`InvalidLevel`, new) or source sample
(`NonFiniteSample`), before touching `dst`. Implemented in contiguous runs, not
a modulo per sample.

### 2.5 Loudness staging (`gooz-dsp`)

`stage_loudness(buf, target_rms, peak_ceiling) -> Result<f32, DspError>`
scales by `g = min(target_rms / rms, peak_ceiling / peak)` and returns `g`:
the RMS target unless that would push a peak past the ceiling. The output is
clamped to `±peak_ceiling`, so the ceiling holds exactly, not to within one
rounding. Rejects targets that are not finite or not in `(0, 1]`
(`InvalidLevel`), an empty buffer, a non-finite sample, and a buffer with no
level to scale (`Silent`), leaving the buffer untouched.

### 2.6 One drum hit (`gooz-synth`)

`render_hit(kind, sample_rate) -> Vec<f32>`: the kit's one-shot exactly as
`render_beat` places it (kick 0.20 s, snare 0.15 s, hat 0.05 s), unscaled.
`render_beat`'s internal `mix_hit` calls it, so the two cannot drift. Empty for
a zero sample rate.

### 2.7 The mapping (`StudyKnobs`)

`StudyKnobs::for_energy(energy) -> Result<StudyKnobs, StudyError>` is the
table of R-0057 §3 as code, linear in energy `e` unless stated:

| Knob | Formula | 0 · 0.5 · 1 |
|---|---|---|
| `bpm` | `68 + 18e` | 68 · 77 · 86 |
| `swing` | `0.58 − 0.03e` | 0.58 · 0.565 · 0.55 |
| `max_complexity` (Tenney height) | `5 + 3e` | 5 · 6.5 · 8 |
| `kick_onsets` | `2` if `e < 0.5` else `3` | 2 · 3 · 3 |
| `hat_onsets` | `round(4 + 6e)` | 4 · 7 · 10 |
| `chord_hits` | `1` if `e < 0.75` else `2` | 1 · 1 · 2 |
| `melody_notes` | `floor(3e)` | 0 · 1 · 3 |
| `bass_notes` | `1 + round(2e)` | 1 · 2 · 3 |
| `brightness_hz` | `2400 + 1800e` | 2400 · 3300 · 4200 |
| `drum_levels` (kick, snare, hat) | `0.55+0.20e`, `0.22+0.16e`, `0.10+0.06e` | — |

Chord tones above the chord root, kept when their Tenney height `log₂(n·d)` is
at most `max_complexity`: major `1, 3/2, 5/4, 7/4, 9/8, 15/8` (heights 0, 2.58,
4.32, 4.81, 6.17, 6.91); minor `1, 3/2, 6/5, 9/8, 9/5` (0, 2.58, 4.91, 6.17,
5.49). So calma already has the harmonic seventh 7:4 on major chords, the
ninth 9:8 enters at `e ≈ 0.39`, 15:8 at `e ≈ 0.64`. **Note:** R-0125 §6 lists
9:5 with the energía column; its height is 5.49, so it enters at `e ≈ 0.16`.
The heights column (5 · 6.5 · 8) is what is implemented; the prose there is
loose by one ratio.

### 2.8 The arrangement (`StudyLoop`)

The spike's arrangement, restructured so it renders one bar at a time:

- **Seeded choices** (SplitMix64, Steele et al., 2014): one of four
  just-intonation four-chord progressions (I–vi–IV–V, ii–V–I–vi, I–iii–vi–IV,
  vi–IV–I–V, roots as ratios of the key), one of three keys (F3, G3, A3:
  174.61, 196, 220 Hz).
- **Keys:** per chord hit (step 0; also step 10 at two hits), a slow strum
  (`35 − 15e` ms between tones, ±4 ms jitter) of the chord's tones folded into
  `[165, 330)` Hz: a Karplus-Strong pluck (decay 0.994) over a soft sine body
  (`render_808`, decay 2.2 s, drive 0.10) held to the next hit.
- **Melody:** `melody_notes` plucks (decay 0.993) on shuffled off-beat slots,
  walking the chord's tones folded into `[330, 660)` Hz.
- **Bass:** the chord root folded into `[55, 110)` Hz, `render_808` (glide
  50 ms, decay 1.1 s, drive 0.12): root held; root + pickup; root, fifth,
  pickup.
- **Drums:** kick `E(kick_onsets,16)`, snare `E(2,16)` rotated by 4 and laid
  back 12 ms, hat `E(hat_onsets,16)` rotated by 2; accents on the beat, ±8 %
  level humanisation; every hit is `render_hit`.
- **Swing** places every event: `Swing::phase` of its sixteenth.

Every event of bar `b` is rendered and mixed into a loop buffer of exactly
`round(bars · bar_secs · f_s)` samples with `mix_wrapped`, at
`round(t · f_s) mod N` (a negative jitter wraps to the loop's end). Tails that
ring past the end fold onto the start. After the last bar, the master chain:
three `LowPass::process_looped` at `brightness_hz` (18 dB/oct), one
`HighPass::process_looped` at 40 Hz (the kick's rumble), then
`stage_loudness(0.1, 0.631)`: −20 dBFS RMS, peak ≤ −4 dBFS (1 dB under
R-0125's −3 dBFS budget). Because the mix wraps and the filters are periodic,
the seam is just another sample step (AC2).

The RNG is consumed bar by bar in a fixed order (keys jitter, melody, drums),
so the per-bar form and the one-call form are the same computation: AC7 holds
by construction and is pinned by a test.

### 2.9 Errors and limits

```rust
pub enum StudyError {
    InvalidEnergy,           // NaN, ±∞, or outside [0, 1]
    InvalidBars,             // 0, or more than MAX_BARS (32)
    InvalidSampleRate,       // outside [MIN_SAMPLE_RATE, MAX_SAMPLE_RATE] = [16 000, 192 000]
    Ratio(RatioError), Beat(BeatError), Dsp(DspError), // unreachable: constants
}
```

- **Reject, not clamp.** The spike clamped energy and returned an empty loop for
  zero bars or rate. A typed error is the house rule (R4) and lets the caller
  tell «nothing to play» from a bug; Akademos validates its stored settings
  (R-0125 Pruebas, step 2) before calling.
- **32 bars** bounds the allocation: 32 bars at 68 BPM are 113 s, ≈ 87 MB of
  `f32` at 192 kHz and ≈ 10 MB at 22.05 kHz; Akademos uses 8.
- **16 kHz minimum** keeps the brightest low-pass (4.2 kHz) and the melody's
  plucks well under Nyquist (R6); 22.05 kHz is Akademos' rate (R-0125 P7).
- The last three variants carry errors from goozarap's own constructors, which
  only ever see constants here; they exist so no path needs `unwrap` (R4).

### 2.10 Measured on the implementation (2026-12-05)

- **AC10, `wasm32`.** `gooz-ratio`, `gooz-dsp` and `gooz-synth` build for
  `wasm32-unknown-unknown` (debug and release). A scratch `cdylib` outside the
  workspace with two raw exports (`study_render`, `study_len`; LTO, one codegen
  unit, `panic = "abort"`), without `wasm-opt` (not installed here):

  | Profile | Raw | gzip -9 |
  |---|---|---|
  | `-O3` | 88.2 KB | 33.5 KB |
  | `-O3`, stripped | 80.4 KB | 30.7 KB |
  | `-Oz` | 74.5 KB | 30.6 KB |

  Inside R-0125 §7's budget (≤ 100 KB raw, ≤ 40 KB gzip) even before
  `wasm-opt`. Exports: `memory`, `study_render`, `study_len` (plus the
  linker's `__data_end`, `__heap_base`).
- **AC7, cost.** On a loaded M-series Mac (load average ≈ 14, so every figure
  is inflated — the spike, re-run in the same minutes, took 92–111 ms where
  R-0125 measured it quieter): 8 bars at 22.05 kHz native in 121–165 ms
  (median of 5), the worst bar 13–20 ms, `finish` 22–30 ms; in V8 (Node,
  `-O3`) 196–231 ms for the whole loop. The keys' sine bodies (`render_808`
  per chord tone, ≈ 2 ms each at 22.05 kHz) are ≈ 75 % of a bar; `finish`
  (three looped low-passes, a looped high-pass, staging) costs about 1.5 bars.
  So the per-bar slice is near R-0125's 20 ms in the browser and `finish` is
  over it; if Akademos' long-task check trips, the follow-ups are a staged
  `finish` and a cheaper keys body — not done here.
- **Robustness sweep** (release, not a test): 60 seeds × energies 0, 0.3,
  0.6, 0.8, 1 × 22.05 and 44.1 kHz, 8 bars: worst energy above 5 kHz −31.7 dB,
  worst per-bar RMS spread 1.28 dB, worst peak −4.00 dBFS, worst seam half the
  largest inner step.

## 3. Code outline

```rust
// gooz-ratio
pub struct Swing { fraction: f64 }
impl Swing {
    pub const STRAIGHT: Swing;
    pub fn new(fraction: f64) -> Result<Swing, BeatError>;
    pub fn fraction(self) -> f64;
    pub fn phase(self, step: u32, steps: u32) -> Result<f64, BeatError>;
}

// gooz-dsp
pub struct LowPass { .. }
impl LowPass {
    pub fn new(cutoff_hz: f64, sample_rate: u32) -> Result<LowPass, DspError>;
    pub fn process(&mut self, buf: &mut [f32]) -> Result<(), DspError>;
    pub fn process_looped(&mut self, buf: &mut [f32]) -> Result<(), DspError>;
}
pub struct HighPass { low: LowPass }   // same three functions
pub fn mix_wrapped(dst: &mut [f32], src: &[f32], at: usize, gain: f32) -> Result<(), DspError>;
pub fn stage_loudness(buf: &mut [f32], target_rms: f32, peak_ceiling: f32) -> Result<f32, DspError>;

// gooz-synth
pub fn render_hit(kind: DrumKind, sample_rate: u32) -> Vec<f32>;
pub struct StudyKnobs { pub bpm: f64, pub swing: f64, .. }
impl StudyKnobs { pub fn for_energy(energy: f32) -> Result<StudyKnobs, StudyError>; }
pub struct StudyLoop { .. }
impl StudyLoop {
    pub fn new(energy: f32, seed: u64, bars: u32, sample_rate: u32) -> Result<StudyLoop, StudyError>;
    pub fn knobs(&self) -> &StudyKnobs;
    pub fn samples(&self) -> usize;        // length of the finished loop
    pub fn bars(&self) -> u32;
    pub fn bars_rendered(&self) -> u32;
    pub fn render_bar(&mut self) -> Result<bool, StudyError>;  // false: nothing left
    pub fn finish(self) -> Result<Vec<f32>, StudyError>;       // remaining bars + master chain
}
pub fn study_loop(energy: f32, seed: u64, bars: u32, sample_rate: u32) -> Result<Vec<f32>, StudyError>;
```

## 4. Non-goals

Stereo, crossfades and the player (Akademos), other styles, R-0034's
reverb/EQ chain, a `wasm-bindgen` surface, CI changes (a `wasm32` build step
for `gooz-synth` is suggested in the PR, not made here).

## 5. Open questions

- **Error contract** (§2.9): reject vs. clamp, the 32-bar and 16–192 kHz
  limits — the owner's review.
- **18 dB/oct, not 12.** R-0125 §6 says 12 dB/oct, and also asks for the
  energy above 5 kHz to be ≥ 30 dB under the total. Measured with a Welch
  spectrum (Hann, 4096-sample frames, hop 2048), the spike gives at
  22.05 kHz −37 / −33 / −29 / −27 dB at energy 0 / 0.5 / 0.75 / 1 (at
  44.1 kHz: −40 / −35 / −31 / −29.5), and this arrangement at 12 dB/oct
  agrees (−38.5 / −33.2 / −29.8 / −27.6). The HF comes from the noise-excited
  voices — muting the keys plucks gains 2.3 dB, the snare 2.1 dB, the hats
  0.8 dB — and sits just above the cutoff, where two poles barely act. A third
  pole at the same cutoffs gives −46.5 / −39 / −34.7 / −32 dB (44.1 kHz: −48 /
  −41 / −34). Adopted pending the owner's ear; the alternative is 12 dB/oct
  with softer pluck excitation and drums.
- **The balance of the parts** differs slightly from the spike: the spike
  peak-normalised all plucks together (`render_notes`), which a per-bar render
  cannot do; here each part has a fixed gain. The listening run judges it.

## 6. Acceptance criteria mapping

All in `crates/*/tests/acceptance_r0057.rs` unless stated.

- [ ] **AC1** → `gooz-synth`: the length formula for energies 0/0.5/1, bars
  1/4/8, rates 22 050 and 44 100; `StudyLoop::samples` agrees.
- [ ] **AC2** → seam jump strictly under the largest inner step, three energies
  × three seeds.
- [ ] **AC3** → finite; peak ≤ −3 dBFS; RMS within −24..−18 dBFS.
- [ ] **AC4** → same inputs bit-identical; another seed differs.
- [ ] **AC5** → `StudyKnobs` equals the table at 0/0.5/1; tempo, tension and
  brightness strictly rise and density (onsets + hits + notes per bar) rises
  over an energy sweep; the render is shorter and, per seed, its share of
  energy above 2 kHz strictly higher (the sub-bass dominates the spectral
  centroid, which is therefore not used).
- [ ] **AC6** → Welch power spectrum: energy above 5 kHz ≥ 30 dB under the
  total at 22 050 and 44 100 Hz; per-bar RMS spread ≤ 2 dB.
- [ ] **AC7** → bar-by-bar render then `finish` equals `study_loop` bit for
  bit; `render_bar` past the end returns `false`; per-bar time measured in the
  render example (release) and reported in the PR.
- [ ] **AC8** → `gooz-ratio`: `Swing` positions (straight, 0.58, triplet) and
  rejections. `gooz-dsp`: low-pass passes DC and attenuates ≈ 20 dB a decade up;
  high-pass removes DC; `process` block-by-block equals one call;
  `process_looped` equals the steady state of many repeated periods;
  `mix_wrapped` folds a tail longer than the loop; `stage_loudness` hits the RMS
  target or the ceiling; each rejects its invalid input. `gooz-synth`:
  `render_hit` equals what `render_beat` places; empty at rate 0.
- [ ] **AC9** → every entry point (`study_loop`, `StudyLoop::new`,
  `StudyKnobs::for_energy`) rejects NaN, ±∞, −0.1 and 1.1 energy, 0 and 33
  bars, rates 0, 8 000 and 1 000 000.
- [ ] **AC10** → `cargo build --target wasm32-unknown-unknown -p gooz-ratio -p
  gooz-dsp -p gooz-synth`; a scratch `cdylib` (outside the workspace, two raw
  exports) measured raw and gzip; numbers in the PR.
- [ ] **AC11** → `cargo run --release -p gooz-synth --example study_loop --
  <dir>` writes `studyloop-{calma,media,energia}.wav`; the owner's verdict.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | The arrangement in `gooz-synth`; primitives in `gooz-ratio` / `gooz-dsp` / `gooz-synth` by concern | Akademos pins `gooz-ratio` + `gooz-synth` (R-0125 P6); no new dependency, INV-6 unchanged. |
| 2026-12-04 | Looped filtering by the closed-form periodic steady state | Exact for any cutoff and one extra pass; the spike's fixed priming was approximate. |
| 2026-12-04 | One computation for both forms: the one-call form is the per-bar form run to the end | AC7 by construction; one path to test. |

## Changelog

- 2026-12-04 — created as Draft, implemented on the same branch for review.
- 2026-12-05 — 18 dB/oct proposed (§5); brightness heard as energy above
  2 kHz (§6, AC5); measurements (§2.10).
