# SPEC-0064 — 3-D faceted asteroids: `gooz-facets-wasm` and the ship

- **Status:** Accepted
- **Realizes:** R-0064
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-09
- **Depends on:** SPEC-0062, SPEC-0055 (the wasm bridge pattern), ADR-005
- **Module(s):** `crates/gooz-facets-wasm` (new), `demos/escenas/nave.js`, `demos/escenas/build.sh`, `.github/workflows/ci.yml`

## 1. Motivation

R-0064 puts motoreel's low-poly rocks in the ship's window. This spec does
three things:

- names the crate and its export contract;
- states the banding rule that keeps tones stable;
- says how `nave.js` hands its asteroids over without changing anything
  else.

## 2. Design

### The crate: `crates/gooz-facets-wasm`

It is a leaf `cdylib` + `rlib`, like `gooz-physical-wasm`. Its normal
dependencies are exactly two (ADR-005 §2):

```toml
motoreel = { git = "https://github.com/westerngazoo/motoreel", rev = "ce1fe01…", default-features = false }
garust   = { git = "https://github.com/westerngazoo/garust",   rev = "5aae4a9…" }   # = motoreel's own pin
```

| File | One-sentence purpose |
|------|----------------------|
| `asteroid.rs` | Pure: the seeded rock, a mesh of 42 vertices and 80 faces |
| `bands.rs` | Pure: the fixed tone cuts and a face's band |
| `field.rs` | Pure: slots of posed rocks in a motoreel scene, in; ordered, shaded polygons in canvas pixels, out |
| `lib.rs` | The `gf_*` exports: one `Field` in a thread-local, codes instead of panics |

### The rock (AC1)

1. Start from the icosahedron (Kahler 2009).
2. Subdivide each triangle into four, pushing the midpoints onto the unit
   sphere: 42 vertices, 80 faces.
3. Scale each axis by `0.7 + 0.4u`.
4. Scale each vertex radially by `1 + 0.36(u − ½)`, which is ±18 %.

The `u` values come from SplitMix64 (Vigna) seeded by the rock's seed. The
radius is the caller's `R`.

The material is a five-tone ramp:

- **grey:** the stops of R-0062's `drawAsteroid`, from `#0a0908` to
  `rgb(190,170,140)`;
- **amber:** the same ramp pushed toward the cabin lamp.

When `seed mod 3 = 0` the rock is amber.

### Projection (AC2)

The scene's frame has `X` to the right, `Y` down (canvas) and `z` as the
distance ahead. motoreel's view frame looks down −z with +y up. A pose
therefore enters motoreel as the motor:

    M = T(X, −Y, −z) · R(q)

The camera is motoreel's pinhole with focal 1 at the identity. An image
point `(u, v)` lands on the canvas at `(cx + u·s, cy − v·s)`. With
`s = 1.3 × 210` and `(cx, cy) = (640, 268)`, a centre maps to
`CX + X/z·F`, exactly as R-0062 projects. The rotation `q` is a quaternion
in motoreel's view frame. It is normalised on entry, and a zero `q` means
no rotation.

### Banding: fixed cuts (AC3, AC4)

Each face's light value is motoreel's `lambert(n, l)`:

    lit = n·l / (|n| |l|)

The normal `n` is turned to face the eye. The light points toward the
upper left and slightly toward the viewer: `l = (−0.62, 0.5, 0.6)`. That
is R-0062's `LIGHT = (−0.62, −0.5)` with y flipped.

**The cuts.** motoreel's «Facetas» would cut `lit` at the batch's
quantiles. That couples every face to every other object, which is the jump
ADR-005 measured. Here, the cuts are rf-marca's equal-population cuts
(`cuantizar`: sort, `cut_k = v[len·k / 5]`). They are taken **once**, at
`init`, from one reference rock:

- seed 7, radius 1, at `z = 8`;
- 64 orientations;
- under the same light.

**The band and tone.** A face's band is the number of cuts at or below its
`lit`, from 0 to 4. Its tone is `Faceted::tone(material, band)`. A face's
band is then a function of its own normal alone, so AC4 holds by
construction. For a single rock, the look stays as close as possible to
«Facetas»: equal population on average.

### The field (AC5, AC6)

- **Slots.** `slots ≤ 64` slots, each empty or holding one rock. The
  motoreel `Scene` holds only the occupied slots' objects, and
  `slot_of[object]` maps back.
  - `spawn` adds the slot's object, or replaces it if the slot is occupied.
  - `clear` swap-removes it.
- **Poses.** A buffer of `slots × 8` `f64`, written by JavaScript before
  each render: `X, Y, z, qw, qx, qy, qz, fade`.
- **A hidden rock.** It is posed at `T(0, 0, +10)`, behind the eye, where
  motoreel's projection culls every face (its R-0002). This happens when:
  - `fade ≤ 0`;
  - any field of the pose is non-finite.
- **Fade.** Clamped to `[0, 1]`.
- **Render.**
  - `Scene::surfaces(0)` gives one depth group, far to near (motoreel
    SPEC-0018: separating planes between objects, max depth within one).
  - For each surface, take its object from `id >> 32`, then its slot and
    fade.
  - Write `k, r, g, b, a`, then `k` points `x, y` in canvas pixels, where
    `a = material opacity × fade`.
- **Faces at the eye's plane.** A face with a vertex at or behind the
  eye's plane is dropped whole by motoreel. So `k` is always 3 and every
  coordinate is finite.
- **Buffer size.** The polygon buffer is reserved at `init` for
  `slots × 80 × 11` floats and never grows.

### Export contract

```
gf_init(slots: u32, cx: f64, cy: f64, scale: f64) -> i32   0 | ALREADY_INITIALISED | BAD_COUNT | BAD_VIEW
gf_spawn(slot: u32, seed: u32, radius: f64) -> i32          0 | NOT_INITIALISED | NO_SUCH_SLOT | BAD_RADIUS
gf_clear(slot: u32) -> i32                                  0 | NOT_INITIALISED | NO_SUCH_SLOT
gf_poses() -> *mut f64                                      null before init; stable for the module's life
gf_render() -> i32                                          polygon count | NOT_INITIALISED
gf_polygons() -> *const f32                                 null before init; stable
gf_polygons_len() -> u32                                    f32s written by the last render
```

The codes are:

| Code | Name |
|---:|---|
| −1 | `NOT_INITIALISED` |
| −2 | `ALREADY_INITIALISED` |
| −3 | `BAD_COUNT` |
| −4 | `BAD_VIEW` |
| −5 | `NO_SUCH_SLOT` |
| −6 | `BAD_RADIUS` |
| −7 | `INTERNAL`: a built-in constant (the light, the reference rock, the finish) failed validation; it cannot happen, and the tests show it does not |

`BAD_RADIUS` means the radius is not finite or not in `(0, 1000]`. No
export takes a pointer from JavaScript, so there is no `unsafe` beyond
`#[unsafe(no_mangle)]`, whose SAFETY note is the `gf_` prefix.

### The ship (`nave.js`, AC7)

1. **The module.**
   - `const FACETS_B64 = "__GOOZ_FACETS_B64__";` holds it.
   - When a placeholder remains, or `?flat=1` is set, the scene keeps the
     flat drawing.
   - Otherwise it calls `WebAssembly.instantiate` (async) and then
     `gf_init(64, CX, CY, FOCAL·1.3)`.
   - Until that resolves, and if it fails, the flat drawing is used.
2. **Spawn.**
   - `spawnAsteroid` draws its random numbers exactly as today. It then
     takes a seed and a spin axis from a separate generator (`rng(64)`), so
     the scene's `rand()` sequence is the one it was before. In 3-D or
     flat, every asteroid spawns at the same time, place and speed.
   - When 3-D is ready, it takes a free slot and calls
     `gf_spawn(slot, seed, R)`.
   - The removal point (`z < 0.4`) calls `gf_clear` and frees the slot.
   - If the pool is full, the asteroid is drawn flat.
3. **Draw.** In `drawWorld`, the sorted flat loop becomes:
   - when 3-D is ready, write every slotted asteroid's pose, call
     `gf_render`, and fill each polygon;
   - draw any asteroid without a slot flat.

   The pose is:
   - the rotation is the angle `rot + spin·(t − t0)` around the asteroid's
     axis;
   - `fade = min(1, (32 − z)/6)`;
   - `fade = 0` below the flat path's 0.6 px size cut.

   Each polygon is filled, then stroked 1 px in its own colour (the
   hairline rule of «Facetas»).
4. **Everything else is untouched:**
   - `tickOutside`'s timing, sound and log;
   - the radar;
   - the debug hooks, which gain `facets()`: `"3d"`, `"flat"` or the
     error.

### `build.sh`

- It also builds `gooz-facets-wasm` and checks its exports against the
  list above.
- When a scene contains `"__GOOZ_FACETS_B64__"`, exactly once, it replaces
  it with the base64 module.
- Pages without the marker are written exactly as before.

### CI

The wasm step also builds `gooz-facets-wasm` for `wasm32-unknown-unknown`.

## 3. Code outline

```rust
// field.rs
pub const MAX_SLOTS: usize = 64;
pub const POSE_STRIDE: usize = 8; // X, Y, z, qw, qx, qy, qz, fade

pub struct Field {
    scene: Scene,                    // occupied slots only
    slot_of: Vec<usize>,             // object index → slot
    object_of: Vec<Option<usize>>,   // slot → object index
    cuts: Cuts,
    finish: Faceted,                 // for `tone` only
    light: Light,
    view: Viewport,
    poses: Vec<f64>,
    out: Vec<f32>,
}

impl Field {
    pub fn new(slots: usize, view: Viewport) -> Result<Field, i32>;
    pub fn spawn(&mut self, slot: usize, seed: u64, radius: f64) -> Result<(), i32>;
    pub fn clear(&mut self, slot: usize) -> Result<(), i32>;
    pub fn poses_mut(&mut self) -> &mut [f64];
    pub fn render(&mut self) -> usize;          // polygons written
    pub fn out(&self) -> &[f32];
}

// bands.rs
pub struct Cuts([f64; BANDS - 1]);
impl Cuts {
    pub fn reference(light: Light) -> Result<Cuts, MeshError>;
    pub fn band(&self, lit: f64) -> usize;      // # cuts ≤ lit
}
```

## 4. Non-goals

- The dinosaurs, comets and the planet in 3-D.
- WebGL.
- OBJ assets.
- Any change to `engine.html`.
- Per-frame allocation limits. This is the main thread, not the audio
  callback; R2 does not apply. The polygon buffer itself never grows.

## 5. Open questions

1. **The phone budget.** It comes from the owner's run of the spike page
   (ADR-005 open question 1).
2. **The amber share** (R-0064 §5.2): settled, one in three.

## 6. Acceptance criteria → tests

| AC | Test |
|----|------|
| AC1 | `asteroid::tests` cover counts, outward faces over 1 000 seeds, valid meshes and determinism. `ac1_*` covers same seed same rock, different seeds different rocks, and one amber in three |
| AC2 | `ac2_centre_and_size_match_the_flat_projection`: polygon vertices' centroid within 0.2·R·F/z of `CX + X/z·F`; extent within the squash and jitter bounds |
| AC3 | `ac3_upper_left_faces_are_lighter` |
| AC4 | `ac4_another_rock_changes_no_tone`: rock A alone, then with B entering, moving and leaving; A's colours are identical every time. `ac4_batch_quantiles_would_have_changed_them` is the control: motoreel's `quantize` over the same batches does change some of A's bands |
| AC5 | `ac5_nearer_is_painted_last`, `ac5_fade_scales_alpha`, `ac5_behind_the_eye_draws_nothing`, `ac5_crossing_the_eye_plane_stays_finite` |
| AC6 | `ac6_*` tests on the exports: before init, double init, bad slots/views/radii, a NaN pose, a zero quaternion. A NaN pose hides that rock and leaves the others drawn |
| AC7 | Browser run with `?debug=1`: `__scene.facets() === "3d"`; screenshots of 3-D asteroids; `?flat=1` draws flat; trench/cave `dist/` pages byte-identical to a build from `main`; build.sh's export check |
| AC8 | Browser run: the timing of the asteroid draw (`gf_render` plus the fills) with 12 forced asteroids, p95 ≤ 2 ms on desktop Chrome |

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-09 | Fixed cuts from a reference rock instead of batch quantiles | Measured jumps at 1–4 rocks (ADR-005 §3); no motoreel change needed |
| 2026-12-09 | Pose in the scene's own frame (`Y` down, `z` ahead) | `nave.js` passes its numbers through unchanged; the flip lives in one Rust function |

## Changelog

- 2026-12-09 — created as Draft.
