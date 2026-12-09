//! Fixed tone cuts (R-0064 AC3–AC4, SPEC-0064 §2 "Banding"): a face's band
//! depends only on its own angle to the light, never on the other rocks.
//!
//! motoreel's «Facetas» cuts the light values of a whole frame at that
//! frame's equal-population quantiles (rf-marca's `cuantizar`), so a face can
//! change tone because another object entered or left; ADR-005 §3 measured
//! the jumps at the ship's 1–4 rocks. Here the same equal-population cuts are
//! taken **once**, from one reference rock, and kept.

use garust::Motor3;
use motoreel::{Camera, Light, MeshError, Object, Scene, Track, lambert};

use crate::asteroid;

/// Tone bands, shadow `0` to light `BANDS − 1`: one per tone of a ramp.
pub const BANDS: usize = 5;

/// The reference rock: its seed, its distance ahead of the eye, and how many
/// orientations it is sampled in (each `REF_STEP` radians further around
/// `REF_AXIS`, a tilted axis so every side faces the eye at some point).
const REF_SEED: u64 = 7;
const REF_DISTANCE: f64 = 8.0;
const REF_ORIENTATIONS: usize = 64;
const REF_STEP: f64 = 0.37;
const REF_AXIS: [f64; 3] = [0.6, 0.8, 0.0];

/// The `BANDS − 1` light values where one band ends and the next begins,
/// ascending.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cuts([f64; BANDS - 1]);

impl Cuts {
    /// The equal-population cuts of the reference rock under `light`:
    /// every face the eye sees, over all reference orientations, lit by
    /// [`lambert`]; sorted; `cut_k = value[len·k / BANDS]` (rf-marca's
    /// `cuantizar`, as motoreel's `quantize` does per frame).
    ///
    /// # Errors
    /// A [`MeshError`] if the reference rock failed validation (it does not:
    /// `asteroid` tests 1 000 seeds).
    pub fn reference(light: &Light) -> Result<Cuts, MeshError> {
        let mut scene = Scene::new(1.0);
        scene.camera = Camera::pinhole(Motor3::identity(), 1.0);
        scene.add(Object::mesh(asteroid::mesh(REF_SEED, 1.0)?));
        let toward = light.toward();
        let mut values = Vec::new();
        for k in 0..REF_ORIENTATIONS {
            let (s, c) = (k as f64 * REF_STEP / 2.0).sin_cos();
            let [x, y, z] = REF_AXIS;
            let spin = Motor3::from_unit_quaternion(c, s * x, s * y, s * z);
            let pose = Motor3::translator(0.0, 0.0, -REF_DISTANCE).compose(&spin);
            if let Some(rock) = scene.objects.first_mut() {
                rock.track = Track::hold(pose);
            }
            values.extend(
                scene
                    .surfaces(0.0)
                    .iter()
                    .flatten()
                    .map(|s| lambert(s.facing().normal(), toward)),
            );
        }
        values.sort_by(f64::total_cmp);
        let mut cuts = [0.0; BANDS - 1];
        for (k, cut) in cuts.iter_mut().enumerate() {
            // `values` holds hundreds of faces; an empty one would give the
            // neutral cuts below rather than a panic.
            *cut = values
                .get(values.len() * (k + 1) / BANDS)
                .copied()
                .unwrap_or((k + 1) as f64 / BANDS as f64);
        }
        Ok(Cuts(cuts))
    }

    /// The cuts, ascending.
    #[must_use]
    pub fn values(&self) -> [f64; BANDS - 1] {
        self.0
    }

    /// The band of a face lit `lit`: how many cuts are at or below it,
    /// `0..BANDS`. A NaN is in no band above shadow.
    #[must_use]
    pub fn band(&self, lit: f64) -> usize {
        self.0.iter().filter(|&&c| lit >= c).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light() -> Light {
        match Light::new([-0.62, 0.5, 0.6]) {
            Ok(l) => l,
            Err(e) => panic!("light: {e}"),
        }
    }

    #[test]
    fn cuts_ascend_inside_the_lambert_range() {
        let Ok(cuts) = Cuts::reference(&light()) else {
            panic!("reference rock")
        };
        let v = cuts.values();
        assert!(v.windows(2).all(|w| w[0] < w[1]), "{v:?}");
        assert!(v.iter().all(|c| (-1.0..=1.0).contains(c)), "{v:?}");
    }

    #[test]
    fn bands_cover_zero_to_four_in_order() {
        let Ok(cuts) = Cuts::reference(&light()) else {
            panic!("reference rock")
        };
        assert_eq!(cuts.band(-1.0), 0);
        assert_eq!(cuts.band(1.0), BANDS - 1);
        assert_eq!(cuts.band(f64::NAN), 0);
        let mut last = 0;
        for i in -100..=100 {
            let b = cuts.band(f64::from(i) / 100.0);
            assert!(b >= last);
            last = b;
        }
    }
}
