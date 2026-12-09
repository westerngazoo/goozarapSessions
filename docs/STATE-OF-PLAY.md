# State of Play — pick up here

> **Last updated**: 2026-12-04
> **On `main`**: R-0044 binaural beats (#84) is the latest merge.
> **Next action**: R-0063 (the wormhole, R-0051's gravity curve) is in
> review as Draft with four open questions; four scenes share the engine in
> `demos/escenas/`. In parallel: 3-D low-poly objects through motoreel
> (spike in `~/code/lab/2026-12-motoreel-wasm`, ADR and R-0064 in their own
> branch). R-0059 (horn, timpani) and R-0060 (piano) wait in the backlog.

## Where the project is

The rap-studio era delivered a working studio: ratio core, voice-to-
riff, Euclidean beats, sessions with save/export, a Tauri shell, a
describe → music pipeline (R-0025–R-0027), and the instrument chain
(pitch shift, sampler, play-my-sound, follow-me, sing-over-a-style).

On 2026-12-03 the project re-centred on **Fourier / spectral sound
design** ([ADR-001](adr/ADR-001-fourier-direction.md)) and adopted
Wari's methodology style ([ADR-002](adr/ADR-002-wari-style-methodology.md)).
M4, M5 and M6 are paused.

## Open pull requests

| PR | What | Suggested fate |
|----|------|----------------|
| [#80](https://github.com/westerngazoo/goozarapSessions/pull/80) | R-0033 808 bass (QA signed off) | Review and merge — it is done work |
| [#79](https://github.com/westerngazoo/goozarapSessions/pull/79) | fix(R-0040): a result is no longer a dead end | Review and merge |
| [#78](https://github.com/westerngazoo/goozarapSessions/pull/78) | docs: genre reference | Owner's call — rap-era research |
| [#47](https://github.com/westerngazoo/goozarapSessions/pull/47) | Cursor Cloud dev environment | Likely stale; close or refresh |

Branch `R-0043-studio-view` has a requirement draft only (no PR); parked.

## Next up — M9 Fourier sound lab

1. **R-0044 Binaural beats** — done and merged (#84).
2. **R-0045 Space soundscapes** — Shepard–Risset "warp", filtered-noise
   engine rumble with slow spectral sweeps, FM/AM sideband textures.
3. **R-0046 Spectrum view** — show the partials of what is playing, so
   the math is visible.

## Done — R-0054 physical-model instruments

The owner prototyped M10 as a browser demo (a WWI-style trench in 2049,
gramophone orchestra inside, war outside) and judged the oscillator
instruments not faithful. Decision: physical modelling
([ADR-004](adr/ADR-004-physical-modelling.md)), starting with the bowed
string (violin, cello, contrabass) and the clarinet as digital
waveguides. Implemented in `crates/gooz-physical` with every acceptance
test green; the owner's A/B verdict on 2026-12-04 was "better" than the
demo's oscillator violin. A WASM bridge will later put the same instruments in the
demo. The demo itself lives outside the repo, in the owner's session
folder.

## After that — M10 Refuge scenes

Sound + video worlds where you are safe inside and the outside is chaotic
(cave with dinosaurs, war trench, nebula, space travel, wormhole portal).
See [ADR-003](adr/ADR-003-refuge-scenes.md). First open question: the
video render spike (`wgpu` frames + external `ffmpeg`, 30 s nebula).

## Known gaps (from the invariant audit)

- **INV-1**: no test asserts zero allocations in the audio callback.
  Candidate: a counting global allocator in a `gooz-audio` test.
- **INV-4**: finite/bounded output is tested for pitch shift only, not
  for every renderer.
- **INV-5**: existing synths were written before R6; audit when touched.
- The Tauri shell and its UI still say "rap studio"; reframing happens
  with R-0046 / the first M9 UI work, not in this docs PR.
