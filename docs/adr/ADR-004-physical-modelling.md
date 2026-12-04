# ADR-004 · Acoustic instruments by physical modelling

**Status**: accepted 2026-12-04 for points 1, 3 and 4 (owner decision,
Gustavo Delgadillo: physical modelling, starting with violin and
clarinet). Point 2 (the new crate) is **proposed** and is settled in the
R-0054 review.

## Context

The trench demo (M10 prototype, `goozarapSessions/demos/trinchera.html`)
plays an orchestra built from oscillators and filters: detuned saws for
strings, a hand-made additive spectrum for piano, a saw through three
body peaks for the violin. It reads as "orchestra-ish", and the owner's
verdict after listening was that the instruments are **not faithful**.

Subtractive and additive voices imitate a *spectrum*. A real violin is a
bow that sticks to and slips off a string hundreds of times a second,
feeding a wooden body with dozens of resonances; its attack, its noise,
its response to pressure and its legato all come from that mechanism,
not from a static spectrum. Imitating the spectrum misses all of it.

Two ways to raise fidelity were put to the owner on 2026-12-04:

1. **Physical modelling** — simulate the instrument's physics (digital
   waveguides with a nonlinear exciter: bow, reed, jet).
2. **Recorded samples** under a CC0 licence (e.g. VSCO 2 Community
   Edition) played by the existing sampler (R-0039).

## Decision

1. Acoustic instruments are built by **physical modelling**. The owner
   chose option 1.
2. The models live in a **new pure crate, `gooz-physical`**, which
   depends only on `gooz-ratio` (INV-6 keeps pointing inward). They are
   offline renderers first: deterministic, allocation-free after
   construction, every output sample finite and bounded.
3. First instruments (R-0054): the **bowed string** (violin, cello,
   contrabass presets) and the **clarinet**. Flute (jet), extended
   Karplus-Strong for harp/guitar, brass (lip reed), timpani (modal
   membrane) and piano (hammer + soundboard) follow as their own
   requirements.
4. The browser demo gets the *same* instruments later by compiling the
   crate to WebAssembly behind an AudioWorklet (its own requirement).
   One source of truth; the JavaScript voices in the demo are a
   prototype, not a second implementation to maintain.
5. Samples are not rejected for ever: user-supplied, licence-clean
   recordings through the sampler stay available (ADR-003 §2). They are
   just not how the project's own orchestra is made.

## Why

- **It is "sound is computed"** (CLAUDE.md architectural invariant): the
  timbre comes out of equations we can read, test and explain, the same
  way the binaural beat does. It also shows in the Fourier view: a
  bowed string's spectrum emerges from the stick–slip motion instead of
  being drawn by hand.
- **Expression for free.** Legato, portamento, the scratch of too much
  bow force, a clarinet that will not speak below its blowing threshold:
  physical models produce these from their control parameters.
- **No licence surface.** No third-party recordings ship with the
  project or end up in published videos.

## Consequences

- More work per instrument than a sampler, and more numerical care:
  loop-filter tuning compensation, fractional delays, stability under
  parameter changes. SPEC-0054 pins the maths and the tests.
- A WASM bridge becomes a requirement of its own before the demo can
  use the models.
- The demo's oscillator voices stay as a prototype until that bridge
  lands.

## Prior art

- M. E. McIntyre, R. T. Schumacher, J. Woodhouse, "On the oscillations
  of musical instruments", *JASA* 74(5), 1983 — the self-sustained
  oscillator model of bow, reed and jet.
- J. O. Smith, "Efficient simulation of the reed-bore and bow-string
  mechanisms", *ICMC* 1986; *Physical Audio Signal Processing*, 2010
  (online book) — digital waveguides.
- P. R. Cook, G. P. Scavone, *The Synthesis ToolKit (STK)*, 1995–
  (`Bowed`, `Clarinet`) — the reference implementations we cross-check
  against; we write our own code from the papers and cite STK.
- V. Välimäki et al., "Discrete-time modelling of musical instruments",
  *Rep. Prog. Phys.* 69, 2006 — survey.
