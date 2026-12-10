//! WebAssembly bridge: motoreel's faceted 3-D rocks for the refuge scenes
//! (R-0064 / SPEC-0064, ADR-005).
//!
//! Plain `extern "C"` exports, no `wasm-bindgen`, in the shape of
//! `gooz-physical-wasm`: one [`Field`] per module instance lives in a
//! thread-local, no export takes a pointer from JavaScript, and none needs
//! `unsafe` code. JavaScript writes poses through [`gf_poses`] and reads
//! polygons through [`gf_polygons`]: both point into WebAssembly memory, at
//! buffers [`gf_init`] allocates and nothing moves afterwards. The layouts
//! are documented in [`field`].
//!
//! Every export returns 0 (or a non-negative value) on success and a
//! negative code from [`code`] on failure, mirrored in `nave.js`. Nothing
//! panics across the boundary.

pub mod asteroid;
pub mod bands;
pub mod field;

use std::cell::RefCell;

pub use field::{Field, MAX_SLOTS, POSE_STRIDE, Viewport, code};

thread_local! {
    static FIELD: RefCell<Option<Field>> = const { RefCell::new(None) };
}

fn with_field<T>(f: impl FnOnce(&mut Field) -> Result<T, i32>) -> Result<T, i32> {
    FIELD.with_borrow_mut(|slot| match slot {
        Some(field) => f(field),
        None => Err(code::NOT_INITIALISED),
    })
}

fn status(r: Result<(), i32>) -> i32 {
    r.err().unwrap_or(0)
}

// The exports below use `#[unsafe(no_mangle)]` (edition 2024 marks unmangled
// symbols unsafe because two of them could collide). SAFETY: every name is
// prefixed `gf_` and defined once in this crate, which is a leaf `cdylib`.

/// Creates the field: `slots` empty slots drawn at canvas `(cx, cy)` with
/// `scale` pixels per image unit. Call once, at setup (allocates). Returns
/// 0, `ALREADY_INITIALISED`, `BAD_COUNT` or `BAD_VIEW`.
#[unsafe(no_mangle)]
pub extern "C" fn gf_init(slots: u32, cx: f64, cy: f64, scale: f64) -> i32 {
    FIELD.with_borrow_mut(|slot| {
        if slot.is_some() {
            return code::ALREADY_INITIALISED;
        }
        match Field::new(slots as usize, Viewport { cx, cy, scale }) {
            Ok(field) => {
                *slot = Some(field);
                0
            }
            Err(c) => c,
        }
    })
}

/// Puts rock `seed` of `radius` world units in `slot`, replacing any rock
/// there (allocates one mesh). Returns 0, `NOT_INITIALISED`, `NO_SUCH_SLOT`
/// or `BAD_RADIUS`; a rejected call changes nothing.
#[unsafe(no_mangle)]
pub extern "C" fn gf_spawn(slot: u32, seed: u32, radius: f64) -> i32 {
    status(with_field(|f| {
        f.spawn(slot as usize, u64::from(seed), radius)
    }))
}

/// Empties `slot`. Returns 0, `NOT_INITIALISED` or `NO_SUCH_SLOT`.
#[unsafe(no_mangle)]
pub extern "C" fn gf_clear(slot: u32) -> i32 {
    status(with_field(|f| f.clear(slot as usize)))
}

/// Start of the pose buffer (`slots × 8` `f64`; null before `gf_init`).
/// Stable for the module's life.
#[unsafe(no_mangle)]
pub extern "C" fn gf_poses() -> *mut f64 {
    with_field(|f| Ok(f.poses_ptr())).unwrap_or(std::ptr::null_mut())
}

/// Renders every occupied slot from its pose. Returns the polygon count or
/// `NOT_INITIALISED`.
#[unsafe(no_mangle)]
pub extern "C" fn gf_render() -> i32 {
    match with_field(|f| Ok(f.render())) {
        // At most MAX_SLOTS × 80 polygons: far below i32::MAX.
        Ok(n) => n as i32,
        Err(c) => c,
    }
}

/// Start of the polygon buffer (null before `gf_init`). Stable for the
/// module's life; valid up to [`gf_polygons_len`].
#[unsafe(no_mangle)]
pub extern "C" fn gf_polygons() -> *const f32 {
    with_field(|f| Ok(f.out_ptr())).unwrap_or(std::ptr::null())
}

/// `f32`s written by the last `gf_render` (0 before `gf_init`).
#[unsafe(no_mangle)]
pub extern "C" fn gf_polygons_len() -> u32 {
    // At most MAX_SLOTS × 80 × 11 floats: far below u32::MAX.
    with_field(|f| Ok(f.out().len() as u32)).unwrap_or(0)
}

/// Copies the last render's polygons into a new vector (host-side reader
/// for tests; not exported). Empty before `gf_init`.
#[must_use]
pub fn polygons() -> Vec<f32> {
    with_field(|f| Ok(f.out().to_vec())).unwrap_or_default()
}

/// Writes `pose` into `slot`'s pose (host-side writer for tests; not
/// exported). Returns 0, `NOT_INITIALISED` or `NO_SUCH_SLOT`.
pub fn set_pose(slot: usize, pose: [f64; POSE_STRIDE]) -> i32 {
    status(with_field(|f| {
        f.poses_mut()
            .get_mut(slot * POSE_STRIDE..(slot + 1) * POSE_STRIDE)
            .ok_or(code::NO_SUCH_SLOT)?
            .copy_from_slice(&pose);
        Ok(())
    }))
}
