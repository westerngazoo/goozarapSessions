# goozarapSessions

A Rust sound lab built on the math of sound, for people with **no
music-theory knowledge**. **Frequency ratios** for pitch and harmony, **beat
ratios & Euclidean patterns** for rhythm, **Fourier series and spectra** for
timbre — so "making it sound good" is turning a slider whose meaning is an
equation. It began as a Bizarrap-style rap-session studio; it is now growing
into **binaural beats** and **synthetic space soundscapes**
([ADR-001](docs/adr/ADR-001-fourier-direction.md)).

## What it does

- **Fourier sound lab (next).** Binaural beats (left `f`, right `f + Δ`, on
  headphones), Shepard–Risset "warp" glissandi, spectral-sweep rumbles — every
  sound a visible sum of sinusoids. No health claims: it is sound, not therapy.

- **Voice is the instrument.** Hum a melody or make a guitar-ish mouth noise;
  the app tracks pitch and onsets, snaps them onto the ratio grid, and renders
  a real part — e.g. a distorted guitar riff — ready to loop in the session.
- **Per-song influence models** *(paused)*. Like a musician digesting influences: drop
  reference tracks into a song project and the app trains a *small, local*
  model on their tempo/ratio profiles, timbre, structure, and lyrical style.
  Beats, riff rendering, and lyric suggestions are then conditioned per song —
  every session gets its own creative direction. No cloud, no big models.
- **Rap copilot** *(paused)*. Generate freestyle beats from ratio templates, transcribe
  the rap live on-device, and suggest ending words that *rhyme* (multi-syllabic,
  phoneme-level) and *make sense* (semantically ranked against the verse) —
  plus song templates that coach structure bar by bar.
- **Easy Mode first, Advanced Mode later.** Non-musicians get voice + sliders +
  templates; musicians eventually get the full panel.

## How it's built

Rust everywhere — including the audio/DSP libraries, which are ours. A Cargo
workspace of layered crates (deps point strictly inward):

```
apps/gooz-studio      Tauri desktop shell (Easy Mode UI)
crates/gooz-session   project format, stems, arrangement, export
crates/gooz-model     local ML: per-song influence models (candle)
crates/gooz-lyrics    rhyme + flow engine (G2P, multi-syllabic, semantic rank)
crates/gooz-synth     instruments: Karplus-Strong guitar, FM, drums, FX
crates/gooz-spectral  Fourier synthesis: binaural beats (R-0044), space sounds next
crates/gooz-audio     real-time engine: cpal I/O, lock-free graph, ratio clock
crates/gooz-dsp       custom DSP: FFT, pitch (YIN), onsets, filters, distortion
crates/gooz-ratio     pure math core: frequency & beat ratios, Euclidean rhythms
```

Full design: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Development

Requirement- and spec-driven, test-first. Start at
[docs/STATE-OF-PLAY.md](docs/STATE-OF-PLAY.md); the rules are in
[CLAUDE.md](CLAUDE.md), the backlog in [ROADMAP.md](ROADMAP.md), the paper trail
in `requirements/` + `specs/`, invariants in
[docs/invariants.md](docs/invariants.md), decisions in [docs/adr/](docs/adr/).
Nothing is implemented without an accepted requirement and spec.

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```
