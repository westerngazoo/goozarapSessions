# Roadmap

The single source of truth for what is being built and in what order.
Milestones group requirements; each requirement is realized by one or more
specs. Nothing moves without passing the requirement loop in
[`CLAUDE.md`](CLAUDE.md) ("The requirement loop"). Where things stand right now:
[`docs/STATE-OF-PLAY.md`](docs/STATE-OF-PLAY.md).

## Status legend

`Backlog` → `Discussing` → `Spec'd` → `In progress` → `In review` → `Done` · (or `Paused`)

## Milestones

### M0 — Foundation  ·  *complete*

Adopt the methodology and prepare the repository.

| Item | Status |
|------|--------|
| Methodology files in place (`CLAUDE.md`, `requirements/`, `specs/`, agents) | Done |
| `project-specifics.md` filled in | Done |
| Toolchain chosen and recorded (Rust workspace, gates green) | Done |
| Architecture written (`docs/ARCHITECTURE.md`) and workspace scaffolded | Done |
| First requirement discussed (R-0001) | Done |

### M1 — Ratio core & audio engine  ·  *complete*

The math foundation and a working engine: by the end of M1 the app can keep a
ratio-locked beat and record/play the user's voice.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0001 | Frequency-ratio core: interval arithmetic, harmonic-series grids, ratio-complexity ("smooth↔tense") ordering | SPEC-0001 | Done |
| R-0002 | Beat-ratio core: bar grids, Euclidean rhythms `E(k,n)`, polyrhythm composition, time quantization | SPEC-0002 | Done |
| R-0003 | Audio engine v0: device I/O, lock-free graph, record a take / play it back | SPEC-0003 | Done |
| R-0004 | Ratio-locked transport: metronome and click track driven by the beat grid | SPEC-0004 | Done |

### M2 — Easy Mode voice-to-riff  ·  *complete*

The signature loop: hum → distorted guitar riff, end to end.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0005 | Pitch tracking (YIN) + onset detection over a recorded take | SPEC-0005 | Done |
| R-0006 | Snap-to-grid: quantize tracked pitches/onsets onto frequency & beat ratio grids | SPEC-0006 | Done |
| R-0007 | Instrument render v0: Karplus-Strong guitar + distortion FX chain | SPEC-0007 | Done |
| R-0008 | Hum-to-riff pipeline: record → track → quantize → render → loopable stem | SPEC-0008 | Done |
| R-0009 | Beat builder: Euclidean drum templates with k/n sliders, synthesized kit | SPEC-0009 | Done |

### M3 — Sessions  ·  *complete*

A song is a real, savable, exportable thing.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0010 | Session format: song = stems + takes + arrangement + settings, save/load | SPEC-0010 | Done |
| R-0011 | Arrangement: sections as bar spans, loop regions, stem mute/level | SPEC-0011 | Done |
| R-0012 | Mixdown & export: WAV master + per-stem export | SPEC-0012 | Done |
| R-0013 | Studio shell v0: Tauri app wrapping M1–M3 (record button, sliders, timeline) | SPEC-0013 | Done |

### M4 — Influence models  ·  *paused (ADR-001)*

> Paused 2026-12-03 by [ADR-001](docs/adr/ADR-001-fourier-direction.md). R-0014–R-0016
> are merged and stay; the rest waits.

The per-song creative brain, trained locally.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0014 | Model registry: per-song/per-album model dirs inside the session | SPEC-0014 | Done |
| R-0015 | Ingest & feature extraction: tempo/ratio profiles, timbre embeddings, structure from reference tracks | SPEC-0015 | Done |
| R-0016 | On-device training of adapters (DDSP timbre decoder first) with progress UI | SPEC-0016 | Done |
| R-0017 | Timbre transfer: render a hummed take through a trained timbre model | SPEC-0017 | Backlog |
| R-0018 | Model-biased beat builder: influence model conditions template & sound choices | SPEC-0018 | Backlog |

### M5 — Rap copilot  ·  *paused (ADR-001)*

Freestyle support: beat, ears, and a rhyme brain.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0019 | Freestyle beat mode: one-tap looping beats from templates + influence model | SPEC-0019 | Backlog |
| R-0020 | Live transcription: on-device Whisper (candle) streaming over the beat | SPEC-0020 | Backlog |
| R-0021 | Rhyme engine: G2P + multi-syllabic rhyme search (EN + ES) | SPEC-0021 | Backlog |
| R-0022 | Semantic ranking: suggestions ordered by coherence with the verse so far | SPEC-0022 | Backlog |
| R-0023 | Song templating: structure coach (bar counts, hook cues, ending-word targets) | SPEC-0023 | Backlog |
| R-0024 | Lyric writing assist: influence-model LoRA continuation/suggestions | SPEC-0024 | Backlog |

### M6 — Advanced Mode  ·  *paused (ADR-001)*

> Musician-facing depth: explicit note/MIDI editing, mixer depth, model knobs,
> tolerance controls on quantization. Requirements to be drafted once M2's
> Easy Mode loop has real-world feedback.

### M7 — AI music director (describe → music)

Describe what you want in words — "dark trap around 140", "warm lofi melody",
"make my voice a broken robot" — and the app produces it. **Local-first**: a
small on-device model turns the description into an inspectable `MusicalIntent`
that steers the existing ratio/beat/synth engine (biased by the influence model,
M4); it never generates raw audio and never leaves the device. Design in
[`docs/ai-music-direction.md`](docs/ai-music-direction.md).

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0025 | Describe → `MusicalIntent`: natural-language description parsed into structured musical intent (tempo, feel, genre, structure, energy, timbre, mood) | SPEC-0025 | Done |
| R-0026 | Genre & style preset library (trap + general): intent → concrete ratio/beat/synth parameters, ratio-native and data-driven | SPEC-0026 | Done |
| R-0027 | Description-conditioned generation: melody + beat from the intent via the engine (R-0001/2/7/9), biased by the influence model | SPEC-0027 | Done |
| R-0028 | Voice transformation ("voz distortion"): recorded voice → character/timbre via DSP (formant/pitch, waveshaping) + DDSP timbre transfer (R-0017) | SPEC-0028 | Backlog |
| R-0029 | "Describe" prompt UI in the studio shell: text/voice prompt → generated stems on the timeline | SPEC-0029 | Backlog |
| R-0033 | 808 bass: a sine sub that glides and cracks, on every trap kick, at the sung root; played at export's levels | SPEC-0033 | In review |

**Depends on:** M4 (influence models / `gooz-model`), R-0009 (beat builder, for
genre grooves), R-0017 (timbre transfer, for voice), R-0013 (shell, for the UI).

### M8 — The instrument (record anything, play it anywhere)  ·  *proposed*

> **Milestone label needs the owner's confirmation.** These four came out of the
> owner's session request — *"quiero poder tararear o meter notas por separado,
> considerar diferentes escalas, y que grabe cualquier sonido y pueda moverlo,
> casi casi generar un instrumento"* — and do not belong to M2 (complete) or to
> M7 (describe → music). Grouped here so the roadmap says what is next.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0036 | Note input: hum **or** place notes one at a time on the ratio grid | SPEC-0036 | Backlog |
| R-0037 | Scale library: named ratio sets surfaced feel-first ("brillante · mayor") | SPEC-0037 | Discussing |
| R-0038 | Ratio-native pitch shift (varispeed) — the sampler's missing primitive | SPEC-0038 | Done |
| R-0039 | Sampler: any recorded sound becomes an instrument across the grid | SPEC-0039 | Done |
| R-0040 | Play my sound: record a take, hear it across the grid, in the app | SPEC-0040 | Done |
| R-0041 | Follow me: a take sets the tempo and the key for everything around it | SPEC-0041 | Done |
| R-0042 | Sing over a style: your take over a styled track, at your tempo, entering on a downbeat | SPEC-0042 | Done |

**Depends on:** R-0001 (`Ratio`, `PitchGrid::from_ratios`), R-0003 (capture),
R-0005/R-0006 (track + quantize). R-0039 depends on R-0038.

### M9 — Fourier sound lab  ·  *next*

Sounds built and explained as sums of sinusoids
([ADR-001](docs/adr/ADR-001-fourier-direction.md)). Lives in the new pure crate
`gooz-spectral`, which depends only on `gooz-ratio`.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0044 | Binaural beats: left `f`, right `f + Δ` (carrier in Hz or as a ratio), linear Δ glide, fades, stereo WAV render + CLI example | SPEC-0044 | Done |
| R-0045 | Space soundscapes: Shepard–Risset "warp", filtered-noise rumble with slow spectral sweeps, FM/AM sideband textures | SPEC-0045 | Backlog |
| R-0046 | Spectrum view: the partials of what is playing, shown live in the studio | SPEC-0046 | Backlog |

**Depends on:** R-0001 (ratios, for partials on the grid), R-0012 (WAV export),
R-0013 (shell, for R-0046).

### M10 — Refuge scenes  ·  *proposed*

Audio-visual scenes where you are safe inside and the world outside is chaotic
([ADR-003](docs/adr/ADR-003-refuge-scenes.md)): space travel, nebulae, a cave with
dinosaurs outside, a war trench, a wormhole portal.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0047 | Scene model: inside / wall / outside layers on a timeline, deterministic render | SPEC-0047 | Backlog |
| R-0048 | Occlusion and distance: material low-pass, room reverb, distance attenuation and delay | SPEC-0048 | Backlog |
| R-0049 | Procedural sound kit: fire, drips, rain, wind, thunder, distant explosions, creature roar | SPEC-0049 | Backlog |
| R-0050 | Procedural visuals + MP4 export, synced to the scene timeline (after a render-time spike) | SPEC-0050 | Backlog |
| R-0051 | Gravity/time curve: one curve warps pitch, tempo, echo and video — first scene: entering a wormhole (realized in the browser by R-0063; an offline render stays here) | SPEC-0051 | Backlog |
| R-0052 | Symphonic music inside the world: orchestral music synthesized from public-domain scores **or our own original compositions**, played *diegetically* (a gramophone in the trench, a radio in the cave) through a speaker/room model, ducking under outside events | SPEC-0052 | Backlog |
| R-0053 | Blues symphony: an original orchestral piece on a 7-limit blues ratio set (1:1 7:6 4:3 7:5 3:2 7:4 2:1) in a "Mozart meets Hendrix" style — sonata form and Alberti bass, ratio bends and distortion, cadences that land on 7:4. First scene: *Viajando por el espacio, estudiando con el clon maligno de Mozart y Hendrix* (a homage, not attributed to them) | SPEC-0053 | Backlog |
| R-0054 | Physical-model instruments: bowed string (violin, cello, contrabass) and clarinet as digital waveguides with bow and reed exciters, legato phrases with glides and vibrato, in tune to ±3 cents ([ADR-004](docs/adr/ADR-004-physical-modelling.md)) | SPEC-0054 | Done |
| R-0055 | Physical instruments in the browser: `gooz-physical` compiled to WebAssembly and played live from an `AudioWorklet` in the trench demo (legato, several voices, works from `file://`) | SPEC-0055 | Done |
| R-0056 | Physical-model flute (jet drive, open tube) and plucked strings (extended Karplus–Strong: harp, nylon guitar), live and in the demo | SPEC-0056 | Done |
| R-0059 | Physical-model horn (lip reed) and timpani (modal membrane) | — | Backlog |
| R-0060 | Physical-model piano (felt hammer, unison strings, soundboard) | — | Backlog |
| R-0061 | The cave: a second refuge scene in the browser (fire, storm, dinosaur silhouettes, light-then-sound) on a scene engine shared with the trench, plus a warm "fire mode" for falling asleep | SPEC-0061 | Done |
| R-0062 | The ship: a third refuge scene among nebulae (silent space, hull-borne sound, asteroid fields, warp with a Shepard–Risset climb), and sleep mode moved into the engine for every scene | SPEC-0062 | Done |
| R-0063 | The wormhole: a fourth refuge scene where one gravity curve bends the station's radio (pitch, tempo, echo), the lensed starlight and its clock, while the gramophone keeps proper time | SPEC-0063 | Done |
| R-0064 | 3-D faceted asteroids in the ship: seeded 80-face rocks drawn by motoreel in WebAssembly with stable faceted tones, flat drawing as fallback ([ADR-005](docs/adr/ADR-005-motoreel-3d-objects.md), accepted) | SPEC-0064 | Done |
| R-0065 | The ship's cabin, sleek: smooth dark panels, strip lights, a sloping console with touch panels, and a music tablet in place of the gramophone (ship only) | SPEC-0065 | Done |
| R-0066 | Focus: a fifth refuge scene, a rainy room for reading, maths and coding where nothing sudden happens (steady rain, soft music, still picture) and a visible time disc with work and rest blocks you start | SPEC-0066 | Draft |
| R-0068 | Classical pieces: public-domain works (composer's life + 100 years over) written as data and played by our own instruments in the focus scene, never from a recording | SPEC-0068 | In progress |
| R-0070 | Study loop styles: minimal techno and chill cumbia beside the lofi, and a kick you can turn off or soften; additive API, the lofi unchanged | SPEC-0070 | In progress |
| R-0069 | The study loop (Akademos' lofi bed) in the focus scene: a small wasm module over `gooz_synth::study_loop`, with Calma ↔ Energía and «Otra», off until chosen | SPEC-0069 | In progress |
| R-0071 | The cockpit: one modern control deck for every scene (ship-console modules, lit controls) with named saved configurations; the scene declares controls as data | SPEC-0071 | Draft |

**Depends on:** R-0044 (inside bed, stereo), R-0045 (warp and rumble primitives),
R-0038 (ratio pitch shift, for time dilation), R-0039 (sampler, for user
recordings). R-0053 depends on R-0052, R-0037 (scale library, for the blues set) and R-0026
(style presets). R-0052 depends on R-0047 and R-0048 and is expected to split
before it is specified (score import, orchestral instrument synthesis,
diegetic playback). R-0054 is the first piece of that split: the
instruments themselves, by physical modelling; it depends only on R-0001
and R-0044 and can be specified now.

### Requests from other projects

Capabilities another of the owner's projects asked goozarap for. They follow
the same requirement loop; they belong to no milestone of their own.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0057 | Study loop for Akademos (R-0125 P5): a seamless lofi bed from one «calma ↔ energía» control and a seed, renderable bar by bar, plus the primitives it needs (swing, one drum hit, low/high-pass, wrap-around mixing, loudness staging) | SPEC-0057 | In review |

## Sequencing rules

- A requirement enters `Discussing` only when every requirement it depends on is
  `Done`.
- Requirement and spec ids are 4-digit and shared in spirit: `R-0001` is
  realized by `SPEC-0001` unless a requirement needs several specs.
- This file is updated in the same PR that changes a requirement's state.

## Current focus

**2026-12-03: M9 (Fourier sound lab) is next**, starting with R-0044 binaural
beats; M4/M5/M6 are paused ([ADR-001](docs/adr/ADR-001-fourier-direction.md)).
M10 (refuge scenes, sound and video) follows ([ADR-003](docs/adr/ADR-003-refuge-scenes.md)).

**2026-12-04: R-0044 is done; R-0054 (physical-model instruments) is
accepted and in implementation** after the owner judged the trench demo's oscillator orchestra
not faithful ([ADR-004](docs/adr/ADR-004-physical-modelling.md)).
The paragraphs below record the rap-era focus as it stood before the pivot.

**M1, M2, and M3 are complete and merged to `main`.** The Easy Mode loop is end to
end: hum → riff (R-0005–R-0008), beat builder (R-0009), and a Tauri studio shell
(R-0013) that records, shows what it heard, plays the loop, drives the smooth↔tense
and sparse↔busy sliders, and **saves the session + exports a WAV** (R-0010–R-0012).

**M4 (influence models) is underway** — the per-song model registry (R-0014),
reference-audio feature extraction (R-0015), and on-device DDSP timbre training
(R-0016, the first candle integration) are merged. Timbre transfer (R-0017) and the
model-biased beat builder (R-0018) remain.

**M7's core is real: a text description now becomes audio.** `R-0025` parses a
prompt into an inspectable `MusicalIntent` (a deterministic whole-word scanner,
plus an optional local candle LM behind the `llm` feature that falls back to it on
any failure); `R-0026` turns that intent into a `SoundPlan` via a data-driven genre
preset table (corrido/tumbado, trap, metal, neutral free); `R-0027` renders the
plan — a Euclidean beat plus a melody that walks the harmonic grid by ratio
complexity — into a playable, exportable WAV. The owner's reference prompt plans as
135 BPM, 6/8, snare on beat 3, saturated hats, using 7:4 and 13:8 for tension.

Next in M7: the engine capabilities the prompts already ask for but the engine
cannot yet honour — an 808 bass (R-0033, in review: architect-approved, QA PASS),
a reverb/EQ chain (R-0034), and a true non-4/4 beat clock (R-0035) — then the
describe-prompt UI (R-0029) and per-instrument prompts (R-0032). After R-0033 the
owner asked for a studio view (tracks you can drag, the mic at the centre, a
genre picker) and genre cards for tumbado, sierreño, norteño, tríos and blues
(research in [`docs/genres.md`](docs/genres.md), #78).

**M8 (the instrument) is the owner's current priority**, in the order they chose
("cadena del instrumento"): pitch shift (R-0038) is merged — architect-reviewed
and QA-signed-off — and unblocks the sampler (R-0039), which is next. The scale library (R-0037) became specifiable once the owner superseded
the founding "no scales, no note names" rule — a scale here is a *named ratio
set*, surfaced feel-first. M5 (rap copilot) and M6 (Advanced Mode) follow.
