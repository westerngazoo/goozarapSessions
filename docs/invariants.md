# goozarap — Invariants (INV-N catalog)

> The properties the code relies on to be correct. Every `unsafe` block
> (none today) cites one in a `// SAFETY: INV-N` comment, and every
> invariant names the test that would fail if it broke. When an
> invariant changes, every citing site is revisited in the same PR.

Format inherited from Wari's `docs/invariants.md`.

---

### INV-1 · The audio callback is real-time safe

> Code reachable from a device callback performs no heap allocation, no
> locking, no blocking, and no I/O. Control ↔ audio data crosses only
> preallocated lock-free SPSC rings.

**Where**: `crates/gooz-audio/src/ring.rs` (`Recorder::capture`,
`Player::render`: one `push_slice`/`pop_slice` plus a zero-fill),
`crates/gooz-audio/src/engine.rs` (callback closures).

**Rule**: R2. **Test**: `gooz-audio/tests/acceptance_r0003.rs` drives the
engine through the virtual backend. *Gap:* no test yet asserts "zero
allocations in the callback"; an allocation-counting test allocator is
the candidate (see STATE-OF-PLAY).

### INV-2 · Renders are deterministic

> The same input, parameters, and seed produce bit-identical samples.
> Noise sources take an explicit seed; nothing reads the clock or
> thread-local randomness during a render.

**Rule**: R8. **Tests**: `gooz-dsp/tests/acceptance_r0006.rs`
(`ac6_quantize_is_deterministic`), `gooz-dsp/tests/acceptance_r0038.rs`
(`ac5_output_is_deterministic_finite_and_stays_bounded`),
`gooz-model/tests/acceptance_r0015.rs` (`ac6_extraction_is_deterministic`),
`gooz-synth/tests/acceptance_r0057.rs`
(`ac4_the_same_inputs_render_the_same_bits_and_another_seed_differs`).

### INV-3 · One sample rate per session

> A session has a single engine sample rate. Resampling happens only at
> the edges (import, export), never mid-graph. Times and frequencies are
> carried in seconds and Hz and converted to samples at the edge.

**Rule**: R7. **Source**: `docs/ARCHITECTURE.md` §6.

### INV-4 · Rendered audio is finite and within full scale

> No public render function returns NaN or ±Inf, and the master output
> satisfies `|x| ≤ 1.0`.

**Rule**: R5. **Tests**: `gooz-dsp/tests/acceptance_r0038.rs` (finite +
bounded); `gooz-physical/tests/acceptance_r0054.rs` (AC8: every
instrument at full dynamics, and a 10-minute render, stay in `(−1, 1)`;
the voices end in a soft clip whose ceiling is 0.999);
`gooz-synth/tests/acceptance_r0057.rs` (the study loop: finite, peak ≤ −3 dBFS
by `gooz_dsp::stage_loudness`'s exact ceiling). `gooz-synth/src/mix.rs` peak-normalizes stems. *Gap:* not yet
asserted for every renderer (sampler NaN fix in R-0039 shows why it
matters).

### INV-5 · Nothing is rendered at or above Nyquist

> Every oscillator, partial, or sideband with `f ≥ sample_rate / 2` is
> dropped or band-limited before it reaches a buffer.

**Rule**: R6. **Enforced in** `gooz-spectral::Binaural::new`
(`AboveNyquist`), tested by `gooz-spectral/tests/acceptance_r0044.rs`
(`ac8_a_tone_at_or_above_nyquist_is_rejected`), and in
`gooz_dsp::LowPass::new` / `HighPass::new` (`InvalidCutoff` at or above
Nyquist), tested by `gooz-dsp/tests/acceptance_r0057.rs`
(`ac8_rejected_filter_settings`). Existing synths are audited when touched.

### INV-6 · Dependencies point inward

> Normal (non-dev) dependencies: `gooz-ratio` depends on no workspace
> crate; `gooz-dsp`, `gooz-audio`, `gooz-spectral` and `gooz-physical`
> only on `gooz-ratio`; `gooz-physical-wasm` only on `gooz-physical`
> (a leaf: nothing depends on it); `gooz-facets-wasm` only on the
> external `motoreel` and `garust`, pinned by git revision (ADR-005; also a
> leaf); `gooz-synth` on `gooz-dsp` + `gooz-ratio`; only
> `gooz-lyrics` depends on `gooz-model`; no crate depends on
> `gooz-session` or the app. No cycles. Dev-dependencies (tests,
> examples) may point outward — e.g. `gooz-spectral`'s CLI example uses
> `gooz-session` to write WAVs (SPEC-0044).

**Enforced by**: the Cargo workspace graph; reviewed in every PR that
edits a `Cargo.toml`.

---

## Last-resort assertions on library paths

R4 allows a deliberate `expect` with a justifying message. The current
ones:

| Site | Justification |
|------|---------------|
| `crates/gooz-dsp/src/shift.rs` | `validate::input` has already rejected an empty signal |
| `crates/gooz-model/src/preset.rs` | the preset table always holds the `free` fallback |
