# R-0057 — Study loop: a seamless lofi bed with one «calma ↔ energía» control

- **Status:** Accepted — the owner, 2026-12-04, in the Akademos
  conversation: Akademos R-0125 P5, «en goozarap» (the arrangement lives here;
  Akademos only plays it)
- **Milestone:** none of M1–M10 — a request from another project (Akademos);
  listed in `ROADMAP.md` under «Requests from other projects»
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-04
- **Depends on:** R-0001 (ratios, Tenney height), R-0002 (Euclidean patterns,
  tempo), R-0007 (Karplus-Strong pluck), R-0009 (drum kit), R-0033 (sine sub)
- **Realized by:** SPEC-0057 (Draft)
- **Verified by:** acceptance tests derived from the ACs below, a `wasm32`
  build with a size measurement, and a listening run of three renders

## 1. Statement

goozarap must render **music to study with**: a soft, low-mid lofi bed that
loops **without a seam**, from one control, **energy** in `[0, 1]`
(«calma ↔ energía», the smooth↔tense idea applied to a whole arrangement), and
a **seed** that picks the variation («otra» in Akademos is a new seed).

- `study_loop(energy, seed, bars, sample_rate)` returns exactly `bars` 4/4 bars
  of mono `f32`, deterministic per seed, finite, at a background level with
  headroom.
- The same loop can be rendered **one bar at a time**, so a browser can render a
  bar per slice, yield to its event loop, and play once the loop is whole.
- Energy moves every musical parameter through one published mapping table
  (tempo, swing, tension of the ratios, rhythmic density, how many chord hits,
  melody and bass notes, and brightness).
- The pieces the arrangement is built from that goozarap lacks today become
  public, documented primitives of the crate they belong to: **swing**,
  **one drum hit on its own**, a **low-pass** and a **high-pass**, **mixing into
  a loop with wrap-around** (so tails fold back and a loop is seamless), and
  **loudness staging**.

## 2. Rationale

Akademos (R-0125, «Música para estudiar») plays an endless study bed generated
in the student's browser, from goozarap. Its spike (goozarap branch
`akademos-study-music` @ `98796ac`, `scratch/study-loop`) proved the pure
crates build for `wasm32-unknown-unknown` and that a bed can be made from
ratios, Euclidean lanes, the pluck, the kit and the sine sub — but it had to
write glue goozarap should own. The owner decided (R-0125 P5) that the
arrangement lives here, so music code stays in one repo, under goozarap's
spectral tests and listening run; Akademos keeps only the player and its rules.

## 3. Acceptance criteria

The «calma ↔ energía» mapping is R-0125 §6's table (spike values):

| energy | 0 · calma | 0.5 · media | 1 · energía |
|---|---|---|---|
| Tempo | 68 BPM | 77 BPM | 86 BPM |
| Swing (off-beat 16th, fraction of the 8th) | 0.58 | 0.565 | 0.55 |
| Tension: highest chord-tone Tenney height | 5.0 | 6.5 | 8.0 |
| Kick / hat onsets per bar, `E(k,16)` | 2 / 4 | 3 / 7 | 3 / 10 |
| Chord hits per bar · melody notes · bass notes | 1 · 0 · 1 | 1 · 1 · 2 | 2 · 3 · 3 |
| Brightness (master low-pass cutoff; slope: see the decision log) | 2.4 kHz | 3.3 kHz | 4.2 kHz |

- **AC1 — Exact length.** A loop is exactly
  `round(bars · 4 · 60 / bpm · sample_rate)` samples, `bpm` from the table.
- **AC2 — Seamless.** The jump from the loop's last sample to its first is
  smaller than the largest jump between two neighbouring samples inside it.
- **AC3 — Finite and bounded.** Every sample is finite; the peak is at most
  −3 dBFS; the level is a background one (RMS near −20 dBFS).
- **AC4 — Deterministic per seed.** The same `(energy, seed, bars,
  sample_rate)` renders bit-identical samples; another seed renders another
  loop.
- **AC5 — The mapping.** The table above is published as data and energy raises
  tempo, density, tension and brightness — in the parameters and in the sound
  (a higher energy gives a shorter loop for the same bars and a larger share
  of its energy above 2 kHz).
- **AC6 — Spectrum and evenness.** Energy above 5 kHz is at least 30 dB under
  the total; the RMS of every bar is within 2 dB of every other bar's.
- **AC7 — Incremental.** A per-bar form renders the same loop bar by bar,
  bit-identical to the one-call form; the cost of one bar is measured and
  reported against R-0125 §7's slice budget.
- **AC8 — Primitives.** Swing, a single drum hit, a low-pass and a high-pass
  (including a looped, seam-free mode), wrap-around mixing into a loop and
  loudness staging are public in the crate they belong to, each documents its
  contract, and each has a test of correct use and one of rejected use.
- **AC9 — Rejected input.** A non-finite or out-of-range energy, zero or too
  many bars, and an unusable sample rate are rejected with a typed error,
  documented on every entry point; nothing panics.
- **AC10 — In the browser.** The crates involved still build for
  `wasm32-unknown-unknown`; a bare `cdylib` exposing the loop is measured
  against R-0125 §7's budget (≤ 100 KB raw, ≤ 40 KB gzip).
- **AC11 — Listening run.** Three renders — calma (0), media (0.5), energía
  (1) — are heard by the owner, who gives the verdict.

## 4. Constraints & non-goals

- Pure: no I/O, no clock, no thread-local randomness (INV-2); dependencies stay
  inward (INV-6). No new external dependency.
- Mono, 4/4, `f32`. Rendering is offline (the browser slices it); nothing here
  runs on an audio callback.
- **Not in scope:** stereo width, crossfades between loops and the player
  (Akademos' side, R-0125 §7), other styles or a style table, the reverb/EQ
  chain of R-0034 (the filters here are the one-pole primitives that chain will
  build on), the Akademos pin (R-0125 P6).

## 5. Open questions

None blocking. The error contract (reject rather than clamp; bars ≤ 32; sample
rate in 16–192 kHz) is a design choice of SPEC-0057, flagged there for the
owner's review.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | **The arrangement lives in goozarap; Akademos plays it** | Owner, Akademos R-0125 P5: «en goozarap». Music code in one repo, under the spectral tests and the listening run. |
| 2026-12-04 | **The mapping is R-0125 §6's table** | The spike's values, accepted with R-0125 («acepto lo recomendado»). |
| 2026-12-04 | **Numbered R-0057** | R-0056 is taken by the flute branch. |
| 2026-12-05 | **The master low-pass is 18 dB/oct, not R-0125's 12** (proposed by Claude; decided by the owner on 2026-12-05: «18 dB/oct») | R-0125 §6's table and its «≥ 30 dB under above 5 kHz» cannot both hold: measured with a Welch/Hann spectrum, the spike itself leaves the energy above 5 kHz only 27 dB under the total at energía (22.05 kHz; 29.5 dB at 44.1 kHz), and so does this arrangement at 12 dB/oct. A third pole at the same cutoffs gives 32–34 dB. Alternative: keep 12 dB/oct and soften the noise-excited voices (pluck excitation, snare, hat). |

## Changelog

- 2026-12-04 — created as Accepted, on the owner's decision in Akademos R-0125 P5.
- 2026-12-05 — AC5's audible brightness is the share of energy above 2 kHz (the
  sub-bass dominates the spectral centroid); 18 dB/oct proposed (decision log).
- 2026-12-05 — the owner decided 18 dB/oct.
