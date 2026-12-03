# Prior art — what goozarap builds on

> Every technique either (a) inherits from a cited source, (b) rejects
> one with a reason, or (c) is labelled as our own bet. Cite the
> relevant row in the doc comment of the code that uses it.

## Ratio and rhythm

| Pattern | Source | Where |
|---------|--------|-------|
| Pitch as frequency ratio; consonance from the harmonic series | Helmholtz, *On the Sensations of Tone* (1863) | `gooz-ratio` |
| Just intonation and odd-limit grids | Partch, *Genesis of a Music* (1949) | `gooz-ratio::grid` |
| Euclidean rhythms `E(k,n)` | Toussaint (2005); Bjorklund's algorithm (2003) | `gooz-ratio::rhythm` |

## Fourier and spectral synthesis

| Pattern | Source | Where |
|---------|--------|-------|
| Fourier series, DFT, windowing | J. O. Smith III, *Mathematics of the DFT* (CCRMA, 2007) | `gooz-dsp`, `gooz-spectral` |
| Additive synthesis as a partial bank | Risset & Mathews, trumpet analysis (1969) | `gooz-spectral` (planned) |
| FM as a sideband generator (Bessel amplitudes) | Chowning (1973) | `gooz-spectral` (planned) |
| Band-limited oscillators (no aliasing) | Stilson & Smith, BLIT (1996) | R6 / INV-5 |

## Psychoacoustics

| Pattern | Source | Where |
|---------|--------|-------|
| Binaural beats | Dove (1839); Oster, *Sci. Am.* 229 (1973) | R-0044 |
| Endless rising/falling pitch | Shepard (1964); Risset (1969) | R-0045 |
| Beat frequency `|f₁ − f₂|` of two tones | Helmholtz (1863) | R-0044 tests |

## Analysis and instruments

| Pattern | Source | Where |
|---------|--------|-------|
| Pitch tracking | de Cheveigné & Kawahara, YIN (2002) | `gooz-dsp::yin` |
| Plucked string | Karplus & Strong (1983) | `gooz-synth::string` |
| DDSP timbre decoders | Engel et al., DDSP (ICLR 2020) | `gooz-model` (M4, paused) |

## Engineering

| Pattern | Source | Where |
|---------|--------|-------|
| Lock-free, allocation-free audio callback | Bencina, "Real-time audio programming 101" (2011) | INV-1 |
| Invariant catalog + PR template | Wari (`~/projects/wari`, `docs/invariants.md`) | this repo's process |

## What we reject

| Rejected | Why |
|----------|-----|
| Neural audio generation (raw samples from a model) | Breaks "sound is computed": not inspectable, not deterministic, not explainable as math. Models may only choose parameters. |
| Health / brainwave-entrainment claims for binaural content | Evidence is weak and mixed; we ship sound, not therapy. |
| Third-party DSP frameworks for the core math | The math is the product; owning it keeps it testable and explainable. |
