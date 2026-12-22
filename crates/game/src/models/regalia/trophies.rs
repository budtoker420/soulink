//! What a hunter cuts off a boss to prove it: each part a boss can lose, as
//! it is named (see [`crate::trophies`]). They are bigger than the things
//! people make, and rougher: bound where they were cut and hung on a thong,
//! not set in gold.

use super::bench::*;
use super::*;
use crate::textures::regalia::{DAMASK, EMBROIDERY, EYE, MUSCLE};

const LAID: IconView = IconView::new(10.0, 66.0, 0.0);

pub(super) fn work(what: Trophy) -> Work {
    match what {
        Trophy::Horn => Work::new(horn, Pose::Laid, LAID),
        Trophy::GildedHorn => Work::new(gilded_horn, Pose::Laid, LAID).lit(gilded_horn_stone),
        Trophy::Crown => {
            Work::new(crown, Pose::Stood, IconView::new(18.0, 26.0, 0.0)).lit(crown_stones)
        }
        Trophy::BrokenCrown => {
            Work::new(broken_crown, Pose::Stood, IconView::new(-24.0, 34.0, 0.0))
                .lit(broken_crown_stone)
        }
        Trophy::BurningEye => {
            Work::new(burning_eye, Pose::Laid, IconView::new(6.0, 72.0, 0.0)).lit(burning_eye_fire)
        }
        Trophy::SeveredClaw => Work::new(severed_claw, Pose::Laid, IconView::new(8.0, 62.0, 0.0)),
        Trophy::Skull => Work::new(abbots_skull, Pose::Stood, IconView::new(26.0, 14.0, 0.0))
            .lit(abbots_skull_eyes),
        Trophy::Jaw => Work::new(jaw, Pose::Stood, IconView::new(20.0, 40.0, 0.0)),
        Trophy::Finger => {
            Work::new(finger, Pose::Laid, IconView::new(8.0, 62.0, 38.0)).lit(finger_stone)
        }
        Trophy::Rosary => Work::new(bone_rosary, Pose::Laid, LAID).lit(bone_rosary_stone),
        Trophy::Mitre => {
            Work::new(mitre, Pose::Stood, IconView::new(18.0, 10.0, 0.0)).lit(mitre_stones)
        }
        Trophy::Crozier => {
            Work::new(crozier, Pose::Laid, IconView::new(8.0, 68.0, 0.0)).lit(crozier_stone)
        }
        Trophy::Tusk => Work::new(tusk, Pose::Laid, LAID),
        Trophy::Tooth => Work::new(tooth, Pose::Stood, IconView::new(22.0, 22.0, 0.0)),
        Trophy::Knuckle => Work::new(knuckle, Pose::Stood, IconView::new(20.0, 34.0, 0.0)),
        Trophy::Hide => Work::new(hide, Pose::Stood, IconView::new(28.0, 34.0, 0.0)),
        Trophy::Ear => Work::new(ear, Pose::Laid, IconView::new(6.0, 70.0, 0.0)),
        Trophy::Heart => {
            Work::new(heart, Pose::Laid, IconView::new(8.0, 66.0, 0.0)).lit(heart_fire)
        }
    }
}

const BLOOD: Mat = Mat::new(layer::FLESH, 0.26, 0.05, 0.04);
const HORN: Mat = Mat::new(layer::BONE, 0.42, 0.34, 0.26);
const HORN_DARK: Mat = Mat::new(layer::BONE, 0.24, 0.2, 0.17);

/// A curve for a horn or a tusk: `n` + 1 points of (where, how thick),
/// from its root at `root`, `long` round an arc turning `bend` radians to
/// the viewer's right, `thick` at the root and coming to a point.
fn curve(n: usize, root: Vec3, long: f32, start: f32, bend: f32, thick: f32) -> Vec<(Vec3, f32)> {
    let mut p = root;
    let step = long / n as f32;
    (0..=n)
        .map(|k| {
            let v = k as f32 / n as f32;
            let at = p;
            let a = start + bend * (v + 0.5 / n as f32);
            p += Vec3::new(-a.sin(), a.cos(), 0.0) * step;
            (at, thick * (1.0 - v).powf(0.75))
        })
        .collect()
}

/// Sweeps a [`curve`], its rings swelling by turns as a horn's do by
/// `ridge` of their thickness, dark at the tip.
fn horned(art: &mut Art, path: &[(Vec3, f32)], from: usize, ridge: f32, root: Mat, tip: Mat) {
    let n = path.len() - 1;
    let nodes: Vec<(Vec3, f32, f32)> = path
        .iter()
        .enumerate()
        .map(|(k, &(p, r))| {
            let r = r * if k % 2 == 1 && k < n * 3 / 4 {
                1.0 + ridge
            } else {
                1.0
            };
            (p, r, 0.88 * r)
        })
        .collect();
    let first = art.mesh.vertices.len();
    art.smooth(42.0, |a| {
        a.sweep(&nodes[from..], 8, 0.0, Vec3::Z, true, root)
    });
    for v in &mut art.mesh.vertices[first..] {
        let p = Vec3::from(v.position);
        let near = path
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.0.distance(p).total_cmp(&b.1.0.distance(p)))
            .map_or(0, |(k, _)| k);
        let u = (near as f32 / n as f32 - 0.35).max(0.0) / 0.65;
        v.tint = root.tint.lerp(tip.tint, u).to_array();
    }
}

/// A collar turned about a stretch of a [`curve`], `out` proud of it.
fn ferrule(art: &mut Art, path: &[(Vec3, f32)], i: usize, half: f32, out: f32, m: Mat) {
    let (p, r) = path[i];
    let last = path.len() - 1;
    let d = (path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0).normalize();
    art.smooth(45.0, |a| {
        a.lathe(
            stem(p, d),
            &[
                (-half, r + 0.4 * out),
                (-0.5 * half, r + out),
                (0.5 * half, r + out),
                (half, r + 0.4 * out),
            ],
            8,
            0.0,
            m,
        );
    });
}

/// The lord's horn: long, black at the tip, ridged, sawn off at the root
/// and slung on a thong.
fn horn(art: &mut Art) {
    let path = curve(14, Vec3::new(0.06, -0.11, 0.0), 0.33, -0.5, 1.9, 0.041);
    horned(art, &path, 0, 0.09, HORN, HORN_DARK);
    // The sawn end, and the ragged skin left round it.
    let d = (path[1].0 - path[0].0).normalize();
    boss_end(art, path[0].0, -d, 0.03, OLD_BONE);
    for k in 0..9 {
        let a = TAU * k as f32 / 9.0;
        let x = d.cross(Vec3::Z).normalize();
        let out = x * a.sin() + Vec3::Z * a.cos();
        let from = path[0].0 + out * 0.041 + d * 0.012;
        let long = 0.018 + 0.012 * ((k * 4 % 3) as f32) / 2.0;
        art.beam(
            from,
            from - d * long + out * 0.004,
            Vec2::new(0.012, 0.004),
            Vec2::new(0.003, 0.002),
            BLOOD,
        );
    }
    thong(
        art,
        path[9].0,
        path[9].1,
        path[2].0 + Vec3::new(0.05, 0.02, 0.0),
    );
}

/// The end of something cut through, facing along `n`.
fn boss_end(art: &mut Art, at: Vec3, n: Vec3, r: f32, m: Mat) {
    art.lathe(stem(at, n), &[(-0.002, r), (0.0022, r)], 9, 0.0, m);
    art.lathe(
        stem(at + n * 0.0022, n),
        &[(0.0, 0.45 * r), (0.0008, 0.45 * r)],
        7,
        0.0,
        HOLLOW,
    );
}

/// A thong knotted about a thing `r` thick at `at`, its ends trailing off
/// towards `to`.
fn thong(art: &mut Art, at: Vec3, r: f32, to: Vec3) {
    let ring: Vec<(Vec3, f32, f32)> = (0..10)
        .map(|k| {
            let a = TAU * k as f32 / 10.0;
            (
                at + Vec3::new(
                    0.6 * (r + 0.003) * a.sin(),
                    0.8 * (r + 0.003) * a.sin(),
                    (r + 0.003) * a.cos(),
                ),
                0.0042,
                0.0042,
            )
        })
        .collect();
    art.smooth(80.0, |a| hoop_of(a, &ring, 4, 0.0, Vec3::X, DARK_HIDE));
    let from = at + Vec3::NEG_Z * (r + 0.002);
    let mid = from.lerp(to, 0.5) + Vec3::new(0.016, 0.016, 0.0);
    cord(art, &[from, mid, to], 0.0036, 4, DARK_HIDE);
}

/// The lord's other horn, that he had gilded: its tip and its root sheathed
/// in gold, two gold rings on it, a stone in the greater.
fn gilded_horn(art: &mut Art) {
    let path = curve(14, Vec3::new(-0.05, -0.12, 0.0), 0.34, 0.45, -1.75, 0.043);
    horned(
        art,
        &path,
        3,
        0.05,
        Mat::new(layer::BONE, 0.7, 0.58, 0.42),
        HORN,
    );
    let sheath = |art: &mut Art, from: usize, to: usize, proud: f32| {
        let nodes: Vec<(Vec3, f32, f32)> = path[from..=to]
            .iter()
            .map(|&(p, r)| {
                (
                    p,
                    if r > 0.0 { r + proud } else { 0.0 },
                    if r > 0.0 { 0.9 * r + proud } else { 0.0 },
                )
            })
            .collect();
        art.smooth(50.0, |a| a.sweep(&nodes, 8, 0.0, Vec3::Z, true, BRASS));
    };
    sheath(art, 0, 2, 0.005);
    sheath(art, 11, 14, 0.004);
    ferrule(art, &path, 2, 0.007, 0.01, BRASS);
    ferrule(art, &path, 6, 0.01, 0.007, BRASS);
    ferrule(art, &path, 11, 0.006, 0.0085, BRASS);
    let (p, r) = path[1];
    collet(
        art,
        p + Vec3::NEG_Z * (r * 0.9 + 0.001),
        Vec3::NEG_Z,
        0.013,
        0.009,
        BRASS,
    );
}

fn gilded_horn_stone(art: &mut Art) {
    let path = curve(14, Vec3::new(-0.05, -0.12, 0.0), 0.34, 0.45, -1.75, 0.043);
    let (p, r) = path[1];
    cabochon(
        art,
        p + Vec3::NEG_Z * (r * 0.9 + 0.0085),
        0.0142,
        0.0142,
        0.009,
        LIGHT,
    );
}

/// One upright of the lord's crown at `a` round it, `tall` and leaning out.
fn spike(art: &mut Art, a: f32, tall: f32, m: Mat) {
    let out = Vec3::new(a.sin(), 0.0, -a.cos());
    let foot = out * CROWN_R + Vec3::Y * 0.04;
    let tip = foot + out * (0.16 * tall) + Vec3::Y * tall;
    let mid = foot.lerp(tip, 0.45);
    let side = Vec3::Y.cross(out);
    // A blade, flat to the head, with a ridge down it.
    for (p, q, w0, w1) in [
        (foot - Vec3::Y * 0.012, mid, 0.017, 0.0115),
        (mid, tip, 0.0115, 0.0),
    ] {
        let (a0, a1) = (p - side * w0, p + side * w0);
        let (b0, b1) = (q - side * w1, q + side * w1);
        let (r0, r1) = (
            p + out * 0.008,
            q + out * if w1 > 0.0 { 0.006 } else { 0.0 },
        );
        for tri in [[a0, r0, r1], [a0, r1, b0], [r0, a1, b1], [r0, b1, r1]] {
            let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
            if n.dot(out) >= 0.0 {
                art.tri(tri[0], tri[1], tri[2], m);
            } else {
                art.tri(tri[0], tri[2], tri[1], m);
            }
        }
        // Its back.
        let n = (a1 - a0).cross(b1 - a0);
        if n.dot(out) >= 0.0 {
            art.quad([a0, b0, b1, a1], BLACK_IRON);
        } else {
            art.quad([a0, a1, b1, b0], BLACK_IRON);
        }
    }
}

const CROWN_R: f32 = 0.088;

/// A stretch of the crown's band between two angles, with its two edges.
fn crown_band(art: &mut Art, a0: f32, a1: f32, segments: usize, m: Mat) {
    art.smooth(60.0, |a| {
        a.drape(
            Vec3::ZERO,
            (a0, a1),
            segments,
            &[
                (0.004, CROWN_R - 0.001, CROWN_R - 0.001),
                (0.045, CROWN_R + 0.004, CROWN_R + 0.004),
            ],
            &[0.0],
            m,
            Some(BLACK_IRON),
        );
        for (y, r) in [(0.006, CROWN_R), (0.044, CROWN_R + 0.004)] {
            let path: Vec<(Vec3, f32, f32)> = (0..=segments)
                .map(|k| {
                    let a = a0 + (a1 - a0) * k as f32 / segments as f32;
                    (Vec3::new(r * a.sin(), y, -r * a.cos()), 0.0055, 0.0055)
                })
                .collect();
            a.sweep(&path, 3, 0.0, Vec3::Y, true, BRONZE);
        }
    });
}

/// The lord's crown: a heavy ring of black iron and gold, eight blades
/// standing up from it, the front one tallest.
fn crown(art: &mut Art) {
    crown_band(art, -PI, PI, 20, Mat::new(layer::STEEL, 0.46, 0.35, 0.2));
    for k in 0..8 {
        let a = TAU * k as f32 / 8.0;
        let tall = if k == 0 {
            0.115
        } else if k % 2 == 0 {
            0.085
        } else {
            0.065
        };
        spike(art, a, tall, BRASS);
    }
    for k in 0..4 {
        let a = TAU * (k as f32 + 0.5) / 8.0 * if k % 2 == 0 { 1.0 } else { -1.0 };
        let a = if k < 2 { a } else { a * 1.0 + 0.0 };
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        stud(
            art,
            out * (CROWN_R + 0.001) + Vec3::Y * 0.025,
            out,
            0.0085,
            SILVER,
        );
    }
}

fn crown_stones(art: &mut Art) {
    for a in [0.0f32, TAU / 8.0, -TAU / 8.0, TAU / 4.0, -TAU / 4.0] {
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let r = if a == 0.0 { 0.0135 } else { 0.0095 };
        cut(
            art,
            out * (CROWN_R + 0.0015) + Vec3::Y * 0.025,
            out,
            r,
            0.01,
            6,
            LIGHT,
        );
    }
}

/// What a hammer left of it: two thirds of the ring, wrenched open, half
/// its blades snapped and the last length of it lying by itself.
fn broken_crown(art: &mut Art) {
    let band = Mat::new(layer::STEEL, 0.42, 0.33, 0.21);
    crown_band(art, -2.7, 1.15, 14, band);
    for (a, tall) in [
        (-2.5f32, 0.03f32),
        (-1.75, 0.085),
        (-1.0, 0.024),
        (-0.35, 0.1),
        (0.3, 0.07),
        (0.95, 0.018),
    ] {
        spike(art, a, tall, if tall < 0.04 { BRONZE } else { BRASS });
    }
    // The torn ends, bright where they parted.
    for a in [-2.7f32, 1.15] {
        let p = Vec3::new(CROWN_R * a.sin(), 0.0, -CROWN_R * a.cos());
        for (y, s) in [(0.012, 0.012), (0.026, 0.018), (0.038, 0.009)] {
            let way = Vec3::new(a.cos(), 0.0, a.sin()) * a.signum();
            art.cone(
                p + Vec3::Y * y,
                p + Vec3::Y * (y + 0.003) + way * s,
                0.0062,
                4,
                STEEL,
            );
        }
    }
    // The piece that came off, on its side.
    let lie = Affine3A::from_translation(Vec3::new(0.0, 0.006, 0.075))
        * Affine3A::from_rotation_y(-0.5)
        * Affine3A::from_rotation_x(-1.35)
        * Affine3A::from_translation(Vec3::new(0.0, 0.0, CROWN_R));
    art.transformed(lie, |a| {
        crown_band(a, -0.52, 0.52, 5, band);
        spike(a, 0.05, 0.075, BRASS);
    });
    for k in 0..2 {
        let a = -1.4 + 0.7 * k as f32;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        boss_hole(art, out * (CROWN_R + 0.0022) + Vec3::Y * 0.025, out);
    }
}

/// A setting whose stone has gone.
fn boss_hole(art: &mut Art, at: Vec3, n: Vec3) {
    disc(art, at + n * 0.002, n, 0.01, 7, HOLLOW);
}

fn broken_crown_stone(art: &mut Art) {
    let a = -0.02f32;
    let out = Vec3::new(a.sin(), 0.0, -a.cos());
    cut(
        art,
        out * (CROWN_R + 0.0015) + Vec3::Y * 0.025,
        out,
        0.013,
        0.01,
        6,
        LIGHT,
    );
}

const EYEBALL: f32 = 0.07;

/// The lord's eye, that did not go out: a ball as big as a fist, its slit in
/// a ring of fire, and what it was torn out by trailing from the back.
fn burning_eye(art: &mut Art) {
    let r = EYEBALL;
    art.projected(
        layer::REGALIA,
        EYE,
        Vec3::new(r, r, 0.0),
        Vec3::new(-2.0 * r, 0.0, 0.0),
        Vec3::new(0.0, -2.0 * r, 0.0),
        |a| {
            a.smooth(80.0, |a| {
                a.lathe(
                    stem(Vec3::ZERO, Vec3::NEG_Z),
                    &[
                        (-0.9 * r, 0.0),
                        (-0.7 * r, 0.66 * r),
                        (-0.2 * r, 0.97 * r),
                        (0.2 * r, 0.97 * r),
                        (0.6 * r, 0.76 * r),
                        (0.86 * r, 0.46 * r),
                        (0.98 * r, 0.2 * r),
                        (r, 0.0),
                    ],
                    14,
                    0.0,
                    PATCH,
                );
            });
        },
    );
    // The nerve and what came with it.
    art.smooth(70.0, |a| {
        a.sweep(
            &[
                (Vec3::new(0.01, 0.045, 0.045), 0.026, 0.022),
                (Vec3::new(0.025, 0.08, 0.05), 0.0165, 0.0145),
                (Vec3::new(0.012, 0.115, 0.052), 0.0125, 0.0115),
                (Vec3::new(-0.022, 0.138, 0.054), 0.0095, 0.0095),
                (Vec3::new(-0.046, 0.128, 0.056), 0.0, 0.0),
            ],
            7,
            0.0,
            Vec3::Z,
            false,
            BLOOD,
        );
        for (x, y, to) in [
            (0.055f32, 0.045f32, (0.1f32, 0.07f32)),
            (-0.05, 0.05, (-0.088, 0.085)),
            (0.03, 0.06, (0.075, 0.115)),
        ] {
            a.sweep(
                &[
                    (Vec3::new(x, y, 0.03), 0.0095, 0.0085),
                    (
                        Vec3::new((x + to.0) / 2.0, (y + to.1) / 2.0 + 0.008, 0.048),
                        0.0072,
                        0.0065,
                    ),
                    (Vec3::new(to.0, to.1, 0.058), 0.0, 0.0),
                ],
                5,
                0.0,
                Vec3::Z,
                false,
                BLOOD,
            );
        }
    });
}

/// The fire round its slit: licks of it standing off the iris.
fn burning_eye_fire(art: &mut Art) {
    for k in 0..12 {
        let a = TAU * k as f32 / 12.0;
        let out = Vec3::new(a.sin(), a.cos(), 0.0);
        let on = |u: f32, lift: f32| {
            let u = u.min(0.98);
            (out * u + Vec3::NEG_Z * (1.0 - u * u).sqrt()) * (EYEBALL + lift)
        };
        let side = Vec3::new(a.cos(), -a.sin(), 0.0);
        let long = if k % 2 == 0 { 0.62 } else { 0.54 };
        let (p, q) = (on(0.36, 0.0015), on(long, 0.004));
        let mid = on(0.45, 0.0035);
        let w = side * 0.0062;
        art.quad([p, mid - w, q, mid + w], LIGHT);
    }
}

/// One of the lord's hands, cut off at the wrist: three thick fingers and a
/// thumb, grey, half closed, a black talon on each.
fn severed_claw(art: &mut Art) {
    let skin = Mat::new(layer::FLESH, 0.24, 0.165, 0.14);
    let dark = Mat::new(layer::FLESH, 0.15, 0.1, 0.09);
    let talon = Mat::new(layer::BONE, 0.62, 0.53, 0.4);
    art.smooth(65.0, |a| {
        // Wrist and palm.
        a.sweep(
            &[
                (Vec3::new(0.004, -0.13, 0.0), 0.03, 0.026),
                (Vec3::new(0.002, -0.095, -0.004), 0.033, 0.027),
                (Vec3::new(0.0, -0.055, -0.008), 0.048, 0.03),
                (Vec3::new(0.0, -0.015, -0.01), 0.058, 0.03),
                (Vec3::new(0.0, 0.012, -0.008), 0.046, 0.022),
            ],
            9,
            0.0,
            Vec3::Z,
            true,
            skin,
        );
    });
    for (x, lean, long, r) in [
        (0.038f32, 0.26f32, 0.074f32, 0.0175f32),
        (0.0, 0.0, 0.086, 0.0185),
        (-0.038, -0.26, 0.072, 0.017),
    ] {
        let way = Vec3::new(lean.sin(), lean.cos(), 0.0);
        let root = Vec3::new(x, 0.004, -0.016);
        let (j1, j2) = (
            root + way * long * 0.5 + Vec3::NEG_Z * 0.03,
            root + way * long + Vec3::NEG_Z * 0.022,
        );
        finger_of(art, root, j1, j2, r, way, skin, dark, talon);
    }
    // The thumb, to the viewer's left.
    let root = Vec3::new(0.046, -0.05, -0.012);
    let way = Vec3::new(0.86, 0.5, 0.0);
    finger_of(
        art,
        root,
        root + way * 0.034 + Vec3::NEG_Z * 0.018,
        root + way * 0.062 + Vec3::NEG_Z * 0.006,
        0.0165,
        way,
        skin,
        dark,
        talon,
    );
    // Where it was cut: raw, with the two bones in it.
    let end = Vec3::new(0.004, -0.131, 0.0);
    art.lathe(
        stem(end, Vec3::NEG_Y),
        &[(-0.002, 0.029), (0.0015, 0.027)],
        9,
        0.0,
        BLOOD,
    );
    for x in [0.011, -0.011] {
        art.limb(
            end + Vec3::X * x,
            end + Vec3::new(x, -0.014, 0.0),
            0.0085,
            0.0075,
            6,
            IVORY,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn finger_of(
    art: &mut Art,
    root: Vec3,
    j1: Vec3,
    j2: Vec3,
    r: f32,
    way: Vec3,
    skin: Mat,
    dark: Mat,
    talon: Mat,
) {
    let hint = way.cross(Vec3::Z).normalize();
    art.smooth(65.0, |a| {
        a.sweep(
            &[
                (root, r, r),
                (root.lerp(j1, 0.6), 0.8 * r, 0.8 * r),
                (j1, r, r),
                (j1.lerp(j2, 0.6), 0.75 * r, 0.75 * r),
                (j2, 0.85 * r, 0.85 * r),
            ],
            5,
            0.0,
            hint,
            true,
            skin,
        );
        a.ball(
            j1 + Vec3::NEG_Z * r * 0.45,
            Vec3::splat(0.62 * r),
            5,
            3,
            dark,
        );
        let tip = j2 + way * 0.062 + Vec3::Z * 0.026;
        a.sweep(
            &[
                (j2 - way * 0.004, 0.74 * r, 0.62 * r),
                (j2 + way * 0.03 + Vec3::NEG_Z * 0.003, 0.56 * r, 0.5 * r),
                (tip, 0.0, 0.0),
            ],
            6,
            0.0,
            hint,
            false,
            talon,
        );
    });
}

fn skull_xf() -> Affine3A {
    Affine3A::from_scale(Vec3::splat(1.45))
        * Affine3A::from_translation(Vec3::new(0.0, -0.81, 0.03))
}

/// The abbot's own skull, brown with age, a gold band about its brow with
/// words worn off it.
fn abbots_skull(art: &mut Art) {
    let bone = Mat::new(layer::BONE, 0.86, 0.7, 0.48);
    art.transformed(skull_xf(), |a| skull(a, bone));
    // The band, tilted back over the crown.
    let xf = skull_xf()
        * Affine3A::from_translation(Vec3::new(0.0, 0.914, -0.018))
        * Affine3A::from_rotation_x(0.2);
    let path: Vec<(Vec3, f32, f32)> = (0..14)
        .map(|k| {
            let a = TAU * k as f32 / 14.0;
            let deep = if a.cos() > 0.0 { 0.0595 } else { 0.073 };
            (
                xf.transform_point3(Vec3::new(0.056 * a.sin(), 0.0, -deep * a.cos())),
                0.0038,
                0.0135,
            )
        })
        .collect();
    art.smooth(50.0, |a| hoop_of(a, &path, 4, 0.0, Vec3::Y, BRASS));
}

fn abbots_skull_eyes(art: &mut Art) {
    art.transformed(skull_xf(), |a| {
        a.mirrored(|a| {
            a.ball(
                Vec3::new(0.025, 0.869, -0.088),
                Vec3::splat(0.0078),
                5,
                3,
                LIGHT,
            )
        });
    });
}

/// His jaw alone, its teeth long and few, tied across with a cord.
fn jaw(art: &mut Art) {
    let bone = Mat::new(layer::BONE, 0.92, 0.8, 0.58);
    let half = [
        (Vec3::new(0.094, 0.13, 0.088), 0.0085, 0.017),
        (Vec3::new(0.095, 0.094, 0.082), 0.0085, 0.022),
        (Vec3::new(0.093, 0.046, 0.066), 0.01, 0.026),
        (Vec3::new(0.085, 0.024, 0.026), 0.012, 0.021),
        (Vec3::new(0.068, 0.02, -0.026), 0.0125, 0.0185),
        (Vec3::new(0.038, 0.022, -0.07), 0.013, 0.0195),
    ];
    let mut path: Vec<(Vec3, f32, f32)> = half.to_vec();
    path.push((Vec3::new(0.0, 0.023, -0.084), 0.0135, 0.0225));
    path.extend(
        half.iter()
            .rev()
            .map(|&(p, a, b)| (p * Vec3::new(-1.0, 1.0, 1.0), a, b)),
    );
    art.smooth(62.0, |a| {
        a.sweep(&path, 6, 0.0, Vec3::new(0.0, 0.8, 0.6), true, bone);
        // The knobs it hinged on.
        for s in [1.0f32, -1.0] {
            a.ball(
                Vec3::new(s * 0.094, 0.138, 0.09),
                Vec3::new(0.017, 0.012, 0.012),
                5,
                3,
                bone,
            );
        }
    });
    // Teeth, some gone.
    let arc = |u: f32| {
        let a = u * 1.52;
        Vec3::new(0.079 * a.sin(), 0.036, 0.012 - 0.096 * a.cos())
    };
    for k in 0..15 {
        if [3, 10].contains(&k) {
            continue;
        }
        let u = k as f32 / 7.0 - 1.0;
        let p = arc(u);
        let out = Vec3::new(p.x, 0.0, p.z - 0.02).normalize();
        let tall =
            0.02 + 0.007 * ((k * 5 % 4) as f32 / 3.0) + if k == 4 || k == 11 { 0.012 } else { 0.0 };
        let wide = 0.0062 + 0.003 * u.abs();
        art.smooth(50.0, |a| {
            a.lathe(
                Affine3A::from_mat3_translation(
                    Mat3::from_cols(
                        out.cross(Vec3::Y).normalize() * -wide,
                        Vec3::Y,
                        out * 0.0062,
                    ),
                    p,
                ),
                &[(-0.004, 0.9), (0.55 * tall, 1.15), (tall, 0.5)],
                4,
                0.0,
                IVORY,
            );
        });
    }
    // The cord across from hinge to hinge, that it hung from.
    let cords: Vec<Vec3> = (0..=4)
        .map(|k| {
            let u = 1.0 - k as f32 / 2.0;
            Vec3::new(
                0.096 * u,
                0.112 - 0.03 * (1.0 - u * u),
                0.082 + 0.012 * (1.0 - u * u),
            )
        })
        .collect();
    cord(art, &cords, 0.0042, 3, CORD);
}

/// The finger he blessed and cursed with, all three bones of it, a bishop's
/// ring still on.
fn finger(art: &mut Art) {
    let bone = Mat::new(layer::BONE, 0.92, 0.8, 0.58);
    let lengths = [
        (-0.13f32, -0.028f32, 0.02f32),
        (-0.022, 0.05, 0.0165),
        (0.056, 0.1, 0.0135),
    ];
    // Bent a little at each joint.
    let bend = |y: f32| Vec3::new(-1.6 * (y + 0.02).max(0.0).powi(2) * 2.2, y, 0.0);
    for (k, (y0, y1, r)) in lengths.into_iter().enumerate() {
        let (a, b) = (bend(y0), bend(y1));
        let at = |v: f32| a.lerp(b, v);
        let tip = k == 2;
        art.smooth(68.0, |art| {
            art.sweep(
                &[
                    (at(-0.02), 0.55 * r, 0.5 * r),
                    (at(0.06), 1.15 * r, r),
                    (at(0.24), 0.78 * r, 0.7 * r),
                    (at(0.66), 0.66 * r, 0.6 * r),
                    (
                        at(0.9),
                        if tip { 0.8 * r } else { 1.05 * r },
                        if tip { 0.55 * r } else { 0.92 * r },
                    ),
                    (at(1.03), 0.4 * r, 0.35 * r),
                ],
                8,
                0.0,
                Vec3::Z,
                true,
                bone,
            );
        });
    }
    // A long horny nail that went on growing.
    let end = bend(0.1);
    art.smooth(60.0, |a| {
        a.sweep(
            &[
                (end + Vec3::new(0.0, -0.014, -0.005), 0.0095, 0.004),
                (end + Vec3::new(-0.01, 0.018, -0.006), 0.0085, 0.0035),
                (end + Vec3::new(-0.024, 0.044, 0.002), 0.0, 0.0),
            ],
            6,
            0.0,
            Vec3::Z,
            false,
            HORN,
        );
    });
    // The ring.
    let at = Vec3::new(0.0, -0.066, 0.0);
    art.smooth(60.0, |a| {
        a.hoop(at, Vec2::new(0.0185, 0.0175), 0.0062, 14, 5, BRASS)
    });
    collet(
        art,
        at + Vec3::NEG_Z * 0.019,
        Vec3::NEG_Z,
        0.0135,
        0.0105,
        BRASS,
    );
}

fn finger_stone(art: &mut Art) {
    cut(
        art,
        Vec3::new(0.0, -0.066, -0.0275),
        Vec3::NEG_Z,
        0.0148,
        0.0095,
        8,
        LIGHT,
    );
}

/// His beads: finger bones ground round, black ones to mark the tens.
fn bone_rosary(art: &mut Art) {
    necks::beads(art, IVORY, Mat::new(layer::BONE, 0.2, 0.17, 0.15), SILVER);
}

fn bone_rosary_stone(art: &mut Art) {
    cabochon(
        art,
        Vec3::new(0.002, -0.097, -0.002),
        0.01,
        0.01,
        0.008,
        LIGHT,
    );
}

/// Half the mitre's breadth and depth at `v` of the way up it.
fn mitre_at(v: f32) -> (f32, f32) {
    let swell = 1.0 + 0.14 * (PI * (v * 1.2).min(1.0)).sin();
    (
        0.082 * swell * (1.0 - (v - 0.45).max(0.0).powf(1.35) * 1.95),
        0.07 * (1.0 - 0.75 * v),
    )
}

/// His mitre: two stiff peaks of yellowed silk, a gold band round the brow
/// and another up the front, its two tails hanging behind.
fn mitre(art: &mut Art) {
    let silk = dyed(0.86, 0.74, 0.52);
    let shade = Mat::new(layer::CLOTH, 0.3, 0.12, 0.1);
    let tall = 0.235;
    let vs = [0.0f32, 0.2, 0.45, 0.65, 0.84, 1.0];
    for side in [1.0f32, -1.0] {
        // Front peak then back: half a cone each, leaning together.
        let row = |v: f32, inset: f32| -> Vec<Vec3> {
            let (rx, rz) = mitre_at(v);
            (0..=8)
                .map(|k| {
                    let a = PI / 2.0 - PI * k as f32 / 8.0;
                    let x = (rx - inset).max(0.0) * a.sin();
                    Vec3::new(
                        x,
                        tall * v,
                        -(rz - inset * 1.6).max(0.004) * a.cos().max(0.0),
                    )
                })
                .collect()
        };
        art.transformed(
            Affine3A::from_rotation_y(if side > 0.0 { 0.0 } else { PI }),
            |a| {
                a.smooth(60.0, |a| {
                    for w in vs.windows(2) {
                        let (lo, hi) = (row(w[0], 0.0), row(w[1], 0.0));
                        let (lo2, hi2) = (row(w[0], 0.003), row(w[1], 0.003));
                        for k in 0..8 {
                            let first = a.mesh.vertices.len();
                            a.quad([hi[k], lo[k], lo[k + 1], hi[k + 1]], silk);
                            // The silk's own pattern, laid on from the front.
                            for v in &mut a.mesh.vertices[first..] {
                                let [x, y, _] = v.position;
                                v.uv = DAMASK.uv(0.5 - x / 0.2, 1.0 - y / tall);
                            }
                            if w[0] >= 0.4 {
                                a.quad([hi2[k + 1], lo2[k + 1], lo2[k], hi2[k]], shade);
                            }
                        }
                    }
                });
            },
        );
    }
    // The band round the brow.
    let n = 16;
    let grid: Vec<Vec<Node>> = [(0.042f32, 0.0f32), (0.0, 1.0)]
        .iter()
        .map(|&(y, s)| {
            let (rx, rz) = mitre_at(y / tall);
            (0..=n)
                .map(|k| {
                    let a = TAU * k as f32 / n as f32;
                    node(
                        Vec3::new((rx + 0.0022) * a.cos(), y, -(rz + 0.0022) * a.sin()),
                        s,
                        k as f32 / 4.0,
                    )
                })
                .collect()
        })
        .collect();
    art.smooth(60.0, |a| sheet(a, &grid, Some(EMBROIDERY), |_, _| PATCH));
    // And the one up the front of it.
    let up: Vec<Vec<Node>> = [0.96f32, 0.7, 0.45, 0.17]
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let (_, rz) = mitre_at(v);
            let half = 0.0165 * (1.0 - v * v * 0.6);
            let z = -rz * 0.985 - 0.0022;
            vec![
                node(Vec3::new(half, tall * v, z), 0.0, i as f32 / 3.0),
                node(Vec3::new(-half, tall * v, z), 1.0, i as f32 / 3.0),
            ]
        })
        .collect();
    sheet(art, &up, Some(EMBROIDERY), |_, _| PATCH);
    // Its edges bound in gold.
    for side in [1.0f32, -1.0] {
        let path: Vec<Vec3> = [0.45f32, 0.6, 0.75, 0.9, 1.0]
            .iter()
            .map(|&v| {
                let (rx, rz) = mitre_at(v);
                Vec3::new(side * rx * 0.99, tall * v, -rz * 0.12)
            })
            .collect();
        cord(art, &path, 0.0038, 4, BRASS);
    }
    collet(
        art,
        Vec3::new(0.0, 0.112, -mitre_at(0.47).1 - 0.001),
        Vec3::NEG_Z,
        0.0135,
        0.006,
        BRASS,
    );
    bead(art, Vec3::new(0.0, tall + 0.004, 0.0), 0.0098, BRASS);
}

/// One stone on the band up the front of it.
fn mitre_stones(art: &mut Art) {
    cabochon(
        art,
        Vec3::new(0.0, 0.112, -mitre_at(0.47).1 - 0.004),
        0.0165,
        0.021,
        0.012,
        LIGHT,
    );
}

/// The head of his crozier, snapped off its staff: a gilt crook wound in on
/// itself round a stone, a knop under it, splintered wood below.
fn crozier(art: &mut Art) {
    // Up the staff, over and in: a spiral drawn from its outside.
    let c = Vec3::new(0.0, 0.05, 0.0);
    let mut path: Vec<(Vec3, f32, f32)> = vec![
        (Vec3::new(0.062, -0.075, 0.0), 0.0115, 0.0115),
        (Vec3::new(0.064, -0.02, 0.0), 0.0112, 0.0112),
    ];
    let n = 16;
    path.extend((0..=n).map(|k| {
        let v = k as f32 / n as f32;
        let a = PI / 2.0 - 0.15 - 8.0 * v;
        let r = 0.066 * (1.0 - v).powf(0.8) + 0.017;
        (
            c + Vec3::new(r * a.sin(), r * a.cos(), 0.0),
            0.011 - 0.0055 * v,
            0.011 - 0.0055 * v,
        )
    }));
    art.smooth(62.0, |a| a.sweep(&path, 6, 0.0, Vec3::Z, true, BRASS));
    // Leaves breaking from the outside of the crook.
    for k in 0..5 {
        let a = PI / 2.0 - 0.45 - 0.74 * k as f32;
        let out = Vec3::new(a.sin(), a.cos(), 0.0);
        let r = 0.0855 - 0.0034 * k as f32;
        let at = c + out * r;
        let way = (out + Vec3::new(-a.cos(), a.sin(), 0.0) * -0.5).normalize();
        art.lathe(
            along(at - way * 0.004, at + way * 0.026, 0.0085, 0.0052),
            &[(0.0, 0.5), (0.4, 1.0), (1.0, 0.0)],
            4,
            0.0,
            OLD_BRASS,
        );
    }
    // The knop, and the staff broken under it.
    art.smooth(45.0, |a| {
        a.lathe(
            Affine3A::from_translation(Vec3::new(0.062, -0.1, 0.0)),
            &[
                (-0.03, 0.013),
                (-0.015, 0.0135),
                (0.0, 0.0255),
                (0.012, 0.0235),
                (0.022, 0.0135),
                (0.028, 0.0165),
                (0.034, 0.0115),
            ],
            8,
            0.0,
            BRASS,
        );
    });
    art.with_grain(Vec3::Y, |a| {
        a.limb(
            Vec3::new(0.062, -0.172, 0.0),
            Vec3::new(0.062, -0.126, 0.0),
            0.0115,
            0.0115,
            6,
            DARK_WOOD,
        );
        for (x, z, long) in [
            (-0.005f32, 0.004f32, 0.026f32),
            (0.005, -0.003, 0.034),
            (0.0, 0.006, 0.016),
            (-0.002, -0.006, 0.02),
        ] {
            let from = Vec3::new(0.062 + x, -0.17, z);
            a.cone(from, from - Vec3::Y * long, 0.0058, 4, OAK);
        }
    });
    collet(art, c + Vec3::Z * 0.008, Vec3::NEG_Z, 0.0125, 0.013, BRASS);
}

fn crozier_stone(art: &mut Art) {
    cabochon(
        art,
        Vec3::new(0.0, 0.05, -0.0045),
        0.0142,
        0.0142,
        0.0105,
        LIGHT,
    );
}

/// The troll's tusk: short and thick, yellow, split down its length and
/// bound with three turns of iron wire, the root of it still raw.
fn tusk(art: &mut Art) {
    let path = curve(10, Vec3::new(-0.02, -0.12, 0.0), 0.27, 0.42, -1.05, 0.05);
    let ivory = Mat::new(layer::BONE, 1.05, 0.9, 0.62);
    let tip = Mat::new(layer::BONE, 0.7, 0.52, 0.32);
    horned(art, &path, 0, 0.0, ivory, tip);
    for i in [3usize, 4] {
        ferrule(art, &path, i, 0.0045, 0.0045, IRON);
    }
    ferrule(art, &path, 7, 0.0045, 0.004, IRON);
    // The split.
    let crack: Vec<Vec3> = [0usize, 2, 4, 6]
        .iter()
        .enumerate()
        .map(|(k, &i)| {
            let (p, r) = path[i];
            p + Vec3::new(
                0.006 * if k % 2 == 0 { 1.0 } else { -1.0 },
                0.0,
                -0.88 * r - 0.0004,
            )
        })
        .collect();
    bar(art, &crack, 0.0022, 0.002, SOCKET);
    let d = (path[1].0 - path[0].0).normalize();
    let x = d.cross(Vec3::Z).normalize();
    art.smooth(70.0, |a| {
        a.lathe(
            stem(path[0].0 + d * 0.02, -d),
            &[(0.0, 0.054), (0.014, 0.057), (0.026, 0.05), (0.032, 0.03)],
            9,
            0.0,
            BLOOD,
        );
    });
    for (u, v) in [
        (0.03f32, 0.01f32),
        (-0.028, 0.012),
        (0.004, -0.032),
        (-0.01, 0.034),
    ] {
        let from = path[0].0 + x * u + Vec3::Z * v - d * 0.006;
        art.cone(from, from - d * 0.03 + x * u * 0.4, 0.0125, 5, BLOOD);
    }
}

/// One of the troll's teeth, a grinder as big as a fist: four worn cusps
/// brown in the hollows, and its roots.
fn tooth(art: &mut Art) {
    let enamel = Mat::new(layer::BONE, 1.05, 0.9, 0.64);
    let root = Mat::new(layer::BONE, 0.74, 0.56, 0.36);
    art.smooth(58.0, |a| {
        a.lathe(
            Affine3A::from_scale(Vec3::new(1.08, 1.0, 0.92)),
            &[
                (0.08, 0.046),
                (0.098, 0.056),
                (0.128, 0.064),
                (0.152, 0.06),
                (0.162, 0.048),
                (0.156, 0.022),
            ],
            12,
            0.0,
            enamel,
        );
        for (x, z, top) in [
            (0.032f32, -0.026f32, 0.185f32),
            (-0.034, -0.024, 0.18),
            (0.031, 0.027, 0.178),
            (-0.031, 0.028, 0.187),
        ] {
            a.lathe(
                Affine3A::from_translation(Vec3::new(x, 0.0, z)),
                &[
                    (0.148, 0.03),
                    (0.166, 0.0245),
                    (top - 0.005, 0.0135),
                    (top, 0.0),
                ],
                6,
                0.0,
                enamel,
            );
        }
    });
    front_up(
        art,
        Vec3::new(0.0, 0.1635, 0.0),
        0.012,
        Mat::new(layer::BONE, 0.3, 0.2, 0.13),
    );
    art.smooth(65.0, |a| {
        for (x, z, foot) in [
            (0.028f32, -0.02f32, 0.0f32),
            (-0.03, -0.018, 0.006),
            (0.004, 0.028, 0.0),
        ] {
            a.sweep(
                &[
                    (Vec3::new(1.3 * x, foot, 1.3 * z + 0.004), 0.0, 0.0),
                    (Vec3::new(1.38 * x, foot + 0.018, 1.36 * z), 0.0105, 0.0105),
                    (Vec3::new(1.2 * x, foot + 0.05, 1.2 * z), 0.018, 0.017),
                    (Vec3::new(0.95 * x, 0.092, 0.95 * z), 0.0265, 0.0245),
                ],
                7,
                0.0,
                Vec3::Z,
                false,
                root,
            );
        }
    });
    // Gum torn away with it.
    art.smooth(70.0, |a| {
        a.lathe(
            Affine3A::from_scale(Vec3::new(1.08, 1.0, 0.92)),
            &[
                (0.07, 0.042),
                (0.078, 0.052),
                (0.088, 0.0545),
                (0.096, 0.05),
            ],
            10,
            0.2,
            BLOOD,
        );
    });
}

fn front_up(art: &mut Art, at: Vec3, r: f32, m: Mat) {
    disc(art, at + Vec3::Y * 0.001, Vec3::Y, r, 7, m);
}

/// A knuckle of the troll's, cut out whole: a great knobbed joint in grey
/// hide with the rock grown over it.
fn knuckle(art: &mut Art) {
    let hide = Mat::new(layer::FLESH, 0.36, 0.36, 0.3);
    let rock = |k: f32| Mat::new(layer::CAVE_WALL, 0.95 * k, 0.92 * k, 0.86 * k);
    art.smooth(65.0, |a| {
        a.sweep(
            &[
                (Vec3::new(0.108, 0.05, 0.004), 0.036, 0.034),
                (Vec3::new(0.07, 0.054, 0.0), 0.039, 0.038),
                (Vec3::new(0.03, 0.072, 0.0), 0.068, 0.066),
                (Vec3::new(-0.018, 0.074, 0.0), 0.072, 0.07),
                (Vec3::new(-0.068, 0.052, 0.002), 0.04, 0.039),
                (Vec3::new(-0.104, 0.046, 0.006), 0.038, 0.036),
            ],
            10,
            0.0,
            Vec3::Z,
            true,
            hide,
        );
    });
    // Slabs of rock lapped over the top of it.
    for (x, z, y, half, turn, k) in [
        (
            0.006f32,
            -0.008f32,
            0.134f32,
            (0.042f32, 0.036f32),
            0.2f32,
            1.0f32,
        ),
        (0.05, 0.012, 0.108, (0.03, 0.028), -0.5, 0.8),
        (-0.044, 0.006, 0.12, (0.032, 0.03), 0.7, 0.88),
        (0.012, 0.05, 0.116, (0.034, 0.022), 0.1, 0.72),
        (-0.01, -0.056, 0.106, (0.032, 0.02), -0.25, 0.78),
        (0.086, -0.006, 0.086, (0.02, 0.022), 0.4, 0.7),
        (-0.084, -0.004, 0.08, (0.022, 0.022), -0.3, 0.74),
    ] {
        let lean = Quat::from_rotation_z(-x * 7.0)
            * Quat::from_rotation_x(z * 9.0)
            * Quat::from_rotation_y(turn);
        art.taper(
            Affine3A::from_rotation_translation(lean, Vec3::new(x, y, z)),
            -0.014,
            Vec2::new(half.0, half.1),
            0.017,
            Vec2::new(half.0 * 0.62, half.1 * 0.58),
            rock(k),
        );
    }
    // Cut through at both ends: raw, and the bone in it.
    for (at, n, r) in [
        (Vec3::new(0.109, 0.05, 0.004), Vec3::X, 0.033f32),
        (Vec3::new(-0.105, 0.046, 0.006), Vec3::NEG_X, 0.035),
    ] {
        art.lathe(
            stem(at, n),
            &[(-0.004, r), (0.002, 0.92 * r)],
            10,
            0.0,
            BLOOD,
        );
        art.smooth(50.0, |a| {
            a.lathe(
                stem(at, n),
                &[(0.0, 0.0185), (0.013, 0.0175), (0.016, 0.0125)],
                8,
                0.0,
                IVORY,
            );
        });
        art.lathe(
            stem(at + n * 0.016, n),
            &[(0.0, 0.0085), (0.001, 0.0085)],
            6,
            0.0,
            BLOOD,
        );
    }
}

/// The troll's hide, rolled up raw side in and tied: warty grey-green
/// outside, a pale edge where it was cut, moss still on it.
fn hide(art: &mut Art) {
    let out = Mat::new(layer::FLESH, 0.33, 0.35, 0.25);
    let raw = Mat::new(layer::FLESH, 0.56, 0.36, 0.27);
    let half = 0.125;
    // The roll, end on to X: a spiral of hide, seen at both ends.
    let r = |a: f32| 0.052 - 0.0052 * a / TAU * 1.0;
    let at = |a: f32, x: f32| {
        let rr = r(a) + 0.0022 * (a * 5.0 + x * 40.0).sin();
        Vec3::new(x, 0.054 + rr * a.cos(), -rr * a.sin())
    };
    let xs = [half, 0.045, -0.045, -half];
    let n = 13;
    art.smooth(70.0, |art| {
        for i in 0..n {
            let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
            for w in xs.windows(2) {
                art.quad([at(a, w[0]), at(b, w[0]), at(b, w[1]), at(a, w[1])], out);
            }
        }
    });
    // Its ends: the layers one inside another.
    for s in [1.0f32, -1.0] {
        let centre = Vec3::new(s * (half - 0.004), 0.054, 0.0);
        for (k, (ring, m)) in [
            (0.05f32, raw),
            (0.04, HOLLOW),
            (0.036, raw),
            (0.0255, HOLLOW),
            (0.0215, raw),
            (0.0115, HOLLOW),
        ]
        .into_iter()
        .enumerate()
        {
            disc(
                art,
                centre + Vec3::X * s * (0.0045 + 0.0008 * k as f32),
                Vec3::X * s,
                ring,
                10,
                m,
            );
        }
    }
    // The loose edge, lying out in front, ragged.
    let edge: Vec<Vec3> = (0..=8)
        .map(|k| {
            let u = 1.0 - k as f32 / 4.0;
            Vec3::new(half * u, 0.003, -0.078 - 0.016 * ((k * 5 % 4) as f32 / 3.0))
        })
        .collect();
    for w in edge.windows(2) {
        let up = |p: Vec3| Vec3::new(p.x, 0.022, -0.047);
        art.quad([up(w[0]), w[0], w[1], up(w[1])], out);
        art.quad([up(w[1]), w[1], w[0], up(w[0])], raw);
    }
    // Warts and lumps of rock in it, and moss.
    for k in 0..10 {
        let a = -0.6 + 2.2 * ((k * 7 % 10) as f32 / 10.0);
        let x = 0.21 * ((k * 3 % 10) as f32 / 9.0 - 0.5);
        let p = at(a.rem_euclid(TAU), x);
        let n = Vec3::new(0.0, a.cos(), -a.sin());
        let m = if k % 3 == 0 {
            Mat::new(layer::CLOTH, 0.2, 0.24, 0.1)
        } else {
            Mat::new(layer::CAVE_WALL, 0.8, 0.78, 0.7)
        };
        stud(
            art,
            p - n * 0.002,
            n,
            0.0095 + 0.004 * ((k % 4) as f32 / 3.0),
            m,
        );
    }
    for x in [0.062f32, -0.058] {
        for dx in [0.0f32, 0.0085] {
            art.transformed(
                Affine3A::from_translation(Vec3::new(x + dx, 0.054, 0.0))
                    * Affine3A::from_rotation_z(PI / 2.0),
                |a| {
                    a.smooth(70.0, |a| {
                        a.hoop(Vec3::ZERO, Vec2::splat(0.0562), 0.0048, 10, 3, CORD)
                    })
                },
            );
        }
    }
}

/// The troll's ear: a long ragged leaf of grey hide, ribbed, notched, an
/// iron ring through it and raw at the root.
fn ear(art: &mut Art) {
    let skin = Mat::new(layer::FLESH, 0.44, 0.42, 0.33);
    let inner = Mat::new(layer::FLESH, 0.5, 0.31, 0.25);
    // Rows up the ear: where its middle is, how wide to each side.
    let rows = [
        (Vec2::new(0.0, -0.12), 0.026f32, 0.03f32),
        (Vec2::new(0.006, -0.085), 0.05, 0.048),
        (Vec2::new(0.008, -0.04), 0.07, 0.054),
        (Vec2::new(0.002, 0.01), 0.07, 0.044),
        (Vec2::new(-0.012, 0.06), 0.052, 0.034),
        (Vec2::new(-0.032, 0.105), 0.03, 0.02),
        (Vec2::new(-0.056, 0.15), 0.004, 0.003),
    ];
    let us = [1.0f32, 0.8, 0.45, 0.0, -0.5, -0.85, -1.0];
    let grid = |back: bool| -> Vec<Vec<Node>> {
        rows.iter()
            .rev()
            .enumerate()
            .map(|(i, &(c, l, r))| {
                let mut row: Vec<Node> = us
                    .iter()
                    .map(|&u| {
                        let wide = if u > 0.0 { l } else { r };
                        // A notch bitten out of its long edge.
                        let bite = if u == 1.0 && i == 3 { 0.72 } else { 1.0 };
                        let x = c.x + u * wide * bite;
                        // Hollow in the middle, its rim rolled over.
                        let rim = (u.abs() * 1.05).min(1.0);
                        let z = -0.012 - 0.03 * rim.powi(2) * (wide / 0.07)
                            + if u.abs() > 0.99 { 0.013 } else { 0.0 };
                        let rib = 0.004 * (u * 9.0 + i as f32 * 0.5).cos();
                        Node {
                            p: Vec3::new(x, c.y, z - rib + if back { 0.008 } else { 0.0 }),
                            s: 0.0,
                            t: 0.0,
                            k: 0.6 + 0.5 * rim,
                        }
                    })
                    .collect();
                if back {
                    row.reverse();
                }
                row
            })
            .collect()
    };
    art.smooth(70.0, |a| {
        sheet(a, &grid(false), None, |_, j| {
            if (1..=4).contains(&j) { inner } else { skin }
        });
        sheet(a, &grid(true), None, |_, _| skin);
    });
    let rim: Vec<(Vec3, f32, f32)> = grid(false)
        .iter()
        .map(|r| (r[0].p, 0.0075, 0.0075))
        .chain(grid(false).iter().rev().map(|r| (r[6].p, 0.0062, 0.0062)))
        .collect();
    art.smooth(75.0, |a| a.sweep(&rim, 5, 0.0, Vec3::Z, true, skin));
    art.smooth(70.0, |a| {
        a.ball(
            Vec3::new(0.0, -0.124, -0.012),
            Vec3::new(0.03, 0.016, 0.016),
            9,
            4,
            BLOOD,
        );
        a.sweep(
            &[
                (Vec3::new(-0.032, -0.09, -0.02), 0.012, 0.011),
                (Vec3::new(-0.036, -0.055, -0.026), 0.014, 0.012),
                (Vec3::new(-0.03, -0.025, -0.022), 0.0, 0.0),
            ],
            6,
            0.0,
            Vec3::Z,
            true,
            skin,
        );
    });
    // The ring through its edge.
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.064, 0.044, -0.018))
            * Affine3A::from_rotation_x(1.2),
        |a| {
            a.smooth(70.0, |a| {
                a.hoop(Vec3::ZERO, Vec2::splat(0.0225), 0.0048, 12, 5, IRON)
            })
        },
    );
}

/// The troll's heart: a lump of dark muscle as big as a man's head, its
/// great vessels cut short, still lit through where it is thin.
fn heart(art: &mut Art) {
    let rings = [
        (-0.115f32, 0.0f32, -0.016f32),
        (-0.1, 0.028, -0.013),
        (-0.065, 0.058, -0.007),
        (-0.02, 0.079, 0.0),
        (0.025, 0.084, 0.004),
        (0.06, 0.068, 0.004),
        (0.08, 0.036, 0.002),
    ];
    let first = art.mesh.vertices.len();
    art.smooth(75.0, |a| {
        let path: Vec<(Vec3, f32, f32)> = rings
            .iter()
            .map(|&(y, r, x)| (Vec3::new(x, y, 0.0), r, 0.8 * r))
            .collect();
        a.sweep(&path, 12, 0.0, Vec3::Z, true, PATCH);
        // The other lobe, lying against it.
        a.ball(
            Vec3::new(-0.05, 0.05, -0.012),
            Vec3::new(0.046, 0.04, 0.044),
            8,
            5,
            PATCH,
        );
    });
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, _] = v.position;
        v.uv = MUSCLE.uv(0.5 - x / 0.19, 0.5 - (y + 0.012) / 0.21);
    }
    // An artery down the side of it.
    let artery: Vec<(Vec3, f32, f32)> = [
        (0.05f32, 0.045f32),
        (0.058, 0.005),
        (0.048, -0.025),
        (0.05, -0.044),
    ]
    .iter()
    .map(|&(x, y)| (on_heart(x, y), 0.0046, 0.0032))
    .collect();
    art.sweep(&artery, 4, 0.0, Vec3::Z, true, BLOOD);
    // The vessels: two great ones arching off it and two small, each cut.
    for (path, r, m) in [
        (
            [
                Vec3::new(0.022, 0.066, -0.006),
                Vec3::new(0.026, 0.108, -0.01),
                Vec3::new(0.006, 0.134, -0.008),
                Vec3::new(-0.024, 0.128, 0.0),
            ],
            0.0205f32,
            Mat::new(layer::FLESH, 0.44, 0.2, 0.16),
        ),
        (
            [
                Vec3::new(0.054, 0.05, 0.004),
                Vec3::new(0.068, 0.082, 0.004),
                Vec3::new(0.074, 0.106, 0.004),
                Vec3::new(0.076, 0.122, 0.004),
            ],
            0.0155,
            Mat::new(layer::FLESH, 0.22, 0.12, 0.17),
        ),
        (
            [
                Vec3::new(-0.052, 0.074, -0.004),
                Vec3::new(-0.066, 0.096, -0.004),
                Vec3::new(-0.08, 0.106, 0.0),
                Vec3::new(-0.094, 0.108, 0.002),
            ],
            0.0125,
            Mat::new(layer::FLESH, 0.44, 0.2, 0.16),
        ),
    ] {
        let nodes: Vec<(Vec3, f32, f32)> = path.iter().map(|&p| (p, r, r)).collect();
        art.smooth(70.0, |a| a.sweep(&nodes, 7, 0.0, Vec3::Z, false, m));
        let (end, d) = (path[3], (path[3] - path[2]).normalize());
        art.smooth(50.0, |a| {
            a.lathe(
                stem(end, d),
                &[(-0.004, r), (0.0015, 1.16 * r), (0.003, 0.7 * r)],
                7,
                0.0,
                m,
            );
        });
        disc(art, end + d * 0.0034, d, 0.66 * r, 7, HOLLOW);
    }
}

/// The glow in the clefts of it.
fn heart_fire(art: &mut Art) {
    for line in [
        [
            (0.034f32, 0.035f32),
            (0.024, 0.0),
            (0.028, -0.034),
            (0.008, -0.07),
        ],
        [
            (0.024, 0.0),
            (0.0, -0.014),
            (-0.016, -0.034),
            (-0.022, -0.056),
        ],
        [
            (0.028, -0.034),
            (0.036, -0.042),
            (0.034, -0.05),
            (0.03, -0.057),
        ],
    ] {
        let path: Vec<(Vec3, f32, f32)> = line
            .iter()
            .enumerate()
            .map(|(k, &(x, y))| (on_heart(x, y), 0.0044 * (1.0 - 0.28 * k as f32), 0.0022))
            .collect();
        art.sweep(&path, 4, PI / 4.0, Vec3::Z, true, LIGHT);
    }
}

/// Where on the heart's front the point (`x`, `y`) is, a little proud of
/// it.
fn on_heart(x: f32, y: f32) -> Vec3 {
    let i = [-0.1f32, -0.065, -0.02, 0.025, 0.06]
        .iter()
        .position(|&h| y < h)
        .unwrap_or(4)
        .max(1);
    let hs = [
        (-0.1f32, 0.028f32, -0.013f32),
        (-0.065, 0.058, -0.007),
        (-0.02, 0.079, 0.0),
        (0.025, 0.084, 0.004),
        (0.06, 0.068, 0.004),
    ];
    let (a, b) = (hs[i - 1], hs[i]);
    let v = ((y - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let (r, c) = (a.1 + (b.1 - a.1) * v, a.2 + (b.2 - a.2) * v);
    Vec3::new(
        x,
        y,
        -0.8 * (r * r - (x - c).powi(2)).max(0.0).sqrt() - 0.0022,
    )
}
