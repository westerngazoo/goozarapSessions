# SPEC-0054 — Physical-model instruments: bowed string and clarinet

- **Status:** Accepted — owner took R-0054's recommendations on 2026-12-04
- **Realizes:** R-0054
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-04
- **Depends on:** SPEC-0001 (`Ratio::to_hz`), SPEC-0044 (`write_stereo_wav`, used by the example)
- **Module(s):** new crate `crates/gooz-physical` (`error.rs`, `phrase.rs`, `delay.rs`,
  `filters.rs`, `body.rs`, `bowed.rs`, `clarinet.rs`, `voice.rs`, `output.rs`);
  example `crates/gooz-physical/examples/physical.rs`

## 1. Motivation

Realize R-0054: two instruments whose timbre emerges from a simulation of
their mechanism — a bowed string (violin, cello, contrabass) and a
clarinet — playing a legato phrase with glides and vibrato, in tune to
±3 cents, deterministic, bounded and allocation-free after construction
([ADR-004](../docs/adr/ADR-004-physical-modelling.md)).

## 2. Design

Both instruments are **digital waveguides** (Smith 1986, 1992): travelling
waves in delay lines, a lossy reflection at one end, and a **nonlinear
exciter** that injects energy where the player touches the instrument.
The exciter is what makes them self-sustained oscillators (McIntyre,
Schumacher & Woodhouse 1983): the bow or the reed only supplies steady
effort, and the pitch and the waveform come out of the loop.

Notation: `sr` sample rate; `f` the requested pitch; `P = sr / f` the
period in samples; `n` the sample index.

### Fractional delay line (`delay.rs`)

A circular buffer read at a fractional position with **third-order
Lagrange interpolation** (Laakso, Välimäki, Karjalainen & Laine, "Splitting
the unit delay", 1996). For delay `D = ⌊D⌋ + μ`, with taps
`x₀ … x₃ = x[n − ⌊D⌋ + 1 … n − ⌊D⌋ − 2]`:

```text
h₀ = −μ(μ−1)(μ−2)/6   h₁ = (μ+1)(μ−1)(μ−2)/2
h₂ = −(μ+1)μ(μ−2)/2   h₃ = (μ+1)μ(μ−1)/6
y  = Σ hₖ xₖ
```

Lagrange is maximally flat at DC, so its phase delay at musical pitches is
`D` to well under a cent, and it stays smooth while `D` changes (glides,
vibrato) — unlike an allpass interpolator, which rings when retuned.
The buffer is sized at construction for the longest delay the preset can
ask for at this sample rate (lowest pitch, vibrato and glide included),
rounded up to a power of two so the wrap is a mask. No allocation after.

### Loss filter and tuning compensation (`filters.rs`)

Each loop has a one-pole low-pass loss filter, the frequency-dependent
damping of a real string or bore:

```text
H(z) = g · (1 − a) / (1 − a z⁻¹)          0 < a < 1, g < 1 (loop gain)
```

Its **phase delay** at `ω = 2π f / sr` adds to the loop length and would
flatten the pitch if ignored (R-0054 AC1):

```text
τ_H(ω) = atan2(a·sin ω, 1 − a·cos ω) / ω      samples
```

The delay lines are set to the period **minus** `τ_H` (and minus the
exciter's zero-delay junction), so the loop's total phase delay at `f` is
exactly `P` (bowed) or `P/2` per traversal (clarinet). `τ_H` is recomputed
whenever the target pitch changes; it is a few scalar operations.

### The bowed string (`bowed.rs`)

The bow divides the string into a **bridge side** of length `β·L` and a
**nut side** of length `(1−β)·L`, with `L = P − τ_H(f)` and `β` the bow
position as a fraction of the string from the bridge (default `0.127`, a
little under 1/8). Per sample (after Smith 1986; cross-checked with STK
`Bowed`, Cook & Scavone):

```text
v_bow     = bow velocity   (from dynamics and the note envelope)
F         = bow force       (from dynamics), friction slope s = 5 − 4F
r_bridge  = −H( bridge.out )          reflection at the bridge, lossy, inverted
r_nut     = −nut.out                  reflection at the nut (finger), inverted
v_string  = r_bridge + r_nut          string velocity under the bow
Δv        = v_bow − v_string
v_new     = Δv · R(Δv),   R(x) = min(1, (|s·x + 0.001| + 0.75)^−4)
nut.in    ← r_bridge + v_new
bridge.in ← r_nut + v_new
y_string  = bridge.out                the wave arriving at the bridge ≈ bridge force
```

`R` is the **hyperbolic friction curve**: small `Δv` (the bow and string
moving together) gives full reflection — **stick**; large `Δv` gives
little — **slip**. Alternating stick and slip each period is Helmholtz
motion, whose bridge force is close to a sawtooth: harmonics `≈ 1/n`
(R-0054 AC3). Too little force or velocity and the motion collapses; zero
velocity is silence (AC5).

**Body** (`body.rs`): the bridge force drives a **modal filter bank** — a
direct path plus six two-pole resonators in parallel, each
`H_k(z) = b_k (1 − z⁻²) / (1 − 2 r_k cos θ_k z⁻¹ + r_k² z⁻²)` with
`θ_k = 2π f_k / sr` and `r_k = exp(−π f_k / (Q_k sr))`. Violin modes
(after Jansson 2002; Bissinger 2008):

| Mode | `f_k` (Hz) | `Q_k` | gain |
|------|-----------|-------|------|
| A0 (air) | 275 | 12 | 1.0 |
| B1− (corpus) | 460 | 18 | 0.9 |
| B1+ (corpus) | 540 | 18 | 0.9 |
| C (corpus) | 700 | 8 | 0.4 |
| bridge hill | 2500 | 2 | 0.6 |
| upper | 3500 | 2.5 | 0.3 |

Cello and contrabass scale the frequencies by `0.42` and `0.27` (body size)
and keep the shape. `BowedParams::body = false` bypasses the bank so tests
can examine the string alone.

| Preset | Range | Loss `a`, `g` |
|--------|-------|---------------|
| Violin | 196 Hz (G3) – 3136 Hz (G7) | 0.20, 0.995 |
| Cello | 65.4 Hz (C2) – 1046.5 Hz (C6) | 0.25, 0.996 |
| Contrabass | 41.2 Hz (E1) – 392 Hz (G4) | 0.30, 0.997 |

### The clarinet (`clarinet.rs`)

A cylindrical bore closed at the reed and open at the bell: one delay line
of length `L = P/2 − τ_H(f)`; the open bell reflects with inversion, so a
wave needs two traversals to come back with its original sign, the period
is `2L` and **only odd harmonics** are reinforced (R-0054 AC4). Per sample
(after Smith 1986; cross-checked with STK `Clarinet`):

```text
p_mouth = breath pressure (from dynamics and the note envelope) · (1 + ν·noise[n])
p_bell  = −H( bore.out )              reflection at the bell, lossy, inverted
Δp      = p_bell − p_mouth
bore.in ← p_mouth + Δp · R(Δp),   R(x) = clamp(0.7 − 0.3·x, −1, 1)
y       = bore.out − bore.out[n−1]    radiation from the bell ≈ a differentiator
```

`R` is the **reed table**: the reed closes as the pressure difference
grows. Below a threshold mouth pressure the loop gain is under 1 and the
note dies away — the clarinet "does not speak" (AC5). `noise` is a
deterministic xorshift (seeded per note) and `ν = 0.2` adds breath.
Range: 146.8 Hz (D3, sounding) – 1568 Hz (G6). Loss `a = 0.5`, `g = 0.95`.

### Phrase, dynamics and glides (`phrase.rs`)

```rust
pub enum Pitch { Hz(f64), Ratio { ratio: Ratio, root_hz: f64 } }
pub struct Note { pub pitch: Pitch, pub start_secs: f64, pub duration_secs: f64,
                  pub dynamics: f64, pub glide_secs: f64 }
pub struct Vibrato { pub rate_hz: f64, pub depth_cents: f64, pub onset_secs: f64 }
```

The phrase is validated once (§Validation) and becomes a sorted list of
segments. Controls are **targets followed per sample**, never stepped:

- **Effort.** Dynamics `d ∈ [0, 1]` maps linearly onto the preset's
  range: bow velocity `v ∈ [0.03, 0.16]` and force `F ∈ [0.40, 1.00]`;
  breath pressure `p ∈ [0.62, 0.85]` (amended after the first Green run,
  see §Amendments). Higher effort pushes more energy
  into the upper partials, so loud is brighter (AC6). Attack ramps take
  `0.02 + 0.08·(1 − d)` s (soft notes speak slower), release `0.10` s.
- **Legato.** If a note starts within 1 ms of the previous note's end the
  effort never drops to zero: the string or air column keeps vibrating
  and only its length changes.
- **Pitch changes.** The delay length follows the target **in log
  frequency** (exponential in `L`), over `glide_secs`, or over a 10 ms
  finger change when `glide_secs = 0` — a step change of `D` would jump
  the read position and click (AC7).
- **Vibrato** multiplies the target frequency by
  `2^(depth·sin(2π·rate·t)·w(t)/1200)`, with `w` ramping 0 → 1 over
  `onset_secs` from the note start. Defaults: violin family 5.5 Hz,
  ±15 cents, 0.25 s; clarinet 5.0 Hz, ±6 cents, 0.4 s (classical
  clarinettists use little). Depth 0 disables it (the AC1 tests).

Instrument parameters (`BowedParams`, `ClarinetParams`) carry the preset,
bow position, effort ranges, vibrato, noise and the body switch, each with
a constructor that fills the defaults above. Advanced fields exist so the
threshold tests (AC5) can push effort below what dynamics would reach.

### Output stage (`output.rs`)

The instrument's output is scaled by a per-preset gain chosen so a
`d = 1` note peaks near 0.5, then a **soft clip** that is the identity
below 0.8 and approaches but never reaches 1.0:

```text
soft(x) = x                                       |x| ≤ 0.8
        = sign(x)·(0.8 + 0.199·tanh((|x| − 0.8)/0.199))   otherwise
```

The ceiling is 0.999, not 1: in `f64`, `tanh` of a large argument is
exactly 1.0, which the first Red run caught. So `|y| < 1` is guaranteed by construction (AC8, INV-4) while normal
playing never touches the curve. A non-finite internal value (which the
validation and loss `g < 1` should make impossible) is a bug: `fill`
writes 0 for that sample, stops the voice, and the condition is covered by
a `debug_assert!` with an INV-4 comment.

### Validation (AC9)

`BowedString::new` and `Clarinet::new` check, in this order, and return
the first failure as a `PhysicalError`:

| Check | Error |
|-------|-------|
| `sample_rate == 0` or `> 192 000` | `InvalidSampleRate(u32)` |
| empty phrase | `EmptyPhrase` |
| any NaN/∞ in a note or in the params | `NonFinite { note: Option<usize>, field: Field }` |
| a ratio pitch that cannot resolve | `Ratio(RatioError)` |
| pitch outside the preset's range (vibrato excluded) | `PitchOutOfRange { note, hz, lo, hi }` |
| `start_secs < 0` or `duration_secs ≤ 0` | `BadTiming { note }` |
| notes overlap (sorted by start) | `Overlap { note }` |
| phrase end `> 3600` s | `TooLong(f64)` |
| `dynamics ∉ [0, 1]` | `DynamicsOutOfRange { note, value }` |
| `glide_secs < 0` or `> duration_secs` | `GlideTooLong { note }` |
| a params field out of its documented range | `ParamOutOfRange(Field)` |

Nothing is clamped silently.

### The voice trait (`voice.rs`)

```rust
/// A mono offline instrument voice that renders a validated phrase.
pub trait Voice {
    /// Fills `out` with the next frames; returns how many were written, 0 when done.
    fn fill(&mut self, out: &mut [f32]) -> usize;
    /// Total frames of the phrase: round(end_secs · sample_rate) plus the release tail.
    fn total_frames(&self) -> u64;
}
```

Two implementations from the start (`BowedString`, `Clarinet`), and the
example renders either through it — so the trait pays for itself.

### The example (`examples/physical.rs`)

```text
cargo run -p gooz-physical --example physical -- --instrument violin --out violin.wav
cargo run -p gooz-physical --example physical -- --instrument clarinet --out clarinet.wav
```

Renders the trench's blues motif on the 7-limit scale over a 220 Hz root
(`1:1 7:6 4:3 7:5→3:2 (glide) 7:4 3:2 4:3 1:1`, about 12 s, legato, one
`7:5 → 3:2` bend), mono duplicated to both channels through
`gooz_session::write_stereo_wav` (dev-dependency, as in SPEC-0044).
`--instrument` takes `violin | cello | contrabass | clarinet`; cello and
contrabass play the motif one and two octaves down.

### Amendments from the first Green run (2026-12-04)

Measured with the acceptance tests and a calibration sweep; each change
keeps the physics and fixes a number or a filter the first draft guessed.

1. **Bowed loss is linear-phase, not one-pole.** With STK's one-pole
   (`a = 0.75 − 0.2·22050/sr`) the violin ran sharp: +1.3 cents at 196 Hz,
   +4.5 at 880 Hz, +14.2 at 1318.5 Hz. A dispersive loss lets the upper
   partials circulate faster, and the self-sustained oscillation, which
   locks every partial to one period, follows them. Lowering `a` shrank
   the error (`a = 0.05`: within ±1.4 cents), which confirmed the cause.
   The string now uses a symmetric three-tap FIR
   `H(z) = g (b + (1 − 2b) z⁻¹ + b z⁻²)`, `g = 0.95`, whose delay is exactly
   one sample at every frequency: measured within ±2 cents from G3 to G7.
2. **Corner rounding follows bow force.** The FIR spread is
   `b = 0.25 − 0.20·F` (Cremer 1984; Woodhouse 1993): a heavier bow
   re-sharpens the Helmholtz corner. Linear phase keeps tuning exact.
3. **Rosin noise.** Ideal Helmholtz motion has the same spectrum at every
   amplitude, and the first run measured the violin *darker* when louder.
   Bow–string friction is noisy (Serafin 2004): the friction coefficient
   now jitters by `±0.3·F²` (deterministic xorshift). Measured centroid,
   `d = 0.2 → 1.0`: 2627 → 3336 Hz (+27 %), Helmholtz motion at every
   dynamic (partials −6, −9, −12 dB: a sawtooth).
4. **Bow ranges.** A scan of velocity × force at `β = 0.127` shows
   Helmholtz motion needs more force as velocity rises (Schelleng); the
   default top velocity moved from 0.20 to 0.16 and force to 0.40–1.00,
   which keeps every dynamic inside the Helmholtz region. Bow positions
   0.09–0.127 give clean Helmholtz motion; above ≈ 0.14 the model leaves
   it (multiple slip), so the default stays at 0.127.
5. **Clarinet loss stays one-pole** (`a = 0.5`, `g = 0.95`, phase-delay
   compensated): measured within ±1.8 cents across D3–G6. Its near-square
   oscillation tolerates the dispersion that detuned the string, and the
   frequency-dependent loss is what makes the odd partials fall off
   (A₃ ≈ −8 dB, A₅ ≈ −12 dB re A₁, even partials 40–60 dB down).
6. **Clarinet radiation and noise.** The pure differentiator made the
   tone and the breath noise far too bright (centroid ≈ 5 kHz, and soft
   brighter than loud). Radiation is now `x − 0.9·x[n−1]` followed by a DC
   blocker (pole 0.995); breath noise is 0.02 of the pressure, one-pole
   low-passed (≈ 1.5 kHz). Higher noise kicked the bore into its third
   mode (a squeak) at some dynamics.
7. **Clarinet pressure.** With this reed table the threshold is
   ≈ 0.59 and the reed chokes shut around 1.1 (silence, as on the real
   instrument); the default range is 0.62–0.85. Measured centroid,
   `d = 0.2 → 1.0`: +16 % to +20 % from D3 to G5.
8. **Output gains** (dynamics-1 peaks near 0.5): violin 0.6, cello 0.74,
   contrabass 0.8, clarinet 3.3.

Measured performance: 54 s of violin render in 0.18 s in release
(≈ 300× real time; AC10 asks for 10×).

## 3. Code outline

```rust
// crates/gooz-physical/src/bowed.rs (the per-sample loop)
fn tick(&mut self) -> f64 {
    let (len, v_bow, force) = self.controls.next();           // targets followed per sample
    self.nut.set_delay((1.0 - self.beta) * len);
    self.bridge.set_delay(self.beta * len);
    let r_bridge = -self.loss.process(self.bridge.out());
    let r_nut = -self.nut.out();
    let dv = v_bow - (r_bridge + r_nut);
    let v_new = dv * friction(dv, 5.0 - 4.0 * force);
    self.nut.push(r_bridge + v_new);
    self.bridge.push(r_nut + v_new);
    let y = self.bridge.out();
    if self.body_on { self.body.process(y) } else { y }
}

fn friction(dv: f64, slope: f64) -> f64 {
    (((dv * slope + 0.001).abs() + 0.75).powi(-4)).min(1.0)
}
```

## 4. Non-goals

- Flute, harp/guitar, brass, timpani, piano (their own requirements).
- Polyphony, double stops, col legno, pizzicato, harmonics.
- The WASM/AudioWorklet bridge to the browser demo.
- Raw physical control curves from outside (per-sample bow force/velocity).
- Measured body impulse responses; rooms and placement (R-0048, R-0052).

## 5. Open questions

None. R-0054's four questions were settled at their recommendations on
2026-12-04.

## 6. Acceptance criteria mapping

Measurement helpers (tests only): the Hann-windowed FFT with Gaussian peak
interpolation from SPEC-0044's tests (`rustfft`, already a dev-dependency
in the workspace), a harmonic-amplitude reader (peak magnitude within
±3 % of `k·f`), and a spectral centroid. A counting `#[global_allocator]`
in one test binary checks allocations.

- **AC1** → each preset at its lowest, highest and two middle pitches,
  clarinet likewise; 2 s note, vibrato depth 0, `d = 0.6`; window
  0.6–1.6 s: fundamental within **±3 cents**.
- **AC2** → `Pitch::Ratio { 3:2, 220 }` vs `Pitch::Hz(330.0)` bit-identical;
  two notes `1:1` and `7:4` over 220 Hz: measured ratio `1.75` within
  ±3 cents.
- **AC3** → violin, 440 Hz, `d = 0.6`, body off: partials 1–8 each above
  −40 dB re the fundamental; the least-squares slope of `log A_k` against
  `log k` lies in **[−1.6, −0.5]** (`1/n` is −1).
- **AC4** → clarinet, 196 Hz, `d = 0.6`: `A₂` at least **10 dB** below
  `(A₁ + A₃)/2` and `A₄` at least **6 dB** below `(A₃ + A₅)/2` (in dB).
- **AC5** → clarinet with pressure range `(0.2, 0.2)`: the RMS of the
  last 0.5 s of a 2 s note is below −80 dBFS; with the default range it is
  above −30 dBFS. Bowed with velocity range `(0, 0)`: all samples 0.
- **AC6** → same pitch at `d = 0.2` and `d = 1.0`: centroid at `d = 1.0`
  at least **10 %** higher, for violin and clarinet.
- **AC7** → legato `1:1 → 7:6` with `glide_secs = 0` and `7:5 → 3:2`
  with a 0.3 s glide: across the change no `|y[n+1] − y[n]|` exceeds
  **1.5×** the largest step inside the sustained half-second before it;
  the glide's pitch, measured in 50 ms windows, moves monotonically
  (tolerance 1 cent).
- **AC8** → every sample finite and `|y| < 1` for all four instruments at
  `d = 1`; a 10-minute phrase (the motif repeated): RMS of the last
  minute ≤ **1.25×** the first minute's; two renders bit-identical;
  44.1/48/96 kHz: AC1 holds and `total_frames` matches.
- **AC9** → one test per row of the validation table, plus NaN in each
  field and a ratio that fails to resolve.
- **AC10** → `#[ignore]` bench: 60 s of violin renders in under 6 s
  (≥ 10× real time) in release; the counting-allocator test asserts zero
  allocations across `fill` calls after construction.
- **AC11** → the example builds under `cargo test`; doc comments carry
  the equations and citations above; four gates green; listening run:
  violin and clarinet renders of the motif, A/B against the demo's
  oscillator violin, owner's verdict recorded in the PR.

Tolerances in AC3–AC6 are starting values. If the first Green run shows
the physics is right but a bound is mis-set, the change is a spec
amendment in the same PR with the measured numbers, never a quiet edit to
a test.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | Digital waveguides with nonlinear exciters (bow friction curve, reed table) | The standard, well-studied formulation (McIntyre et al. 1983; Smith 1986); cheap enough for live use later. |
| 2026-12-04 | Third-order Lagrange fractional delay | Flat phase delay at musical pitches and smooth under retuning; allpass interpolation rings on glides. |
| 2026-12-04 | Tuning compensation by the loss filter's phase delay | Without it every note is flat by a pitch-dependent amount; AC1 demands ±3 cents. |
| 2026-12-04 | Modal body bank of six resonators + direct path | Computed, cheap, licence-free; enough to judge fidelity in the A/B run (R-0054 §5.3). |
| 2026-12-04 | Pitch moves in log frequency over the glide, or 10 ms without one | Musical glides are even in cents; an instantaneous delay jump clicks. |
| 2026-12-04 | Soft clip above 0.8 instead of a hard clamp | Guarantees `|y| < 1` without a corner; normal playing stays below it. |
| 2026-12-04 | **Amendment:** linear-phase three-tap loss for the bowed string, with force-dependent spread | The one-pole loss detuned the bowed string by up to +14 cents (dispersion); measured, see §Amendments 1–2. |
| 2026-12-04 | **Amendment:** rosin noise `±0.3·F²` in the friction | Without it the violin got darker when louder; with it +27 % centroid and Helmholtz motion intact (§Amendments 3). |
| 2026-12-04 | **Amendment:** bow velocity 0.03–0.16, force 0.40–1.00; clarinet pressure 0.62–0.85, noise 0.02 low-passed, radiation `x − 0.9x₁` + DC blocker | Measured regime maps and centroids (§Amendments 4–7). |

## Changelog

- 2026-12-04 — created as Draft.
- 2026-12-04 — accepted with R-0054.
- 2026-12-04 — amended after the first Green run (§Amendments); every acceptance test green.
- 2026-12-04 — AC11 signed off: owner's A/B verdict on the violin, cello, contrabass and clarinet renders is "Mejor" (better than the oscillator violin).
