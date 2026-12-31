# SPEC-0071 — Cockpit controls: design, architecture and patterns

- **Status:** Draft
- **Realizes:** R-0071
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-17
- **Depends on:** SPEC-0061, SPEC-0066, SPEC-0069, SPEC-0070
- **Module(s):** `demos/escenas/cockpit/` (new), `demos/escenas/engine.html`, `build.sh`; the scene files declare modules
- **Mockup:** `mockups/0071-cabina.html` (static, nothing sounds)

This is the engineering document for the redesign: the visual design, the
architecture, and the patterns used and why.

## 1. Visual design

- **Metaphor.** A ship's console under a viewport. One dark hull colour, two
  light colours with a fixed meaning: **amber** = a level or a thing you
  trigger, **cyan** = the selected option, green = a value on a scale, red only
  for removal and recording. Colour is never the only cue (selected buttons
  also carry `aria-pressed` and a thicker border).
- **Grouping by task.** Three always-visible modules (Mezcla, Música, Tiempo),
  one tabbed bay for the rest (Instrumentos, Fourier, Grabar, Afuera). The
  scene's viewport stays above the fold.
- **Progressive disclosure.** A control appears only where it applies (style,
  energy, kick under «Estudio»).
- **Direct manipulation.** A master knob, vertical faders and 5-step bars
  replace selects and bare sliders; a value is shown next to its control.
- **Constraints kept from the focus scene.** No motion that was not asked for:
  glows are static, transitions ≤ 150 ms, and `prefers-reduced-motion` removes
  them. Targets are ≥ 40 px.

## 2. Architecture

```
scene file (SCENE.modules)  ─┐
                             ├─► cockpit/ (pure)        ─► DOM view (thin)
engine.html (audio, canvas) ─┘     state · schema · store      render + events
                                          │
                                   controls changed ──► engine setters (existing)
```

- **One concern per file** (`build.sh` concatenates them into the page, as it
  does for the scene and the pieces, so every page still works from `file://`):
  - `cockpit/schema.js` — pure: a control's declaration (id, kind, range,
    default, label) and the validation of a value against it.
  - `cockpit/state.js` — pure: the single source of truth, `get`, `set`,
    `snapshot`, `restore`, and `subscribe`.
  - `cockpit/store.js` — the only code that touches `localStorage` (named
    configurations); injected, so tests use an in-memory one.
  - `cockpit/view.js` — the DOM: renders modules from declarations, wires
    events to `state.set`, reflects state back.
- **Pure core, imperative shell** (Gary Bernhardt, *Boundaries*, 2012): `schema`
  and `state` have no DOM and no audio and run under `node --test`, like the
  piece parser. The view and the engine are the shell.
- **The scene declares, the cockpit renders.** `SCENE.modules` lists controls
  as data; a scene adds no HTML. This extends the existing scene contract
  (SPEC-0061) rather than replacing it, and keeps the five scenes on one deck.
- **Existing engine setters stay.** The cockpit calls the functions the old
  panel called, so audio and drawing are unchanged (AC7); the old DOM ids that
  scenes and the debug hooks use are kept as hidden aliases during migration.

## 3. Patterns, and why

| Pattern | Where | Why |
|---|---|---|
| **Single source of truth** (state container) | `state.js` | One place knows every value; the view and the saved configs both read it. Redux/Elm-style, without a library. |
| **Observer** (`subscribe`) | state → view and engine | The view and the engine react to changes; neither polls. |
| **Memento** (`snapshot`/`restore`) | named configurations | A configuration *is* a snapshot of the state; restoring it replays it through `set`, so every engine setter runs (no second code path). |
| **Data-driven UI** (declarative schema) | `schema.js`, `SCENE.modules` | Adding a control is a data change; the same declaration validates input, renders the control and names it for assistive tech. |
| **Strategy** | scenes (`SCENE.*` hooks) | Existing: each scene is a strategy plugged into one engine (SPEC-0061). |
| **Adapter / FFI boundary** | `gooz-study-wasm` (`gs_loop`) | A plain C ABI over a pure Rust core (SPEC-0069): the page never sees Rust types. |
| **Typed state machines** | Rust enums `StudyStyle`, `KickLevel` (`#[non_exhaustive]`); JS: an explicit `mode` enum | A value that can only be one of N things; a new variant is a compile or schema error, not a stray string. |
| **Table over control flow** | `style.rs` shapes and ranges | A style is data the renderer reads (SPEC-0070). |

Not used, on purpose: a UI framework (the pages must stay one self-contained
file that works from `file://`), a global event bus (one `subscribe` is
enough), classes with inheritance (plain functions and data).

## 3b. Melody presets and the Avanzado drawer

- A **preset is data**: `{ id, name, bpm, scale, phrases, instrumentByRole, attackMs }`
  in a table, validated by the same schema as the controls. The eight archetypes
  of `docs/research-calm-music.md` are the first rows (Nana lenta, Piano nocturno,
  Pulso de estudio, Pad estático, Campanillas lentas, Respiración, Ruido suave,
  Silencio con eventos raros). The existing `SCENE.melody` hook already takes
  fixed phrases (SPEC-0067); presets feed it.
- Choosing a preset sets its values through `state.set`; the **Avanzado** drawer
  shows the same values per role and lets the owner override any of them. A
  config saved with overrides restores them.
- **Safety defaults** are enforced in the engine, not only in the UI: minimum
  attack, minimum fade-in, a volume ceiling per scene (a config cannot exceed
  it), noise off by default and not offered in a baby preset, an optional sleep
  timer. A fixed notice states that this is not therapy.

## 4. Saved configurations (trust boundary)

`localStorage` is **untrusted input**: another page on the same origin, an old
version of this app or the user's own editing can leave anything there.

- Format: `{ v: 1, name, scene, values: { id: value } }`, one key per scene
  (`cockpit:<scene>:configs`), at most 24 configs, names ≤ 32 characters.
- `restore` validates **every value against the schema** (kind, range, allowed
  options) and applies only what passes; unknown ids and wrong types are
  dropped; an unparsable store is treated as empty and is never overwritten
  until the owner saves again. A config from a newer `v` is ignored, not guessed.
- Names are inserted as text (`textContent`), never as HTML.
- A saved config does **not** start audio and does not change the volume above
  a ceiling the scene declares (a config must never be a way to a sudden loud
  sound — the focus scene's one rule).

## 5. Rust side (what is already in place, and the rule for what follows)

- **Pure core, thin FFI**: `render()` is safe Rust that host tests call;
  `gs_loop`/`gs_error`/`gs_output` are the only exported symbols (checked by
  `build.sh`); the only `unsafe` is the pointer line each way.
- **No panics across the boundary**, no `unwrap` on a production path; every
  fallible step returns a typed `StudyError` / numeric code, documented.
- **Additive API, proven**: `study_loop` is bit-identical after R-0070, pinned
  by a fingerprint test taken *before* the change.
- **Determinism** (INV-2): same inputs, same samples; the seed is explicit.
- **Contracts**: every public item documents preconditions, errors and has a
  doc test for a valid call and a rejected one.
- Rule for next work: new sound features follow this shape; the page stays a
  consumer of a small, checked ABI.

## 6. Verification

1. `node --test` for `schema.js` and `state.js`: a valid set; a rejected one
   (out of range, wrong kind); snapshot → restore round trip; subscribers
   called once per change.
2. Adversarial store tests: corrupt JSON, a wrong type, an unknown id, a huge
   array, a name with markup, a newer `v`, a volume above the scene's ceiling.
3. Browser, silent: every old control has its cockpit counterpart (a table
   check), mode-dependent controls show and hide, save → reload → load gives
   the same state, delete removes it, no console errors, at desktop and phone
   width.
4. Keyboard: every control reachable by Tab, state exposed (`aria-pressed`,
   `aria-valuenow`).
5. The five pages still build; the audio setters are the old ones (a grep
   check in the spec results, not a claim).
6. The owner's verdict on the look and the feel.

## 7. Phases

0. **Phase 0 — the research** (done, `docs/research-calm-music.md`).
1. **Phase 1 — the mockup** (done, `mockups/0071-cabina.html`): approved by the owner or changed.
2. **Phase 2 — the core**: `schema.js`, `state.js`, `store.js` with their tests, no UI change.
3. **Phase 3 — the deck on foco**: the cockpit view and `SCENE.modules` for the focus scene, with «Mis configs».
4. **Phase 4 — melody presets and the Avanzado drawer**, with the safety defaults and their tests.
5. **Phase 5 — the other four scenes** move to the deck; the old panel is removed.

Each phase is its own PR of 100–400 lines.

## 8. Results

Phase 2 (2026-12-17): `demos/escenas/cockpit/{schema,state,store}.js` and `core.test.js`, 15 tests passing under `node --test`: valid and invalid values of each kind, malformed declarations, notify-once, unsubscribe, a throwing subscriber, snapshot/restore round trip, restore of unknown ids, wrong types and non-objects, the volume ceiling, store save/load/remove, name limits and the 24-config cap, corrupt JSON, a newer version, a huge list, bad entries skipped, and a throwing storage. `build.sh` runs them. No UI change yet (phase 3). Still not run: the browser checks (§6.3-4) and the owner's verdict.

Phase 3 (2026-12-17), the deck on the focus scene, checked silently in the browser (zero-gain destination, `?debug=1`): the deck mounts with three modules and five tabs and no page errors; each control drives its legacy element (mode → `#focoMus`, style, energy, volume); the Estudio-only controls show only in Estudio; save → chip → load restores mode, style and energy; a tampered store (markup in a name, an unknown mode, a master volume of 1) shows the name as text, rejects the bad values and clamps the volume to the 0.8 ceiling; at 375 px there is no horizontal overflow. Not checked: keyboard order by hand (native buttons and inputs, `aria-pressed`, labelled groups), screen-reader output, the owner's verdict. The old panel stays in the page, hidden, until phase 5.

Phase 4 (2026-12-29), melody presets and the Avanzado drawer: `cockpit/safety.js` (pure clamps: attack >= 50 ms, fade-in >= 10 s, volume ceiling 0.8, the not-therapy notice) and `cockpit/presets.js` (the eight archetypes as data, `validatePreset`, `presetControls`, `wirePresets` with the baby/no-noise rule), with `safety.test.js` and `presets.test.js` (valid table; invalid bpm, attack, noise, instrument, phrase shape, overlaps, scale; adversarial input; tampered restore). In the engine: a last-stage `startFade` raised over 10 s on every start and resume, a per-note attack gate for calm scenes (WebAudio instruments and the physical voices), and a tempo setter; the focus scene's master slider is capped at the ceiling. The deck shows the presets, the «Modo bebé» toggle (hides the noise buttons), the «Avanzado» drawer (an instrument per role, attack, tempo) and the notice. Checked silently in the browser (zero-gain destination, `?debug=1`): fade 0.146 at 2.5 s into the 10 s curve, attack 50 ms by default and 150 ms after «Nana lenta», baby mode hides the noise, a saved config with overrides restores them, a markup name stays text, a tampered config (attack 0, volume 1, unknown instrument and preset) is rejected or clamped, no page errors, no overflow at 375 px. Not checked: the sound itself (ear test is the owner's), the Estudio mode (rendered by the Rust loop, not gated), keyboard order by hand.

Phase 5 (2026-12-29), the other four scenes on the deck: `cockpit/refuge.js` declares the shared deck (Mezcla, Música, Escena, the five bay tabs) once and each scene passes its labels, its sleep label and its own button (nave: jump, agujero: crossing). Volume-like ranges carry a ceiling (music and outside 0.9, noise 0.6). The view also mirrors a legacy element's own change into the state (a bay tab changing the instrument set). Checked silently in the browser (zero-gain destination, `?debug=1`) on trinchera, cueva, nave and agujero (and foco again): the deck mounts with three modules and five tabs and no page errors; faders, noise, binaural, instrument set and the orchestra toggle drive their legacy elements; the legacy radio updates the deck; pause renames to "Seguir"; the scene button runs (jump click reaches `#warpBtn`, the crossing moves `crossAt`); save → load restores; a tampered store shows markup as text, clamps music to 0.9 and noise to 0.6 and ignores an unknown preset; at 375 px there is no horizontal overflow. The old `.panel` stays hidden, not removed: every control it held is reachable from the deck or the bay, but the engine still reads its mix inputs (`#vMusic`, `#vChaos`, `#vWall`, `#vNoise`, `#bin`, noise radios, `#pause`) as its source of values. Removing it means the engine reading the state instead, a separate change. Not checked: keyboard order by hand, screen-reader output, the owner's ear and look verdict.

## Changelog

- 2026-12-17 — Draft.
