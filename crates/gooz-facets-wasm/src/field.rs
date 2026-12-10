//! The field (R-0064 AC2, AC5; SPEC-0064 §2 "The field"): slots of posed
//! rocks in, ordered and shaded polygons in canvas pixels out.
//!
//! Buffer layouts, the whole JavaScript contract:
//! - **poses** (`f64`, [`POSE_STRIDE`] per slot): `X, Y, z, qw, qx, qy, qz,
//!   fade` in the scene's frame — `X` right, `Y` down, `z` the distance
//!   ahead, all in world units; `q` a rotation in motoreel's view frame
//!   (normalised here; zero means none); `fade` in `[0, 1]`.
//! - **polygons** (`f32`, far to near): per polygon `k, r, g, b, a`, then `k`
//!   points `x, y` in canvas pixels; `r g b` in 0–255, `a` in 0–1.

use garust::Motor3;
use motoreel::{Camera, Faceted, Light, Object, Scene, Seg, Track, lambert};

use crate::asteroid;
use crate::bands::{BANDS, Cuts};

/// Most slots a field holds.
pub const MAX_SLOTS: usize = 64;

/// `f64`s per pose: `X, Y, z, qw, qx, qy, qz, fade`.
pub const POSE_STRIDE: usize = 8;

/// The largest radius `spawn` accepts, in world units (the ship's are
/// 0.35–1.65).
pub const MAX_RADIUS: f64 = 1000.0;

/// The light, toward the upper left and a little toward the eye: R-0062's
/// `LIGHT = (−0.62, −0.5)` with canvas y flipped to motoreel's y-up.
pub const LIGHT: [f64; 3] = [-0.62, 0.5, 0.6];

/// Where a hidden rock is posed: behind the eye (which looks down −z), so
/// motoreel's projection culls every face (motoreel R-0002).
const HIDDEN_Z: f64 = 10.0;

/// `f32`s one triangle takes in the polygon buffer: header + three points.
const TRIANGLE_FLOATS: usize = 5 + 2 * 3;

/// Why a call failed; mirrored in `nave.js`.
pub mod code {
    /// No field yet (`gf_init` not called).
    pub const NOT_INITIALISED: i32 = -1;
    /// `gf_init` called twice.
    pub const ALREADY_INITIALISED: i32 = -2;
    /// `slots` is zero or above [`super::MAX_SLOTS`].
    pub const BAD_COUNT: i32 = -3;
    /// The canvas centre is not finite or the scale not finite and positive.
    pub const BAD_VIEW: i32 = -4;
    /// The slot is out of range.
    pub const NO_SUCH_SLOT: i32 = -5;
    /// The radius is not finite or not in `(0, MAX_RADIUS]`.
    pub const BAD_RADIUS: i32 = -6;
    /// A built-in constant failed validation (cannot happen; tested).
    pub const INTERNAL: i32 = -7;
}

/// Where image space lands on the canvas: `(cx + u·scale, cy − v·scale)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// Canvas x of the eye's axis.
    pub cx: f64,
    /// Canvas y of the eye's axis.
    pub cy: f64,
    /// Canvas pixels per image unit (the camera's focal length is 1).
    pub scale: f64,
}

/// Slots of rocks, their poses, and the polygons of the last render.
pub struct Field {
    /// The occupied slots' rocks only, in the order they were spawned.
    scene: Scene,
    /// Object index → slot.
    slot_of: Vec<usize>,
    /// Slot → object index.
    object_of: Vec<Option<usize>>,
    cuts: Cuts,
    /// Used for its tone lookup only (`Faceted::tone`).
    finish: Faceted,
    light: Light,
    view: Viewport,
    poses: Vec<f64>,
    out: Vec<f32>,
}

impl Field {
    /// A field of `slots` empty slots drawn into `view`. Allocates every
    /// buffer it will use: the polygon buffer never grows or moves.
    ///
    /// # Errors
    /// [`code::BAD_COUNT`] for `slots` outside `1..=MAX_SLOTS`,
    /// [`code::BAD_VIEW`] for a non-finite centre or a scale that is not
    /// finite and positive.
    pub fn new(slots: usize, view: Viewport) -> Result<Field, i32> {
        if slots == 0 || slots > MAX_SLOTS {
            return Err(code::BAD_COUNT);
        }
        if !(view.cx.is_finite() && view.cy.is_finite() && view.scale.is_finite())
            || view.scale <= 0.0
        {
            return Err(code::BAD_VIEW);
        }
        let light = Light::new(LIGHT).map_err(|_| code::INTERNAL)?;
        let cuts = Cuts::reference(&light).map_err(|_| code::INTERNAL)?;
        let finish = Faceted::new(BANDS, 0.0).map_err(|_| code::INTERNAL)?;
        let mut scene = Scene::new(1.0);
        scene.camera = Camera::pinhole(Motor3::identity(), 1.0);
        Ok(Field {
            scene,
            slot_of: Vec::with_capacity(slots),
            object_of: vec![None; slots],
            cuts,
            finish,
            light,
            view,
            poses: vec![0.0; slots * POSE_STRIDE],
            out: Vec::with_capacity(slots * asteroid::FACES * TRIANGLE_FLOATS),
        })
    }

    /// Puts rock `seed` of `radius` world units in `slot`, replacing the rock
    /// already there. Allocates (one mesh). The slot's pose is not touched.
    ///
    /// # Errors
    /// [`code::NO_SUCH_SLOT`], [`code::BAD_RADIUS`]; [`code::INTERNAL`] if
    /// the mesh failed validation (no seed does; tested over 1 000).
    pub fn spawn(&mut self, slot: usize, seed: u64, radius: f64) -> Result<(), i32> {
        let entry = *self.object_of.get(slot).ok_or(code::NO_SUCH_SLOT)?;
        if !(radius.is_finite() && radius > 0.0 && radius <= MAX_RADIUS) {
            return Err(code::BAD_RADIUS);
        }
        let rock = Object::mesh(asteroid::mesh(seed, radius).map_err(|_| code::INTERNAL)?);
        match entry {
            Some(i) => {
                if let Some(obj) = self.scene.objects.get_mut(i) {
                    *obj = rock;
                }
            }
            None => {
                self.object_of[slot] = Some(self.scene.objects.len());
                self.scene.add(rock);
                self.slot_of.push(slot);
            }
        }
        Ok(())
    }

    /// Empties `slot` (nothing happens if it is already empty).
    ///
    /// # Errors
    /// [`code::NO_SUCH_SLOT`].
    pub fn clear(&mut self, slot: usize) -> Result<(), i32> {
        let entry = self.object_of.get_mut(slot).ok_or(code::NO_SUCH_SLOT)?;
        let Some(i) = entry.take() else { return Ok(()) };
        if i < self.scene.objects.len() {
            self.scene.objects.swap_remove(i);
            self.slot_of.swap_remove(i);
            // The last object moved into `i`: point its slot there.
            if let Some(&moved) = self.slot_of.get(i) {
                self.object_of[moved] = Some(i);
            }
        }
        Ok(())
    }

    /// The pose buffer, `slots × POSE_STRIDE`; never moves.
    pub fn poses_mut(&mut self) -> &mut [f64] {
        &mut self.poses
    }

    /// Start of the pose buffer, for JavaScript.
    pub fn poses_ptr(&mut self) -> *mut f64 {
        self.poses.as_mut_ptr()
    }

    /// Poses every occupied slot from the pose buffer, orders and shades
    /// the faces, and writes the polygons far to near. Returns how many.
    ///
    /// A rock whose pose has a non-finite value or `fade ≤ 0` is hidden.
    /// Never writes a non-finite value and never grows the buffer.
    pub fn render(&mut self) -> usize {
        for (obj, &slot) in self.scene.objects.iter_mut().zip(&self.slot_of) {
            let motor = pose_of(&self.poses, slot)
                .and_then(motor)
                .unwrap_or_else(|| Motor3::translator(0.0, 0.0, HIDDEN_Z));
            obj.track = Track::hold(motor);
        }
        self.out.clear();
        let toward = self.light.toward();
        let (cx, cy, s) = (self.view.cx, self.view.cy, self.view.scale);
        let mut polygons = 0;
        for surface in self.scene.surfaces(0.0).iter().flatten() {
            let object = (surface.id() >> 32) as usize;
            let Some(fade) = self
                .slot_of
                .get(object)
                .and_then(|&slot| pose_of(&self.poses, slot))
                .map(|p| p[POSE_STRIDE - 1].clamp(0.0, 1.0))
            else {
                continue;
            };
            let band = self.cuts.band(lambert(surface.facing().normal(), toward));
            let c = self.finish.tone(surface.material(), band);
            let alpha = surface.material().opacity() * fade;
            for sub in surface.outline() {
                let k = 1 + sub.segs.len();
                if self.out.len() + 5 + 2 * k > self.out.capacity() {
                    return polygons; // cannot happen with triangles; never grow
                }
                let px = |x: f64, y: f64| [(cx + x * s) as f32, (cy - y * s) as f32];
                self.out.extend([
                    k as f32,
                    f32::from(c.r),
                    f32::from(c.g),
                    f32::from(c.b),
                    alpha as f32,
                ]);
                self.out.extend(px(sub.start.x, sub.start.y));
                for seg in &sub.segs {
                    // Faces are straight-edged; a cubic's end is the corner.
                    let (Seg::Line(p) | Seg::Cubic(_, _, p)) = *seg;
                    self.out.extend(px(p.x, p.y));
                }
                polygons += 1;
            }
        }
        polygons
    }

    /// The polygons of the last render.
    #[must_use]
    pub fn out(&self) -> &[f32] {
        &self.out
    }

    /// Start of the polygon buffer, for JavaScript; never moves.
    #[must_use]
    pub fn out_ptr(&self) -> *const f32 {
        self.out.as_ptr()
    }

    /// The fixed tone cuts in use.
    #[must_use]
    pub fn cuts(&self) -> Cuts {
        self.cuts
    }
}

/// Slot `slot`'s pose, if the slot is in range.
fn pose_of(poses: &[f64], slot: usize) -> Option<&[f64; POSE_STRIDE]> {
    poses
        .get(slot * POSE_STRIDE..(slot + 1) * POSE_STRIDE)
        .and_then(|p| p.try_into().ok())
}

/// The motor of a visible pose, `T(X, −Y, −z) · R(q)`; `None` if the rock is
/// hidden (a non-finite value or `fade ≤ 0`).
fn motor(p: &[f64; POSE_STRIDE]) -> Option<Motor3> {
    if !p.iter().all(|v| v.is_finite()) || p[POSE_STRIDE - 1] <= 0.0 {
        return None;
    }
    let [x, y, z, w, qx, qy, qz, _] = *p;
    let l = (w * w + qx * qx + qy * qy + qz * qz).sqrt();
    let spin = if l.is_finite() && l > 0.0 {
        Motor3::from_unit_quaternion(w / l, qx / l, qy / l, qz / l)
    } else {
        Motor3::identity()
    };
    Some(Motor3::translator(x, -y, -z).compose(&spin))
}
