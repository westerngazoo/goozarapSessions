//! The seeded rock (R-0064 AC1, SPEC-0064 §2): a once-subdivided
//! icosahedron (42 vertices, 80 triangles), squashed per axis and jittered
//! radially by a seed, as a motoreel mesh. Pure: same seed → same rock.

use std::collections::HashMap;

use garust::pga;
use motoreel::{Material, Mesh, MeshError, MeshFace, Rgb};

/// Faces per asteroid: 20 icosahedron triangles, each split in four.
pub const FACES: usize = 80;

/// A tiny deterministic generator (SplitMix64, S. Vigna, public domain), so
/// the crate needs no `rand`.
#[derive(Clone, Copy, Debug)]
struct SplitMix(u64);

impl SplitMix {
    /// A generator from `seed`.
    fn new(seed: u64) -> SplitMix {
        SplitMix(seed)
    }

    /// The next value in `[0, 1)`.
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r, g, b }
}

/// Grey rock, shadow to light: the stops of R-0062's `drawAsteroid`
/// gradient (`#0a0908` … `rgba(70,60,52)` … `rgba(190,170,140)`).
const GREY: [Rgb; 5] = [
    rgb(10, 9, 8),
    rgb(36, 31, 27),
    rgb(70, 60, 52),
    rgb(125, 111, 94),
    rgb(190, 170, 140),
];

/// Amber rock: the same ramp pushed toward the ship's lamp.
const AMBER: [Rgb; 5] = [
    rgb(14, 9, 5),
    rgb(48, 32, 16),
    rgb(98, 66, 32),
    rgb(160, 112, 56),
    rgb(222, 168, 96),
];

/// The unit icosahedron, outward counter-clockwise faces (A. Kahler,
/// "Creating an icosphere mesh in code", 2009; winding pinned by the
/// `faces_point_outward` test).
fn icosahedron() -> (Vec<[f64; 3]>, Vec<[usize; 3]>) {
    let t = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let v = vec![
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ];
    let f = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    (v.into_iter().map(normalize).collect(), f)
}

fn normalize(p: [f64; 3]) -> [f64; 3] {
    let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    [p[0] / l, p[1] / l, p[2] / l]
}

/// One subdivision: every triangle into four, midpoints pushed to the sphere.
fn subdivide(v: &mut Vec<[f64; 3]>, faces: &[[usize; 3]]) -> Vec<[usize; 3]> {
    let mut mid: HashMap<(usize, usize), usize> = HashMap::new();
    let mut at = |a: usize, b: usize, v: &mut Vec<[f64; 3]>| {
        *mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
            let (p, q) = (v[a], v[b]);
            v.push(normalize([
                (p[0] + q[0]) / 2.0,
                (p[1] + q[1]) / 2.0,
                (p[2] + q[2]) / 2.0,
            ]));
            v.len() - 1
        })
    };
    let mut out = Vec::with_capacity(faces.len() * 4);
    for &[a, b, c] in faces {
        let (ab, bc, ca) = (at(a, b, v), at(b, c, v), at(c, a, v));
        out.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
    }
    out
}

/// Model-space vertices and faces of asteroid `seed`, radius about 1:
/// an icosphere squashed per axis (0.7–1.1) and jittered radially (±18%).
#[must_use]
pub fn geometry(seed: u64) -> (Vec<[f64; 3]>, Vec<[usize; 3]>) {
    let (mut v, f) = icosahedron();
    let f = subdivide(&mut v, &f);
    let mut rng = SplitMix::new(seed);
    let squash = [
        0.7 + 0.4 * rng.unit(),
        0.7 + 0.4 * rng.unit(),
        0.7 + 0.4 * rng.unit(),
    ];
    let v = v
        .into_iter()
        .map(|p| {
            let r = 1.0 + 0.36 * (rng.unit() - 0.5);
            [
                p[0] * r * squash[0],
                p[1] * r * squash[1],
                p[2] * r * squash[2],
            ]
        })
        .collect();
    (v, f)
}

/// The tone ramp of rock `seed`, shadow to light: amber when
/// `seed mod 3 = 0`, grey otherwise.
#[must_use]
pub fn tones(seed: u64) -> &'static [Rgb] {
    if seed.is_multiple_of(3) {
        &AMBER
    } else {
        &GREY
    }
}

/// Asteroid `seed` as a validated motoreel mesh `radius` units across
/// (about), grey or amber by seed. Size is baked into the vertices: a
/// motor moves and turns but does not scale.
///
/// # Errors
/// A [`MeshError`] if the jitter ever collapsed a face (the tests run 1 000
/// seeds without one) or `radius` is not finite; callers check the radius
/// first (`field::Field::spawn`).
pub fn mesh(seed: u64, radius: f64) -> Result<Mesh, MeshError> {
    let (v, f) = geometry(seed);
    // Both ramps have 5 tones, well under MAX_TONES: this cannot fail.
    let material = Material::new(tones(seed)).map_err(|_| MeshError::MaterialOutOfRange(0))?;
    let vertices = v
        .iter()
        .map(|p| pga::Point::new(p[0] * radius, p[1] * radius, p[2] * radius))
        .collect();
    let faces = f.iter().map(|t| MeshFace::new(t.to_vec(), 0)).collect();
    Mesh::new(vertices, faces, vec![material])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cross(u: [f64; 3], v: [f64; 3]) -> [f64; 3] {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    }

    #[test]
    fn icosphere_has_42_vertices_and_80_faces() {
        let (v, f) = geometry(7);
        assert_eq!((v.len(), f.len()), (42, FACES));
    }

    /// Back-face culling needs outward winding; jitter must never flip a face.
    #[test]
    fn faces_point_outward() {
        for seed in 0..1000 {
            let (v, f) = geometry(seed);
            for t in &f {
                let (a, b, c) = (v[t[0]], v[t[1]], v[t[2]]);
                let n = cross(
                    [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                    [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
                );
                let centroid = [
                    (a[0] + b[0] + c[0]) / 3.0,
                    (a[1] + b[1] + c[1]) / 3.0,
                    (a[2] + b[2] + c[2]) / 3.0,
                ];
                let d = n[0] * centroid[0] + n[1] * centroid[1] + n[2] * centroid[2];
                assert!(d > 0.0, "seed {seed}: face {t:?} points inward");
            }
        }
    }

    #[test]
    fn every_seed_builds_a_valid_mesh() {
        for seed in 0..1000 {
            assert!(mesh(seed, 1.0).is_ok(), "seed {seed}");
        }
    }

    #[test]
    fn same_seed_same_mesh_other_seed_other_mesh() {
        assert_eq!(geometry(42), geometry(42));
        assert_ne!(geometry(42).0, geometry(43).0);
    }
}
