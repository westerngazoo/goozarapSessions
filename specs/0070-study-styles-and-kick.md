# SPEC-0070 — Styles and a kick level for the study loop

- **Status:** Draft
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

Not yet run.

## 5. Open questions

As R-0070 §5.

## Changelog

- 2026-12-16 — Draft.
