# SPEC-0044 — Binaural beats

- **Status:** Accepted — owner-reviewed 2026-12-03
- **Realizes:** R-0044
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-03
- **Depends on:** SPEC-0001 (`Ratio::to_hz`), SPEC-0012 (the existing WAV export it sits beside)
- **Module(s):** new crate `crates/gooz-spectral` (`binaural.rs`, `error.rs`);
  `crates/gooz-session` (new `wav.rs`); example `crates/gooz-spectral/examples/binaural.rs`

## 1. Motivation

Realize R-0044: render a binaural beat (left `f`, right `f + Δ(t)`) of up
to 60 minutes to a stereo WAV, with a ratio-native carrier, a linear Δ
glide, fades, a safe level, and a command-line example. It is the first
code in `gooz-spectral` (ADR-001) and the first stereo output.

## 2. Design

### The signal, stated as math

For frame `n` of `N` at sample rate `sr`, with `t = n / sr`:

```
Δ(n)  = Δ₁ + (Δ₂ − Δ₁) · n / (N − 1)          (Δ₁ = Δ₂ for a fixed beat)
φ_L   ← φ_L + f / sr            (mod 1)        phase in cycles, f64
φ_R   ← φ_R + (f + Δ(n)) / sr   (mod 1)
g(n)  = fade envelope (below)
L[n]  = A · g(n) · sin(2π φ_L)
R[n]  = A · g(n) · sin(2π φ_R)
```

Both phases start at 0. `A` is the linear level (default `10^(−12/20)`
≈ 0.251).

**Why phase accumulators, not `sin(2π f t)`.** With a glide the right
ear's frequency changes every sample; `sin(2π (f + Δ(t)) t)` would make
the *instantaneous* frequency `f + Δ(t) + Δ'(t)·t`, wrong and growing
with time. Accumulating `f/sr` per sample integrates the frequency, so
phase is continuous by construction (R7, **AC5**). Phase is wrapped to
`[0, 1)` cycles in `f64`, so precision does not decay over 172 million
frames (60 min at 48 kHz).

**Fade envelope.** Raised-cosine (half-Hann) in and out, `T` seconds
each:

```
g(n) = sin²(π/2 · min(1, n / (T·sr), (N−1−n) / (T·sr)))
```

`g(0) = g(N−1) = 0` exactly, so the first and last samples are 0
(**AC5**), and its slope is zero at both ends of each fade, so the
level change itself never clicks. Prior art: Hann window (Blackman &
Tukey, 1958).

**Level and bounds.** Each channel is one sine scaled by `A · g ≤ A ≤ 1`,
so `|x| ≤ 1` holds by construction; no limiter, no clamping (**AC6**,
INV-4).

**Aliasing.** `f + max(Δ₁, Δ₂)` must be `< sr/2`, checked at
construction (INV-5). With the accepted ranges this only fails at
sample rates ≤ 2080 Hz, but the check stays: the rule is structural,
not incidental.

### Streaming, not one big buffer

60 minutes of stereo f32 at 48 kHz is ~1.4 GB. The renderer is
therefore a **block generator with constant memory**: the caller passes
two slices and gets them filled; nothing allocates after construction.

```rust
pub struct Binaural { /* params, N, n, φ_L, φ_R */ }

impl Binaural {
    /// Validates and builds. Errors per AC8.
    pub fn new(params: &BinauralParams, sample_rate: u32) -> Result<Binaural, SpectralError>;
    /// Total frames: `round(duration_secs · sample_rate)`.
    pub fn total_frames(&self) -> u64;
    /// Fills the next `min(left.len(), right.len(), remaining)` frames;
    /// returns how many were written, 0 when the render is complete.
    pub fn fill(&mut self, left: &mut [f32], right: &mut [f32]) -> usize;
}
```

`fill` never panics: mismatched slice lengths write the shorter length
(documented), and an exhausted renderer returns 0.

### Parameters

```rust
pub enum Carrier {
    Hz(f64),
    Ratio { ratio: Ratio, root_hz: f64 },   // resolved with Ratio::to_hz (AC4)
}

pub enum Beat {
    Fixed(f64),
    Glide { from: f64, to: f64 },           // linear over the whole render
}

pub struct BinauralParams {
    pub carrier: Carrier,
    pub beat: Beat,
    pub duration_secs: f64,
    pub fade_secs: f64,   // default DEFAULT_FADE_SECS = 5.0
    pub level: f32,       // default DEFAULT_LEVEL = 10^(-12/20)
}

impl BinauralParams {
    /// Carrier, beat and duration with the default fade and level.
    pub fn new(carrier: Carrier, beat: Beat, duration_secs: f64) -> BinauralParams;
}
```

### Validation (AC8)

`Binaural::new` checks, in this order, and returns the first failure:

| Check | Error |
|-------|-------|
| `sample_rate == 0` or `> 192_000` | `InvalidSampleRate` |
| any `f64`/`f32` parameter non-finite | `NonFinite(Param)` |
| `Ratio::to_hz` fails (non-positive `root_hz`) | `Ratio(RatioError)` |
| resolved carrier outside `[20, 1000]` Hz | `CarrierOutOfRange(hz)` |
| any of Δ, `from`, `to` outside `[0.5, 40]` Hz | `BeatOutOfRange(hz)` |
| `f + max Δ ≥ sr / 2` | `AboveNyquist(hz)` |
| `duration_secs` not in `(0, 3600]` | `DurationOutOfRange(secs)` |
| `fade_secs < 0.01` or `> duration_secs / 2` | `FadeOutOfRange(secs)` |
| `level` not in `(0, 1]` | `LevelOutOfRange(level)` |

The 192 kHz cap mirrors `gooz-dsp`'s `MAX_SANE_SAMPLE_RATE` (SPEC-0038
decision log): a duration cap is not a frame cap while the caller picks
the rate. Ranges are named constants (`MIN_CARRIER_HZ`, `MAX_BEAT_HZ`,
…), not literals.

### Writing the WAV (outside the pure crate)

`gooz-spectral` stays pure (no I/O, depends only on `gooz-ratio`). The
writer goes in `gooz-session`, which already owns `hound` and WAV
export, as a new module that knows nothing about binaural beats:

```rust
/// Writes a stereo WAV by pulling blocks from `fill` until it returns 0.
/// Channel 0 is `left`, channel 1 is `right` (AC3). Writes to
/// `<path>.partial` and renames on success (AC9).
pub fn write_stereo_wav<F>(path: &Path, sample_rate: u32, fill: F) -> Result<u64, SessionError>
where
    F: FnMut(&mut [f32], &mut [f32]) -> usize;
```

- **24-bit PCM** (`bits_per_sample: 24`), blocks of 4096 frames;
  constant memory. The existing mono export keeps its 16-bit format.
- **L/R order lives in one place**: the interleave loop writes
  `left[i]` then `right[i]`. AC3's test reads the file back and checks
  which channel carries `f`.
- **Atomic write**: write `<path>.partial`, `rename` on success, remove
  the partial on any error. An invalid directory fails at create time
  with nothing written. Prior art: the write-then-rename idiom (POSIX
  `rename(2)` atomicity).
- The f32 → PCM conversion is shared with the existing mono
  `write_wav` (moved into `wav.rs`), not duplicated.

### The CLI example

`cargo run -p gooz-spectral --example binaural -- [flags]`:

```
--carrier <hz>              carrier in Hz          (or --ratio 3/2 --root 220)
--beat <hz> | <from>:<to>   fixed beat or glide, e.g. 6 or 10:4
--minutes <m>               duration
--fade <s>                  optional, default 5
--level-db <dB>             optional, default -12
--out <file.wav>
```

Hand-parsed from `std::env::args` (no CLI-parsing dependency for six
flags). Before rendering it prints:

> Binaural beats need headphones: each ear must hear only its own tone.

Errors print the typed error's message and exit with status 1; no panic.
It depends on `gooz-session` as a **dev-dependency** only. INV-6 is
tightened in the same PR to speak of *normal* dependencies, so this
dev-only edge is explicitly allowed.

## 3. Code outline

```rust
// crates/gooz-spectral/src/binaural.rs
impl Binaural {
    pub fn fill(&mut self, left: &mut [f32], right: &mut [f32]) -> usize {
        let frames = left.len().min(right.len()).min(self.remaining());
        for (l, r) in left.iter_mut().zip(right.iter_mut()).take(frames) {
            let g = self.envelope(self.n);
            let delta = self.beat_at(self.n);
            *l = (self.level * g * (TAU * self.phase_l).sin()) as f32;
            *r = (self.level * g * (TAU * self.phase_r).sin()) as f32;
            self.phase_l = wrap(self.phase_l + self.carrier / self.sr);
            self.phase_r = wrap(self.phase_r + (self.carrier + delta) / self.sr);
            self.n += 1;
        }
        frames
    }
}

/// Wraps a phase in cycles back into [0, 1).
fn wrap(phase: f64) -> f64 { phase - phase.floor() }
```

## 4. Non-goals

- Live playback, the studio panel, a stereo `Mixdown` (later requirement).
- Isochronic tones, noise beds, several layers, non-linear glides.
- Real-time safety: offline only, never called from the audio callback.
- Dither: with 24-bit output the quantization error is far below
  audibility, even in fade tails (see the decision log).

## 5. Open questions

None — the two raised in the first draft (WAV bit depth, CLI location) were
settled by the owner on 2026-12-03; see the decision log.

## 6. Acceptance criteria mapping

Measurement helper (tests only): Hann-windowed FFT over a 1 s window
with Gaussian (log-parabolic) peak interpolation, using `rustfft` as a
dev-dependency — already in the lockfile via `gooz-dsp`, so no new
crate. Measured accuracy for a pure tone is well under 0.01 Hz.

- **AC1** → `f = 200, Δ = 6`: left peak 200 Hz, right 206 Hz, each
  within **0.05 Hz**, in a window on the full-level plateau.
- **AC2** → fixed: right − left = Δ within 0.05 Hz. Glide `10 → 4` over
  60 s with a 0.5 s fade (so the end windows are not inside a long fade):
  the window centred at `t` measures `Δ(t)` within **0.1 Hz** at
  start and end, and ten consecutive windows decrease monotonically
  (each ≤ the previous + 0.02 Hz).
- **AC3** → `write_stereo_wav` to a temp dir, read back with `hound`:
  channel 0 peaks at `f`, channel 1 at `f + Δ`.
- **AC4** → `Carrier::Ratio { 3:2, 220 }` and `Carrier::Hz(330.0)`
  render bit-identical samples.
- **AC5** → first and last sample of each channel are exactly 0, and
  every `|x[n+1] − x[n]| ≤ A·(2π·f_max/sr + π/(2·T·sr))·(1 + 1e-6)`
  (the largest step of a sine at `f_max` plus the envelope's steepest
  slope). A phase jump breaks this bound.
- **AC6** → every sample finite; plateau peak in `[0.99·A, A]`; global
  `|x| ≤ 1.0`. Also at `level = 1.0`.
- **AC7** → two renders of the same params are bit-identical; at
  44.1 kHz and 48 kHz, AC1's frequencies hold and
  `total_frames == round(d·sr)`.
- **AC8** → one test per row of the validation table, plus fade `0`,
  negative fade, NaN in every field, and a glide endpoint out of range.
- **AC9** → write to a path in a non-existent directory and to a
  read-only directory: typed `SessionError`, no file at `path`, no
  `.partial` left behind.
- **AC10** → doc comments carry the formulas above; the example builds
  under `cargo test`; four gates green; listening run: render
  `--carrier 200 --beat 10:4 --minutes 2`, listen on headphones for a
  smooth beat that slows, no clicks at start, end or anywhere between.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-03 | Phase accumulators in `f64` cycles, wrapped to `[0, 1)` | Integrates frequency, so a glide is phase-continuous by construction; `sin(2π f(t) t)` would produce the wrong instantaneous frequency. Wrapping keeps precision constant over 172 M frames. |
| 2026-12-03 | Block generator (`fill`) with constant memory, no whole-buffer API | 60 min stereo f32 is ~1.4 GB. One API serves the writer, the tests (which collect blocks) and a future live path. |
| 2026-12-03 | Raised-cosine fades with a 10 ms minimum | Zero value and zero slope at both ends; a fade of 0 would leave a non-zero last sample, which AC5 forbids. |
| 2026-12-03 | No limiter or clamping | One sine per channel at `A·g ≤ 1` cannot exceed full scale; clamping would hide a bug instead of preventing one. |
| 2026-12-03 | WAV writer in `gooz-session`, generic over a fill closure | Keeps `gooz-spectral` pure; the writer is reusable by M10 scenes without depending on binaural code. |
| 2026-12-03 | Write-then-rename for the output file | A crash or a full disk never leaves a truncated file under the requested name (AC9). |
| 2026-12-03 | **24-bit PCM** for the stereo WAV (owner) | Fade tails and long quiet passages sit near silence, where 16-bit truncation is closest to audible; 24-bit needs no dither and every player reads it. Cost accepted: ~1.0 GB per hour at 48 kHz stereo (16-bit: ~0.7 GB). |
| 2026-12-03 | **CLI is an example in `gooz-spectral`** with `gooz-session` as a dev-dependency (owner) | No new crate for one command. A dedicated `apps/gooz-cli` is reconsidered when M10 scenes need their own render commands. |
| 2026-12-03 | Sample-rate cap of 192 kHz | Same reasoning as SPEC-0038: a duration cap only bounds work when the rate is bounded too. |

## Changelog

- 2026-12-03 — created; two open questions for the owner, then cross-review.
- 2026-12-03 — owner settled both questions (24-bit, CLI as example).
- 2026-12-03 — accepted after owner review (no cross-review agent; owner reviewed directly).
