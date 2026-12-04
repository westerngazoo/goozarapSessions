# SPEC-0055 — Physical instruments in the browser: WASM bridge

- **Status:** Accepted — owner took R-0055's recommendations on 2026-12-04
- **Realizes:** R-0055
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-04
- **Depends on:** SPEC-0054 (`gooz-physical`)
- **Module(s):** `crates/gooz-physical` (`phrase.rs`: a note queue and live
  voices); new crate `crates/gooz-physical-wasm` (`lib.rs`, `engine.rs`,
  `js/worklet.js`); `demos/trinchera/` (page, build script, recorder script)

## 1. Motivation

Realize R-0055: run R-0054's instruments live in the trench demo, from
the same Rust code, compiled to WebAssembly and driven from an
`AudioWorkletProcessor`, with notes scheduled ahead by the page.

## 2. Design

### Live voices in `gooz-physical`

Today a voice is built from a whole phrase. A live voice is built empty
and receives notes over time. Both use **one code path**: the
`Performer` reads segments from a fixed-capacity **note queue** (a ring
of `Segment`s allocated at construction).

```rust
impl BowedString {
    /// An empty voice that plays forever; notes arrive with `schedule`.
    pub fn live(params: &BowedParams, sample_rate: u32, capacity: usize) -> Result<BowedString, PhysicalError>;
    /// Queues one note. Validated against the instrument's range and the
    /// previously queued note; never allocates.
    pub fn schedule(&mut self, note: &Note) -> Result<(), PhysicalError>;
}
// Same for Clarinet. Phrase constructors push every note into a queue
// sized to the phrase, so the offline path is the live path (AC1).
```

- **Validation of a scheduled note**: finite fields, ratio, range,
  timing (`start ≥ 0`, `duration > 0`), dynamics, glide, then:
  `start ≥` the previous queued note's end (else `Overlap`), `start ≥`
  the voice's current time (else the new `Late { start, now }`), and room
  in the queue (else the new `QueueFull`). A rejected note changes
  nothing.
- **Legato is decided when it matters.** A note is legato if it starts
  within 1 ms of the previous note's end (as in SPEC-0054). Whether to
  lift the bow at a note's end is decided **at that end frame**, from
  what is queued then. The page schedules 0.6 s ahead, so a legato
  successor is always queued in time; if it is not, the bow lifts, which
  is the honest outcome.
- **A live voice never ends**: `total_frames` is `u64::MAX`, `fill`
  always fills the whole block, and with nothing to play the output is
  exact zeros once the string or bore has rung out.
- Consumed segments leave the ring, so a voice can play for hours with a
  capacity of 64.

### The bridge crate `gooz-physical-wasm`

A `cdylib` (and `rlib`, for host tests) depending only on `gooz-physical`.
**No `wasm-bindgen`, no `unsafe`**: the engine lives in a `thread_local!`
`RefCell` (one per WebAssembly instance; an `AudioWorkletProcessor` owns
its instance), and JavaScript reads the output through a pointer to a
buffer allocated once at `gp_init` and never moved.

| Export | Contract |
|--------|----------|
| `gp_init(sample_rate: u32) -> i32` | Creates the engine (output buffer of 8 voices × 128 frames). 0, or an error code. Call once, before the worklet starts rendering. |
| `gp_add_voice(kind: u32) -> i32` | Adds a live voice: 0 violin, 1 cello, 2 contrabass, 3 clarinet, with their default params and a 64-note queue. Returns its index (0–7) or an error code. Allocates: setup only. |
| `gp_schedule(voice: u32, hz: f64, start_secs: f64, duration_secs: f64, dynamics: f64, glide_secs: f64) -> i32` | Queues a note on a voice, times in seconds since `gp_init`. 0, or an error code. Never allocates. |
| `gp_render(frames: u32) -> i32` | Renders `frames ≤ 128` for every voice into the output buffer. 0, or an error code. Never allocates. |
| `gp_output() -> *const f32` | Start of the output buffer: voice `v`'s block is at `v × 128`. Stable for the engine's life. |
| `gp_now() -> f64` | Seconds rendered so far. |

Error codes (negative `i32`): −1 not initialised, −2 already initialised,
−3 invalid sample rate, −4 no such voice / too many voices, −5 unknown
kind, −6 frames > 128, and −10… for `PhysicalError` variants
(−10 non-finite, −11 pitch out of range, −12 bad timing, −13 overlap,
−14 late, −15 queue full, −16 dynamics, −17 glide, −18 ratio). The table
lives in the crate docs and in `worklet.js`.

### The worklet (`js/worklet.js`)

The page compiles the module on the main thread
(`WebAssembly.compile(bytes)`) and passes the compiled `Module` to the
processor in `processorOptions` (modules are structured-cloneable to a
worklet); the processor instantiates it synchronously, calls `gp_init`
and `gp_add_voice` for each requested voice, and keeps a `Float32Array`
view on the output buffer. Per quantum: `gp_render(128)`, then copy voice
`v`'s block to output `v` (one mono output per voice). Notes arrive as
`port` messages `{voice, hz, start, duration, dynamics, glide}` with
`start` in **AudioContext time**; the processor converts with the
`currentTime` it saw on its first quantum. Errors go back through the
port and are logged by the page; they never throw inside `process`.

### The demo (`demos/trinchera/`)

- `trinchera.html` — the page, moved from the owner's session folder,
  with a placeholder where the build injects the base64 WASM and the
  worklet source.
- `build.sh` — builds the bridge for `wasm32-unknown-unknown --release`,
  checks the module's exports (with Node, if present), inlines module and
  worklet into `dist/trinchera.html` (git-ignored). The worklet is loaded
  from a `Blob` URL and the module from the inlined bytes, so the page
  works from `file://` and from the artifact link.
- `grabar-video.sh` — the unattended recorder, moved alongside.
- The instrument library gains **Violín (físico)**, **Cello (físico)**,
  **Contrabajo (físico)** and **Clarinete (físico)**: the melody uses one
  voice, the pad four (one per chord tone, scheduled legato bar to bar),
  the bass one. The Orquesta preset uses them; without WebAssembly or
  `AudioWorklet` the page falls back to the oscillator voices and says so.
- Physical voices are scheduled with durations that touch (legato) where
  the oscillator voices overlapped, because a monophonic voice rejects
  overlaps.

### Amendments from the implementation (2026-12-04)

1. **`#[unsafe(no_mangle)]`.** Edition 2024 marks unmangled exports as an
   unsafe attribute (two symbols could collide). There is still no
   `unsafe` block and no pointer dereference in Rust; each export carries
   a SAFETY note: every name is `gp_`-prefixed and defined once in a leaf
   `cdylib`.
2. **Ring-out gate in `gooz-physical`.** A finished note decays
   exponentially and would leave tiny non-zero samples for minutes (a
   contrabass at 41 Hz needs ~50 s to reach `f32` zero). After 4096
   samples below 10⁻⁹ with no bow or breath, a voice outputs exact zeros
   until the next note (AC4). It runs in both paths, so AC1 still holds.
3. **Worklet warm-up.** V8 compiles the module in tiers; measured in Node,
   the first optimising compile stalls one render call for ~70 ms. The
   processor renders one silent second in its constructor and offsets
   note times by that engine time.
4. **AC3 measured in Node (same V8, same module), not in the worklet.**
   `performance` is not exposed in `AudioWorkletGlobalScope`. Eight
   sustained voices over 30 s: mean 267 µs per 128-frame quantum (10 % of
   the 2.67 ms budget); the rare 1–3 ms outliers fall at random times,
   not on note onsets (host jitter on a busy machine).
5. **Secure context.** `AudioWorklet` exists only in secure contexts:
   `file://` and `https://` qualify, a `data:` page does not. In such a
   page the demo falls back to its oscillator voices and says so (the
   in-app preview loads local files as `data:`; the browser smoke run used
   a localhost server instead).
6. **AC6 tolerance.** The Fourier view reads a vibrating instrument, so
   its peak can sit up to the vibrato depth (±15 cents for strings) from
   the scheduled pitch at any instant; measured: violin 330.3 Hz for 330,
   strings 219.4 and 220.2 Hz for 220, contrabass 54.8 and 55.0 Hz for 55.
7. **Two presets.** Orquesta: physical violin melody, strings pad and
   contrabass (piano keeps the Alberti). New "Cámara": physical clarinet
   melody, cello Alberti, strings pad and contrabass. Physical voices are
   offered only in their role.

## 3. Code outline

```rust
// crates/gooz-physical-wasm/src/lib.rs
thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
}

#[unsafe(no_mangle)]
pub extern "C" fn gp_render(frames: u32) -> i32 {
    ENGINE.with_borrow_mut(|e| match e {
        Some(engine) => engine.render(frames),
        None => ERR_NOT_INITIALISED,
    })
}
```

## 4. Non-goals

New instruments, Web MIDI, SIMD, worklet threads, the Tauri shell.

## 5. Open questions

None; R-0055 §5 settled at its recommendations on 2026-12-04.

## 6. Acceptance criteria mapping

- **AC1** → `gooz-physical`: the blues motif scheduled note by note into
  `live` voices, rendered in 128-frame blocks, equals the phrase render
  sample for sample (violin and clarinet), over the phrase's length.
  Bridge: the same through `gp_schedule`/`gp_render`/`gp_output` on the
  host.
- **AC2** → one test per scheduling error (overlap, late, queue full,
  range, non-finite) in Rust and as error codes through the bridge, each
  followed by a check that the voice still renders its earlier notes.
- **AC3** → the counting-allocator test schedules and renders after
  setup with zero allocations; the browser smoke run logs the mean and
  worst `process` time over 30 s with four voices.
- **AC4** → an idle live voice renders 10 s of exact zeros; after one
  note plus its tail it is back to exact zeros; outputs finite and in
  `(−1, 1)`.
- **AC5** → CI builds the bridge for `wasm32-unknown-unknown --release`;
  `build.sh` lists the exports and fails on any undocumented one.
- **AC6** → browser smoke run in the preview: page from `file://`, no
  console errors, the Fourier view's measured fundamentals for the
  physical violin match the scheduled ratios within 5 cents; a 30 s
  recording contains the physical voices.
- **AC7** → docs on every export; four gates green; listening run.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | One code path: phrases are live voices with a pre-filled queue | Two paths would let the browser drift from the offline renders; AC1 pins them equal. |
| 2026-12-04 | Lift-the-bow decided at the note's end frame | Notes arrive incrementally; the page's 0.6 s lookahead makes legato successors arrive in time. |
| 2026-12-04 | Compile on the main thread, instantiate in the worklet | Avoids synchronous compilation limits and `fetch` (which `file://` blocks). |

## Changelog

- 2026-12-04 — created as Draft.
- 2026-12-04 — accepted with R-0055.
- 2026-12-04 — amended from the implementation (§Amendments).
- 2026-12-04 — AC7 signed off: owner's listening verdict in the demo is "Bien".
