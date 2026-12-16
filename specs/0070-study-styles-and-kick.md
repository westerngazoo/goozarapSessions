# SPEC-0070 — Styles and a kick level for the study loop

- **Status:** In progress (engine done; the owner's ear pending)
- **Realizes:** R-0070
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-16
- **Depends on:** SPEC-0057
- **Module(s):** `crates/gooz-synth/src/study/` (`style.rs` new, `mod.rs`, `knobs.rs`)

## 1. Motivation

See R-0070. The loop's machinery (Euclidean lanes, the pluck, the one-shot
kit, the sub bass, looped filters, staging) already supports other patterns;
what is lofi is the table of knobs and the arrangement.

## 2. Design

- **`StudyStyle`** (`Lofi`, `MinimalTechno`, `CumbiaChill`) and **`KickLevel`**
  (`Off`, `Soft`, `Normal`), plain `enum`s with `#[non_exhaustive]`.
- **`study_loop_styled(style, energy, kick, seed, bars, rate)`** validates as
  `study_loop` does and returns the same kind of loop. `study_loop(...)` calls
  it with `Lofi` and `Normal`, so its output cannot change (AC1).
- **A style is a small data table**, not new control flow: tempo range, drum
  lanes as Euclidean `E(k,16)` with rotations, the bass rule, the chord and
  its Tenney-height limit, melody density, and how energy maps (filter,
  density). The renderer reads the table.
- **Techno lanes:** kick `E(4,16)`; hat `E(4,16)` rotated by 2 (the off-beat);
  bass one note per beat; stab on the second beat of each bar.
- **Cumbia lanes:** kick on steps 0 and 8; shaker `E(8,16)` rotated by 1;
  bass root-fifth-root-pickup; keys off-beat.
- **Soft kick:** the existing one-shot with its attack stretched to ≥ 8 ms,
  the beater click filtered out and the gain scaled to ≤ 60 %; implemented
  as a parameter of the kick's synthesis, not a post-filter.
- **Seam and staging** are the existing ones; no style may bypass them.

## 3. Verification

1. R-0057's existing tests pass unchanged (AC1).
2. A grid test: 3 styles × 3 energies × 3 kick levels, one seed each: exact
   length, finite, under −3 dBFS, seam step bound, determinism, and a
   different seed differs (AC5).
3. Pattern tests: the techno loop has 4 kick onsets per bar and none when
   `Off`; the soft kick's peak ≤ 60 % of normal's and its attack ≥ 8 ms (AC4).
4. Doc tests on the new public functions: a valid call and a rejected one.
5. The owner's ear: are the new styles chill, is the cumbia recognisable.

## 4. Results

Run 2026-12-16 on `gooz-synth`:

1. R-0057's tests pass unchanged; `study_loop` for three (energy, seed) pairs has the same FNV-1a fingerprint as before this change (AC1).
2. Grid test (`tests/acceptance_r0070.rs`): 3 styles × 3 energies × 3 kick levels, finite, under −3 dBFS, seam step, deterministic, another seed differs (AC5).
3. Pattern tests (`study/style.rs`): techno kick `[0,4,8,12]`, off-beat hats `[2,6,10,14]`, cumbia kick `[0,8]`, shaker on the odd steps, tempo inside each range. Soft kick (`drums.rs`): peak ≤ 60 % of normal's, attack ≥ 8 ms (AC4).
4. Doc tests on `StudyStyle`, `KickLevel`, `StudyKnobs::for_style`, `StudyLoop::new_styled`, `study_loop_styled`.

Not yet run: the owner's ear (step 5 of §3). Samples: techno 118–124 BPM, cumbia 88–96 BPM, soft kick.

## 5. Open questions

As R-0070 §5.

## Changelog

- 2026-12-16 — Draft.
- 2026-12-16 — Engine implemented; results added.
