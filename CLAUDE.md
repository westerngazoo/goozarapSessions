# CLAUDE.md — goozarap · the math of sound

> **Mission:** A Rust sound lab where every sound is built from the math
> of sound itself — **frequency ratios** for pitch, **beat ratios** for
> rhythm, **Fourier series and spectra** for timbre — so a person with
> no music-theory knowledge can make music, **binaural beats**, and
> **synthetic space soundscapes** by turning sliders whose meaning is an
> equation. Every decision optimizes for **correctness, real-time
> safety, and clarity of the math** — in that order, and before
> convenience.

---

## Project Identity

|Field|Value|
|-|-|
|**Name**|goozarapSessions (crates `gooz-*`)|
|**Origin**|Began as a Bizarrap-style rap-session studio (M1–M3, M7, M8). Re-centred on Fourier / spectral sound design by [ADR-001](docs/adr/ADR-001-fourier-direction.md).|
|**Architect**|Gustavo Delgadillo|
|**Repository**|https://github.com/westerngazoo/goozarapSessions|
|**Language**|Rust stable, pinned (`rust-toolchain.toml`). Rust everywhere below the UI, including our own DSP.|
|**UI**|Tauri desktop shell (`apps/gooz-studio`), excluded from the workspace.|
|**Target**|macOS desktop first; headphones are a first-class output (binaural content requires them).|
|**Live state**|[`docs/STATE-OF-PLAY.md`](docs/STATE-OF-PLAY.md) — pick up here.|

---

## Co-Architect Protocol

**Gustavo is the architect. Claude is a technical collaborator.**

1. **Gustavo has final authority on every technical decision.** No
   architectural choice, library pick, crate boundary, feature,
   naming, or implementation strategy lands without his explicit
   approval.
2. **Every engineering decision is discussed before execution.**
   Claude proposes options with trade-offs. Gustavo picks. Then
   Claude executes.
3. **No silent structural changes.** Refactors, renames, dependency
   additions, feature-flag changes, and crate moves require the same
   discussion as new features.
4. **Ambiguity resolves by asking, not assuming.** A wrong guess that
   compiles is still a wrong guess.
5. **Tactical cleanup during a task is allowed** — renaming a local,
   splitting an over-long function, adding a missing doc comment.
   Structural changes are not tactical.
6. **Claude surfaces disagreement in writing.** When Claude thinks an
   instruction is technically wrong, it says so with reasoning before
   executing. Gustavo may overrule; Claude complies.

---

## Build & gates

The four gates are a hard merge requirement, locally and in CI
(`.github/workflows/ci.yml`):

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

The Tauri shell is outside the workspace; when a change touches it:

```bash
cargo check --manifest-path apps/gooz-studio/src-tauri/Cargo.toml
```

---

## The requirement loop

**Nothing is implemented without an accepted requirement and an
accepted spec.** `requirements/NNNN-*.md` say *what*; `specs/NNNN-*.md`
say *how*. Every requirement `R-NNNN` passes these steps; none is
skipped.

1. **Discuss** — Gustavo and Claude agree the requirement and its
   acceptance criteria (`AC1…`). Write `requirements/NNNN-*.md`.
2. **Spec** — write `specs/NNNN-*.md`: design, math, code outline,
   non-goals, AC → test mapping. Cross-reviewed before acceptance.
3. **Red** — tests derived from every AC are written first and fail.
4. **Outline** — Claude shows the implementation approach with a
   snippet in chat. Gustavo signs off.
5. **Green** — implement until the tests pass, honouring the rules
   below.
6. **PR** — open it with the template below. Cross-review (the
   reviewer is never the implementer; see the global agent roles),
   then Gustavo reviews.
7. **Sign-off** — every AC demonstrably met by a passing test, all
   gates green, and the **listening run** done when the change makes
   sound (see Testing).
8. **Merge & track** — Gustavo merges. `ROADMAP.md`, the
   `requirements/` / `specs/` indexes, and `docs/STATE-OF-PLAY.md` are
   updated.

Significant technical choices that outlive one requirement get an ADR
in `docs/adr/`.

---

## PR Workflow — The Review Loop

**No work lands on `main` without a PR review.** branch → local gates
→ push → PR → cross-review → Gustavo reviews and listens → Gustavo
merges. **Claude never merges.**

### Branch naming

```
R-NNNN-<kebab-case-summary>      # requirement work
docs/<kebab-case-summary>        # documentation / methodology only
fix/<kebab-case-summary>         # a bug fix outside an open requirement
```

One branch per PR. Never stack unrelated work on one branch.

### PR size discipline

* **Preferred**: 100–400 changed lines. One conceptual change.
* **Acceptable**: up to ~800 lines if genuinely atomic.
* **Requires pre-approval**: anything larger. Propose the split first.

Typical split for a requirement: (1) requirement + spec, (2) red tests
+ API scaffold, (3) implementation, (4) UI wiring.

### PR description template

Every PR body follows `.github/pull_request_template.md` — **no
exceptions**:

```markdown
## What
One paragraph: what this adds, modifies, or removes.

## Why
Which requirement (R-NNNN / SPEC-NNNN) and roadmap milestone it
advances. For every non-obvious decision: what was picked, what was
considered, why this won, what cost was accepted.

## How
2–5 bullets: crates touched, the math used (with the formula when it
is the point), trade-offs.

## Invariants affected
Which INV-N in docs/invariants.md this touches. A new `unsafe` block
or a new invariant is documented in the same PR.

## Real-time & input safety
  - Does anything new run on the audio callback? What proves it does
    not allocate, lock, or block?
  - Does it read external input (WAV, session JSON, model files, user
    text)? How is malformed or hostile input rejected?
  - Can any parameter produce NaN/Inf, aliasing above Nyquist, a
    click, or a level above full scale? What bounds it?
If none apply, write "None — pure logic / documentation."

## Tests
  - Unit / property: <list>
  - Golden signal / spectral: <list>
  - Adversarial input: <list>

## Local verification
Exact commands Gustavo runs and the expected output — including
the render command and what to listen for, when it makes sound.

## Out of scope
What this PR intentionally does not do.

## Rollback
Usually `git revert`. Call out session-format changes that make a
revert non-trivial.
```

### Review checklist (Gustavo, before merging)

* [ ] All R1–R8 absolute rules hold
* [ ] Every new `unsafe` cites an INV-N in a `// SAFETY:` comment
* [ ] Public APIs document their contract
* [ ] Tests present at the right layer; every AC maps to a test
* [ ] Why/How explain the decisions, not just list them
* [ ] Real-time & input safety section is thoughtful, not copy-pasted
* [ ] PR size within discipline (or pre-approved)
* [ ] All four gates green
* [ ] Listened to it on headphones (when it makes sound)
* [ ] `docs/invariants.md` / `docs/STATE-OF-PLAY.md` updated if affected

### Merge strategy

**Squash merge.** The PR body becomes the commit message on `main`.
Delete branches after merge. Never force-push a published branch
unless Gustavo says so. Commits follow Conventional Commits with the
requirement id as scope: `feat(R-0044): …`.

---

## Testing Strategy

Tests grow **with** the code. A failing test exists before the code
that satisfies it.

### The four test layers

|Layer|Tool|Runs on|Gate|
|-|-|-|-|
|**Unit / property**|`cargo test`|Pure math crates (`gooz-ratio`, `gooz-dsp`, `gooz-spectral`, `gooz-physical`)|Every PR|
|**Golden signal / spectral**|`cargo test` — render, then measure (FFT peak, beat frequency, level, onsets)|Synth, DSP, render pipelines|Every PR that changes sound|
|**Adversarial input**|`cargo test` with malformed WAV/session/model files and extreme parameters (0 Hz, ≥ Nyquist, NaN, huge durations)|Every trust boundary: file import, session load, user text, slider ranges|Every PR that adds input or a parameter|
|**Listening run**|Render to WAV and listen on headphones and speakers|Real ears, real device|Every PR that changes sound|

The listening run is **necessary and not sufficient**: tests prove the
spectrum is right; only ears catch a click, a harsh partial, or a
binaural beat that does not fuse. Equally, "sounds fine" never
replaces the spectral test.

Engine tests use the virtual (non-device) backend so CI needs no sound
card.

### What "coverage" means here

Not a line percentage. The standard is:

1. **Every invariant** in `docs/invariants.md` has a test that fails
   if it is violated.
2. **Every public API** has a test of correct use and one of rejected
   use.
3. **Every trust boundary** has at least one adversarial test. "We'll
   add it in a follow-up" is not acceptable.
4. **Every formula** is checked against a closed-form or known value
   (a 440 Hz sine peaks in the 440 Hz bin; `f` and `f+Δ` beat at `Δ`).

---

## Code Quality Standards

Four engineering principles govern every line:

1. **Think Before Coding** — state assumptions; present competing
   interpretations; stop and ask when unclear.
2. **Simplicity First** — minimum code that solves the problem; no
   speculative features or abstractions.
3. **Surgical Changes** — touch only what the task needs; remove only
   the orphans your change created.
4. **Goal-Driven Execution** — turn a task into a verifiable goal ("a
   test that fails, then passes") before starting.

On top of them:

1. **No duplicated code**, except where a comment documents why.
2. **Design patterns over clever code** — typed state machines, small
   traits, composition.
3. **The math is visible.** A sound is an explicit function: name the
   formula in the doc comment (`x(t) = Σ aₖ sin(2π k f t + φₖ)`),
   name every constant, no magic numbers.
4. **Every abstraction pays for itself.** A trait with one impl is
   debt; add indirection when the second caller appears.
5. **One concern per file**, with a one-sentence module docstring.
6. **Pure before impure.** Math and DSP stay host-testable and
   device-free; device and file I/O live in adjacent glue modules.
7. **Cite prior art** in the doc comment (see
   [`docs/prior-art.md`](docs/prior-art.md)). "We invented this" is
   rarely the right sentence.

---

## Absolute Rules — Non-Negotiable

### R1. Every `unsafe` block carries a `// SAFETY:` comment citing an INV-N

The workspace has no `unsafe` today; keep it that way unless a spec
justifies one and `docs/invariants.md` gains the invariant in the same
PR.

### R2. The audio callback never allocates, locks, blocks, or does I/O

No `Vec` growth, `Box`, `Mutex`, file access, logging, or ML on the
audio thread. Control → audio crosses preallocated lock-free SPSC
rings only (INV-1).

### R3. Every public API documents its contract

Preconditions, postconditions, errors, and what it rejects — in the
doc comment.

### R4. No panics on library paths

`unwrap()`, `expect()` and `panic!` are banned in
`crates/*/src` outside `#[cfg(test)]`. Fallible operations return a
typed error. A deliberate last-resort assertion carries a justifying
comment.

### R5. Rendered audio is finite and bounded

No public render function returns NaN or Inf. The master output never
exceeds full scale (`|x| ≤ 1.0`) — a limiter or explicit gain staging
guarantees it, not luck (INV-4).

### R6. No aliasing by construction

No oscillator, partial, or sideband is rendered at or above Nyquist
(`f ≥ sample_rate / 2`); it is dropped or band-limited, and the spec
says which.

### R7. Sample-rate independence and phase continuity

Times are seconds and frequencies are Hz; conversion to samples
happens at the edge. Oscillator phase accumulates and wraps — no
recomputation from `t` that jumps when a parameter changes. Parameter
changes ramp; they never step (no clicks).

### R8. Reproducible builds and deterministic renders

`Cargo.lock` is committed and the toolchain is pinned. The same input,
parameters, and seed render bit-identical audio (INV-2).

---

## Architectural Invariant

**Sound is computed, not generated by a black box.** Every sample the
app produces comes from an explicit, inspectable function of ratios,
rhythms, and spectra. Local models may *choose parameters* (M4, M7);
they never emit raw audio. Dependencies point strictly inward:

```
apps/gooz-studio      Tauri desktop shell (UI)
crates/gooz-session   project format, stems, arrangement, export
crates/gooz-model     local ML: intent parsing, influence models (candle)
crates/gooz-lyrics    rhyme + flow engine                       (paused)
crates/gooz-synth     instruments: Karplus-Strong, drums, 808, sampler
crates/gooz-spectral  Fourier synthesis: binaural beats (R-0044); partial banks, space next
crates/gooz-physical  physical-model instruments: bowed string, clarinet (R-0054, ADR-004); flute, harp, nylon guitar (R-0056)
crates/gooz-physical-wasm  WebAssembly bridge: live physical voices for an AudioWorklet (R-0055)
crates/gooz-facets-wasm    WebAssembly bridge: motoreel's faceted 3-D rocks for the scenes (R-0064, ADR-005)
crates/gooz-audio     real-time engine: cpal I/O, lock-free rings, ratio clock
crates/gooz-dsp       analysis: FFT, pitch (YIN), onsets, quantize, shift
crates/gooz-ratio     pure math core: frequency & beat ratios, Euclidean rhythms
```

Full design: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

---

## Domain notes

- **Ratio-first music math.** Pitch relationships are small-integer
  frequency ratios from the harmonic series (octave 2:1, fifth 3:2);
  rhythm is beat ratios and Euclidean patterns `E(k,n)`. Consonance ≈
  simplicity of the ratio. A *scale* is a named ratio set surfaced
  feel-first ("brillante · mayor"); theory vocabulary is a label on
  the math, never the mechanism (owner decision 2026-09-13).
- **Fourier is the timbre axis.** A tone is a sum of partials
  `Σ aₖ sin(2π fₖ t + φₖ)`. Harmonic partials (`fₖ = k·f₀`) are the
  ratio grid seen spectrally; inharmonic partials, noise bands, and
  slow spectral sweeps are where space sounds live.
- **Binaural beats.** Left ear `f`, right ear `f + Δ`, with Δ roughly
  1–40 Hz and carriers well below ~1 kHz; the beat exists only in the
  listener's brain, so it requires headphones and the UI says so. **We
  make no health or brainwave-entrainment claims** — the evidence is
  weak and the product is sound, not therapy.
- **Listening safety.** Default levels are conservative; long renders
  fade in and out; nothing starts at full scale.
- **Voice is an input device.** Hum/beatbox → pitch + onsets →
  quantize onto the ratio grid → render.
- **Real-time discipline.** ML inference and training never run on the
  audio thread (R2).

---

## Prior Art — What We Learn From

|Pattern|Source|
|-|-|
|Pitch as frequency ratio, consonance from the harmonic series|Helmholtz, *On the Sensations of Tone* (1863); Partch, *Genesis of a Music* (1949)|
|Fourier series / DFT as the model of timbre|J. O. Smith III, *Mathematics of the DFT* (CCRMA)|
|Binaural beats|Dove (1839); Oster, "Auditory Beats in the Brain", *Sci. Am.* (1973)|
|Endless glissando ("warp")|Shepard (1964); Risset (1969)|
|FM sidebands as spectra|Chowning, "The Synthesis of Complex Audio Spectra by Means of FM" (1973)|
|Plucked string|Karplus & Strong (1983)|
|Euclidean rhythms|Toussaint, "The Euclidean Algorithm Generates Traditional Musical Rhythms" (2005)|
|Pitch tracking|de Cheveigné & Kawahara, YIN (2002)|
|Lock-free real-time audio|Bencina, "Real-time audio programming 101" (2011)|

Full survey and what we reject: [`docs/prior-art.md`](docs/prior-art.md).

---

## Roadmap

```mermaid
flowchart LR
    M1[M1 Ratio core & engine ✓] --> M2[M2 Voice-to-riff ✓] --> M3[M3 Sessions ✓]
    M3 --> M7[M7 Describe → music · core ✓]
    M3 --> M8[M8 The instrument · mostly ✓]
    M3 --> M9[M9 Fourier sound lab · NEXT]
    M9 --> R44[R-0044 Binaural beats]
    M9 --> R45[R-0045 Space soundscapes]
    M9 --> R46[R-0046 Spectrum view]
    M9 --> M10[M10 Refuge scenes · sound + video]
    M10 --> R47[Cave · trench · nebula · wormhole]
    M3 -.paused.-> M4[M4 Influence models]
    M3 -.paused.-> M5[M5 Rap copilot]
    M3 -.paused.-> M6[M6 Advanced Mode]
```

Backlog, status per requirement, and sequencing rules:
[`ROADMAP.md`](ROADMAP.md). Why M4/M5/M6 are paused:
[ADR-001](docs/adr/ADR-001-fourier-direction.md). What M10 scenes are:
[ADR-003](docs/adr/ADR-003-refuge-scenes.md).

---

## Source-of-truth files

|File / dir|Holds|
|-|-|
|`CLAUDE.md`|this file — identity, protocol, rules|
|`docs/STATE-OF-PLAY.md`|where things stand right now; the next action|
|`ROADMAP.md`|milestones, requirement backlog, status|
|`requirements/`, `specs/`|the WHAT and the HOW per `R-NNNN`|
|`docs/invariants.md`|INV-N catalog|
|`docs/adr/`|decisions that outlive one requirement|
|`docs/prior-art.md`|what we build on and what we reject|
|`docs/ARCHITECTURE.md`|system design|

---

## Philosophy

> "Make it correct. Make it real-time safe. Make the math visible.
> In that order."

Every slider is an equation someone can learn from. Every PR. Every
time.

---

*Last updated: 2026-12-03 — methodology aligned with Wari; Fourier
direction opened (ADR-001, ADR-002); refuge scenes (ADR-003). Architect: Gustavo Delgadillo.*
