//! R-0064 acceptance tests (SPEC-0064 §6), run on the host. The `Field`
//! tests build their own fields; the `gf_*` tests go through the exports the
//! page calls. Each test runs on its own thread, so each gets a fresh
//! thread-local field.

use garust::Motor3;
use gooz_facets_wasm::asteroid;
use gooz_facets_wasm::field::LIGHT;
use gooz_facets_wasm::{
    Field, MAX_SLOTS, POSE_STRIDE, Viewport, code, gf_clear, gf_init, gf_polygons, gf_polygons_len,
    gf_poses, gf_render, gf_spawn, polygons, set_pose,
};
use motoreel::{Camera, Light, Object, Scene, Track, lambert, quantize};

/// R-0062's window: centre (640, 268), `F = 1.3 × 210` pixels per unit.
const F: f64 = 1.3 * 210.0;
const VIEW: Viewport = Viewport {
    cx: 640.0,
    cy: 268.0,
    scale: F,
};

type Polygon = (usize, [f32; 4], Vec<[f32; 2]>);

/// The polygon buffer as (corner count, rgba, corners).
fn polys(out: &[f32]) -> Vec<Polygon> {
    let mut v = Vec::new();
    let mut i = 0;
    while i < out.len() {
        let k = out[i] as usize;
        let c = [out[i + 1], out[i + 2], out[i + 3], out[i + 4]];
        let pts = (0..k)
            .map(|j| [out[i + 5 + 2 * j], out[i + 6 + 2 * j]])
            .collect();
        v.push((k, c, pts));
        i += 5 + 2 * k;
    }
    v
}

fn centroid(p: &Polygon) -> [f64; 2] {
    let n = p.2.len() as f64;
    let sx: f64 = p.2.iter().map(|q| f64::from(q[0])).sum();
    let sy: f64 = p.2.iter().map(|q| f64::from(q[1])).sum();
    [sx / n, sy / n]
}

/// A pose with no rotation and full fade.
fn at(x: f64, y: f64, z: f64) -> [f64; POSE_STRIDE] {
    [x, y, z, 1.0, 0.0, 0.0, 0.0, 1.0]
}

fn field(slots: usize) -> Field {
    match Field::new(slots, VIEW) {
        Ok(f) => f,
        Err(c) => panic!("field: {c}"),
    }
}

fn put(f: &mut Field, slot: usize, seed: u64, radius: f64, pose: [f64; POSE_STRIDE]) {
    assert_eq!(f.spawn(slot, seed, radius), Ok(()));
    f.poses_mut()[slot * POSE_STRIDE..(slot + 1) * POSE_STRIDE].copy_from_slice(&pose);
}

fn render(f: &mut Field) -> Vec<Polygon> {
    f.render();
    polys(f.out())
}

// ---------- AC1: the rock ----------

#[test]
fn ac1_same_seed_same_rock_other_seed_other_rock() {
    assert_eq!(asteroid::geometry(42), asteroid::geometry(42));
    assert_ne!(asteroid::geometry(42).0, asteroid::geometry(43).0);
    let (v, f) = asteroid::geometry(9);
    assert_eq!((v.len(), f.len()), (42, asteroid::FACES));
}

#[test]
fn ac1_one_rock_in_three_is_amber() {
    let amber = asteroid::tones(0);
    assert_eq!(asteroid::tones(3), amber);
    assert_ne!(asteroid::tones(1), amber);
    assert_eq!(
        (0..300).filter(|&s| asteroid::tones(s) == amber).count(),
        100
    );
}

// ---------- AC2: same place as the flat asteroid ----------

#[test]
fn ac2_centre_and_size_match_the_flat_projection() {
    for (seed, r, x, y, z) in [
        (5, 1.2, 1.5, -0.8, 8.0),
        (11, 0.4, -4.0, 1.0, 20.0),
        (12, 1.6, 0.0, 0.0, 6.0),
    ] {
        let mut f = field(1);
        put(&mut f, 0, seed, r, at(x, y, z));
        let p = render(&mut f);
        assert!(!p.is_empty(), "seed {seed}: nothing drawn");
        // The flat drawing's centre and radius (R-0062 `drawAsteroid`).
        let (fx, fy, fr) = (640.0 + x / z * F, 268.0 + y / z * F, r / z * F);
        let pts: Vec<[f64; 2]> = p
            .iter()
            .flat_map(|q| q.2.iter().map(|c| [f64::from(c[0]), f64::from(c[1])]))
            .collect();
        let n = pts.len() as f64;
        let (mx, my) = (
            pts.iter().map(|c| c[0]).sum::<f64>() / n,
            pts.iter().map(|c| c[1]).sum::<f64>() / n,
        );
        assert!(
            (mx - fx).hypot(my - fy) < 0.2 * fr,
            "seed {seed}: centre ({mx:.1}, {my:.1}) vs flat ({fx:.1}, {fy:.1})"
        );
        let extent = pts
            .iter()
            .map(|c| (c[0] - fx).hypot(c[1] - fy))
            .fold(0.0, f64::max);
        // Squash 0.7–1.1 × jitter ±18 %, plus a little perspective.
        assert!(
            (0.5 * fr..=1.6 * fr).contains(&extent),
            "seed {seed}: extent {extent:.1} vs flat radius {fr:.1}"
        );
    }
}

// ---------- AC3: lit from the star ----------

#[test]
fn ac3_upper_left_faces_are_lighter() {
    let luma = |c: [f32; 4]| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    for (seed, angle) in [(1u64, 0.0f64), (2, 1.3), (4, 2.9)] {
        let mut f = field(1);
        let (s, c) = (angle / 2.0).sin_cos();
        put(&mut f, 0, seed, 1.5, [0.0, 0.0, 6.0, c, 0.0, s, 0.0, 1.0]);
        let p = render(&mut f);
        let mean = |keep: &dyn Fn([f64; 2]) -> bool| {
            let v: Vec<f32> = p
                .iter()
                .filter(|q| keep(centroid(q)))
                .map(|q| luma(q.1))
                .collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        let upper_left = mean(&|c| c[0] < 640.0 && c[1] < 268.0);
        let lower_right = mean(&|c| c[0] > 640.0 && c[1] > 268.0);
        assert!(
            upper_left > lower_right,
            "seed {seed}: upper left {upper_left:.0} vs lower right {lower_right:.0}"
        );
    }
}

// ---------- AC4: stable tones ----------

/// Rock A, alone at the left; the polygons left of the centre are A's.
fn rock_a(p: &[Polygon]) -> Vec<Polygon> {
    p.iter()
        .filter(|q| centroid(q)[0] < 640.0)
        .cloned()
        .collect()
}

#[test]
fn ac4_another_rock_changes_no_tone() {
    let mut f = field(2);
    put(&mut f, 0, 1, 1.0, at(-3.0, 0.0, 10.0));
    let alone = render(&mut f);
    assert!(!alone.is_empty());
    assert_eq!(rock_a(&alone), alone);
    // B enters (big and near, at the right), moves, turns, and leaves.
    for pose in [
        at(2.0, 0.0, 5.0),
        at(2.5, 0.5, 3.0),
        [2.0, -0.5, 4.0, 0.6, 0.8, 0.0, 0.0, 1.0],
    ] {
        put(&mut f, 1, 2, 1.6, pose);
        let both = render(&mut f);
        assert!(both.len() > alone.len(), "B drew nothing at {pose:?}");
        assert_eq!(rock_a(&both), alone, "B at {pose:?} changed A");
    }
    assert_eq!(f.clear(1), Ok(()));
    assert_eq!(render(&mut f), alone);
}

/// The control: motoreel's batch quantiles over the same two batches do
/// move some of A's bands, so the test above is not vacuous.
#[test]
fn ac4_batch_quantiles_would_have_changed_them() {
    let Ok(light) = Light::new(LIGHT) else {
        panic!("light")
    };
    let bands_of_a = |with_b: bool| {
        let mut scene = Scene::new(1.0);
        scene.camera = Camera::pinhole(Motor3::identity(), 1.0);
        let rock = |seed, r, x: f64, z: f64| match asteroid::mesh(seed, r) {
            Ok(m) => Object::mesh(m).with_track(Track::hold(Motor3::translator(x, 0.0, -z))),
            Err(e) => panic!("mesh: {e}"),
        };
        scene.add(rock(1, 1.0, -3.0, 10.0));
        if with_b {
            scene.add(rock(2, 1.6, 2.0, 5.0));
        }
        let batch: Vec<_> = scene.surfaces(0.0).into_iter().flatten().collect();
        let lit: Vec<f64> = batch
            .iter()
            .map(|s| lambert(s.facing().normal(), light.toward()))
            .collect();
        let mut a: Vec<(u64, usize)> = batch
            .iter()
            .zip(quantize(&lit, 5))
            .filter(|(s, _)| s.id() >> 32 == 0)
            .map(|(s, b)| (s.id(), b))
            .collect();
        a.sort_unstable();
        a
    };
    assert_ne!(bands_of_a(false), bands_of_a(true));
}

// ---------- AC5: order, fade and the edges of view ----------

#[test]
fn ac5_nearer_is_painted_last() {
    let far_pose = at(0.0, 0.0, 10.0);
    let near_pose = at(0.3, 0.2, 5.0);
    let alone = |seed, pose| {
        let mut f = field(1);
        put(&mut f, 0, seed, 1.0, pose);
        render(&mut f)
    };
    let (far, near) = (alone(1, far_pose), alone(2, near_pose));
    let mut f = field(2);
    put(&mut f, 0, 2, 1.0, near_pose); // spawned first: order is by depth, not slot
    put(&mut f, 1, 1, 1.0, far_pose);
    let both = render(&mut f);
    let last_far = both.iter().rposition(|q| far.contains(q));
    let first_near = both.iter().position(|q| near.contains(q));
    match (last_far, first_near) {
        (Some(lf), Some(fnr)) => assert!(lf < fnr, "far ends at {lf}, near starts at {fnr}"),
        other => panic!("both rocks must draw: {other:?}"),
    }
}

#[test]
fn ac5_fade_scales_alpha() {
    let mut f = field(1);
    for (fade, want) in [(0.4, 0.4f32), (1.0, 1.0), (2.0, 1.0)] {
        put(&mut f, 0, 1, 1.0, [0.0, 0.0, 6.0, 1.0, 0.0, 0.0, 0.0, fade]);
        let p = render(&mut f);
        assert!(!p.is_empty());
        assert!(
            p.iter().all(|q| (q.1[3] - want).abs() < 1e-6),
            "fade {fade}"
        );
    }
    for fade in [0.0, -1.0] {
        put(&mut f, 0, 1, 1.0, [0.0, 0.0, 6.0, 1.0, 0.0, 0.0, 0.0, fade]);
        assert_eq!(f.render(), 0, "fade {fade}");
    }
}

#[test]
fn ac5_behind_the_eye_draws_nothing() {
    let mut f = field(1);
    put(&mut f, 0, 1, 1.0, at(0.0, 0.0, -5.0));
    assert_eq!(f.render(), 0);
    assert!(f.out().is_empty());
}

#[test]
fn ac5_crossing_the_eye_plane_stays_finite() {
    let mut f = field(1);
    for z in [0.5, 0.4, 1e-9, 0.0] {
        put(&mut f, 0, 3, 1.6, at(0.2, 0.1, z));
        f.render();
        assert!(f.out().iter().all(|v| v.is_finite()), "z {z}");
        assert!(polys(f.out()).iter().all(|q| q.0 == 3), "z {z}");
    }
}

#[test]
fn renders_are_deterministic() {
    let run = || {
        let mut f = field(3);
        put(&mut f, 0, 4, 1.1, [1.0, -0.5, 9.0, 0.9, 0.1, 0.4, 0.2, 0.8]);
        put(&mut f, 2, 8, 0.7, at(-2.0, 1.0, 14.0));
        f.render();
        f.out().to_vec()
    };
    assert_eq!(run(), run());
}

#[test]
fn slots_survive_clearing_another() {
    let poses = [at(-3.0, 0.0, 12.0), at(0.0, 1.0, 9.0), at(3.0, -1.0, 7.0)];
    let mut f = field(3);
    for (slot, &pose) in poses.iter().enumerate() {
        put(&mut f, slot, slot as u64 + 1, 1.0, pose);
    }
    assert_eq!(f.clear(0), Ok(()));
    assert_eq!(f.clear(0), Ok(()), "clearing an empty slot is fine");
    let after = render(&mut f);
    let mut g = field(3);
    put(&mut g, 1, 2, 1.0, poses[1]);
    put(&mut g, 2, 3, 1.0, poses[2]);
    assert_eq!(after, render(&mut g));
    // Respawning replaces the rock in place.
    put(&mut f, 2, 30, 1.0, poses[2]);
    put(&mut g, 2, 30, 1.0, poses[2]);
    assert_eq!(render(&mut f), render(&mut g));
}

// ---------- AC6: the bridge is safe ----------

#[test]
fn ac6_nothing_works_before_init_and_init_is_once() {
    assert_eq!(gf_spawn(0, 1, 1.0), code::NOT_INITIALISED);
    assert_eq!(gf_clear(0), code::NOT_INITIALISED);
    assert_eq!(gf_render(), code::NOT_INITIALISED);
    assert!(gf_poses().is_null());
    assert!(gf_polygons().is_null());
    assert_eq!(gf_polygons_len(), 0);
    assert_eq!(set_pose(0, at(0.0, 0.0, 5.0)), code::NOT_INITIALISED);
    assert_eq!(gf_init(0, 640.0, 268.0, F), code::BAD_COUNT);
    assert_eq!(
        gf_init(MAX_SLOTS as u32 + 1, 640.0, 268.0, F),
        code::BAD_COUNT
    );
    for (cx, cy, s) in [
        (f64::NAN, 268.0, F),
        (640.0, f64::INFINITY, F),
        (640.0, 268.0, 0.0),
        (640.0, 268.0, -1.0),
        (640.0, 268.0, f64::NAN),
    ] {
        assert_eq!(gf_init(4, cx, cy, s), code::BAD_VIEW, "({cx}, {cy}, {s})");
    }
    assert_eq!(gf_init(4, 640.0, 268.0, F), 0);
    assert_eq!(gf_init(4, 640.0, 268.0, F), code::ALREADY_INITIALISED);
    assert!(!gf_poses().is_null());
    assert!(!gf_polygons().is_null());
    assert_eq!(gf_render(), 0);
}

#[test]
fn ac6_bad_slots_and_radii_are_rejected_and_change_nothing() {
    assert_eq!(gf_init(4, 640.0, 268.0, F), 0);
    assert_eq!(gf_spawn(4, 1, 1.0), code::NO_SUCH_SLOT);
    assert_eq!(gf_spawn(u32::MAX, 1, 1.0), code::NO_SUCH_SLOT);
    assert_eq!(gf_clear(4), code::NO_SUCH_SLOT);
    assert_eq!(set_pose(4, at(0.0, 0.0, 5.0)), code::NO_SUCH_SLOT);
    assert_eq!(set_pose(0, at(0.0, 0.0, 5.0)), 0);
    for r in [0.0, -1.0, f64::NAN, f64::INFINITY, 1000.5] {
        assert_eq!(gf_spawn(0, 1, r), code::BAD_RADIUS, "radius {r}");
    }
    assert_eq!(gf_render(), 0, "a rejected spawn put nothing in the slot");
    assert_eq!(gf_spawn(0, 1, 1000.0), 0, "the largest radius is accepted");
    assert_eq!(gf_spawn(0, 1, 1.0), 0);
    assert!(gf_render() > 0);
}

#[test]
fn ac6_a_nan_pose_hides_that_rock_only() {
    assert_eq!(gf_init(2, 640.0, 268.0, F), 0);
    assert_eq!(gf_spawn(0, 1, 1.0), 0);
    assert_eq!(gf_spawn(1, 2, 1.0), 0);
    assert_eq!(set_pose(0, at(-2.0, 0.0, 8.0)), 0);
    assert_eq!(set_pose(1, at(2.0, 0.0, 8.0)), 0);
    let both = gf_render();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for field in 0..POSE_STRIDE {
            let mut p = at(2.0, 0.0, 8.0);
            p[field] = bad;
            assert_eq!(set_pose(1, p), 0);
            let n = gf_render();
            assert!(n > 0 && n < both, "field {field} = {bad}: {n} of {both}");
            let out = polygons();
            assert_eq!(out.len(), gf_polygons_len() as usize);
            assert!(out.iter().all(|v| v.is_finite()));
            assert!(polys(&out).iter().all(|q| centroid(q)[0] < 640.0));
        }
    }
}

#[test]
fn ac6_a_zero_rotation_is_no_rotation() {
    assert_eq!(gf_init(1, 640.0, 268.0, F), 0);
    assert_eq!(gf_spawn(0, 5, 1.0), 0);
    assert_eq!(set_pose(0, at(0.5, 0.5, 7.0)), 0);
    gf_render();
    let identity = polygons();
    assert_eq!(set_pose(0, [0.5, 0.5, 7.0, 0.0, 0.0, 0.0, 0.0, 1.0]), 0);
    gf_render();
    assert_eq!(polygons(), identity);
    // A quaternion need not be unit: it is normalised.
    assert_eq!(set_pose(0, [0.5, 0.5, 7.0, 3.0, 0.0, 0.0, 0.0, 1.0]), 0);
    gf_render();
    assert_eq!(polygons(), identity);
}
