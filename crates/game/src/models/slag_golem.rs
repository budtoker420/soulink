//! The slag golem, the Burning Deep's sub-boss, and what glows in it.
//!
//! A furnace somebody gave arms and legs: a dented boiler of riveted plate,
//! broad and top-heavy on short legs, a barred grate for a belly with its fire
//! behind the bars, a cap of old iron with a slit in it for a head, sunk
//! between the shoulders, a flue and the stump of another off its left one, a
//! bellows on its back. The right arm has been in the slag so often that the
//! hand is a boulder of it, with the tools it was mended with still sticking
//! out and a chain wound round; the left is a rake. Nothing on one side is as
//! it is on the other.
//!
//! What is hot in it is a mesh of its own ([`slag_golem_glow`]), as the imp's
//! is: the coals behind the bars, the slit, and the seams where slag has
//! split over a joint. Those are found on the body as it is built, by
//! looking out from inside it (see [`Hide`]), so that they lie on it whatever
//! its shape comes to be.

use super::{
    imp::light,
    skeleton::{along_path, shell},
    *,
};
use crate::textures::slag_golem as skin;

/// The golem's skin, untinted: the picture carries the colour.
const SKIN: Mat = Mat::new(L, 1.0, 1.0, 1.0);
const L: u32 = layer::SKIN_SLAG_GOLEM;
/// Where faces meet at less than this, rolled iron is rounded off; and slag,
/// which is broken and not rolled.
const ROLLED: f32 = 60.0;
const BROKEN: f32 = 38.0;

/// A slag golem stood square, its arms hanging.
pub(super) fn slag_golem(art: &mut Art) {
    boiler(art);
    grate(art);
    flues(art);
    bellows(art);
    poured(art);
    art.part(part::HEAD, head);
    art.part(part::arm(part::RIGHT), |a| upper_arm(a, part::RIGHT));
    art.part(part::arm(part::LEFT), |a| upper_arm(a, part::LEFT));
    art.part(part::forearm(part::RIGHT), slag_fist);
    art.part(part::forearm(part::LEFT), rake);
    for side in [part::RIGHT, part::LEFT] {
        leg(art, side);
    }
}

/// The golem's joints, as modelled.
pub(super) const SLAG_GOLEM: Joints = Joints {
    neck: Vec3::new(0.0, 1.04, -0.13),
    waist: Vec3::new(0.0, 0.45, 0.02),
    arms: [
        [
            Vec3::new(0.335, 0.93, -0.01),
            Vec3::new(0.408, 0.69, 0.02),
            Vec3::new(0.42, 0.44, -0.05),
        ],
        [
            Vec3::new(-0.325, 0.92, 0.0),
            Vec3::new(-0.39, 0.67, 0.025),
            Vec3::new(-0.4, 0.41, -0.06),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.15, 0.46, 0.03),
            Vec3::new(0.178, 0.265, -0.045),
            Vec3::new(0.186, 0.075, 0.015),
        ],
        [
            Vec3::new(-0.15, 0.46, 0.03),
            Vec3::new(-0.178, 0.265, -0.045),
            Vec3::new(-0.186, 0.075, 0.015),
        ],
    ]),
};

/// Where a gob of slag lies in the golem's left hand, in its own model space
/// as it is modelled: among the tines, under the wrist. The forearm carries
/// it.
pub const RAKE_PALM: Vec3 = Vec3::new(-0.37, 0.275, -0.085);

/// A steady number in -1..1 for `k`, by `seed`: how far one corner of a lump
/// is knocked from where a smooth one would have it.
pub(super) fn knocked(k: usize, seed: u32) -> f32 {
    let mut h = (k as u32).wrapping_mul(0x9e37_79b1) ^ seed.wrapping_mul(0x85eb_ca77) ^ 0x2545_f491;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 32767.5 - 1.0
}

/// A lump of slag along `path` of (point, half its width, half its depth),
/// closed where those are nothing: `sides` round, every corner knocked in or
/// out by up to `rough` of what it stands from the middle, wearing `rect`
/// from the first point (its foot) to the last with its middle to `front`.
/// None of it goes under the floor.
#[allow(clippy::too_many_arguments)]
fn lump(
    art: &mut Art,
    path: &[(Vec3, f32, f32)],
    sides: usize,
    rough: f32,
    seed: u32,
    rect: Rect,
    front: Vec3,
) {
    let last = path.len() - 1;
    let rings: Vec<Vec<Vec3>> = path
        .iter()
        .enumerate()
        .map(|(i, &(p, rx, rz))| {
            let up = (path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0).normalize();
            let fore = (Vec3::NEG_Z - up * up.dot(Vec3::NEG_Z)).normalize();
            let side = fore.cross(up);
            (0..sides)
                .map(|k| {
                    let turn = TAU * (k as f32 + 0.35 * knocked(i, seed + 7)) / sides as f32;
                    let out = 1.0 + rough * knocked(i * sides + k, seed);
                    let along = 0.5 * rough * knocked(i * sides + k, seed + 1);
                    let q = p
                        + (side * (rx * turn.sin()) + fore * (rz * turn.cos())) * out
                        + up * (along * rx);
                    q.max(Vec3::new(f32::MIN, 0.0, f32::MIN))
                })
                .collect()
        })
        .collect();
    art.smooth(BROKEN, |art| {
        art.wrapped(L, rect, path[0].0, path[last].0, front, TAU, |art| {
            shell(art, &rings, 0..sides, SKIN);
        });
    });
}

/// Iron bar or strap through `path`, `wide` and `deep` either way of its
/// middle, square in section, its broad side to `out`.
fn bar(art: &mut Art, path: &[Vec3], wide: f32, deep: f32, out: Vec3) {
    // The corners of the square.
    let (w, d) = (wide * 2f32.sqrt(), deep * 2f32.sqrt());
    let line: Vec<(Vec3, f32, f32)> = path.iter().map(|&p| (p, w, d)).collect();
    along_path(art, L, skin::BAR, path, Vec3::Y + 0.6 * out, |art| {
        art.sweep(&line, 4, PI / 4.0, out, true, SKIN);
    });
}

/// A bar of the grate through `path`, `r` thick: three-sided, for what
/// is behind it is never seen.
fn rod(art: &mut Art, path: &[Vec3], r: f32) {
    let line: Vec<(Vec3, f32, f32)> = path.iter().map(|&p| (p, r, r)).collect();
    along_path(art, L, skin::BAR, path, Vec3::X, |art| {
        art.sweep(&line, 3, 0.0, Vec3::NEG_Z, false, SKIN);
    });
}

// ---------------------------------------------------------------------------
// The boiler.

/// Columns round the boiler, in degrees from the front towards its right.
const COLUMNS: [f32; 14] = [
    0.0, 25.0, 50.0, 75.0, 100.0, 126.0, 153.0, 180.0, 207.0, 234.0, 260.0, 285.0, 310.0, 335.0,
];

/// The boiler's rings, foot to shoulders: height, half its width, half its
/// depth, and how far back its middle stands.
const RINGS: [[f32; 4]; 9] = [
    [0.4, 0.19, 0.185, 0.02],
    [0.425, 0.236, 0.232, 0.018],
    [0.52, 0.284, 0.272, 0.01],
    [0.66, 0.306, 0.292, 0.0],
    [0.8, 0.318, 0.302, -0.012],
    [0.91, 0.312, 0.298, -0.02],
    [1.0, 0.27, 0.26, -0.022],
    [1.065, 0.19, 0.185, -0.022],
    [1.1, 0.09, 0.085, -0.02],
];

/// Where it has been stove in: degrees round, height, how wide (in tiles)
/// and how deep.
const DENTS: [[f32; 4]; 5] = [
    [50.0, 0.9, 0.13, 0.045],
    [-100.0, 0.66, 0.15, 0.05],
    [126.0, 0.8, 0.15, 0.04],
    [-50.0, 0.52, 0.1, 0.025],
    [-153.0, 0.91, 0.12, 0.035],
];

fn boiler_point(deg: f32, [y, rx, rz, back]: [f32; 4]) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    let at = |deg: f32, y: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        Vec3::new(rx * s, y, back - rz * c)
    };
    let p = at(deg, y);
    let stove: f32 = DENTS
        .iter()
        .map(|&[round, high, wide, deep]| {
            let off = p.distance(at(round, high)) / wide;
            deep * (1.0 - off * off).max(0.0)
        })
        .sum();
    p - Vec3::new(s, 0.0, -c) * stove
}

/// The boiler itself, the strap round its foot, and one round its shoulders
/// that has sprung at the back and stands out from it.
fn boiler(art: &mut Art) {
    let n = COLUMNS.len();
    let mut rings = vec![vec![Vec3::new(0.0, 0.385, 0.02); n]];
    rings.extend(RINGS.map(|ring| COLUMNS.map(|deg| boiler_point(deg, ring)).to_vec()));
    let [foot, top] = skin::TRUNK_SPAN;
    art.smooth(ROLLED, |art| {
        art.wrapped(
            L,
            skin::TRUNK,
            Vec3::Y * foot,
            Vec3::Y * top,
            Vec3::NEG_Z,
            TAU,
            |art| shell(art, &rings, 0..n, SKIN),
        );
    });
    let round = |deg: f32, y: f32, out: f32| {
        let i = RINGS.iter().position(|r| r[0] >= y).unwrap_or(1).max(1);
        let (a, b) = (RINGS[i - 1], RINGS[i]);
        let f = (y - a[0]) / (b[0] - a[0]);
        let ring: [f32; 4] = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f);
        let (s, c) = deg.to_radians().sin_cos();
        boiler_point(deg, ring) + Vec3::new(s, 0.0, -c) * out
    };
    // Round the back of it from one side of the grate's frame, and then
    // clean off it.
    let mut strap: Vec<Vec3> = [-28.0f32, -74.0, -120.0, -158.0]
        .map(|deg| round(deg, 0.795 - 0.0003 * deg, 0.01))
        .to_vec();
    strap.push(Vec3::new(0.14, 0.905, 0.385));
    bar(art, &strap, 0.012, 0.024, Vec3::Y);
}

/// The grate: a heavy arched frame standing out of its belly, a sill, bars
/// across the mouth (one of them gone and one bent aside, where it rakes its
/// fire out), a hinge and a latch, and slag set in drips under it.
fn grate(art: &mut Art) {
    let [half, sill, spring, crown] = skin::GRATE;
    let z = |y: f32| -0.315 - 0.02 * ((y - sill) / (crown - sill));
    let at = |x: f32, y: f32| Vec3::new(x, y, z(y));
    let r = half + 0.018;
    let frame = [
        at(r, sill - 0.015),
        at(r, spring),
        at(0.72 * r, crown - 0.02),
        at(0.0, crown + 0.02),
        at(-0.72 * r, crown - 0.026),
        at(-r, spring),
        at(-r, sill - 0.015),
    ];
    bar(art, &frame, 0.021, 0.042, Vec3::NEG_Z);
    let foot = [
        Vec3::new(r + 0.03, sill - 0.014, z(sill) + 0.012),
        Vec3::new(0.0, sill - 0.02, z(sill) - 0.018),
        Vec3::new(-r - 0.026, sill - 0.01, z(sill) + 0.012),
    ];
    bar(art, &foot, 0.02, 0.05, Vec3::NEG_Z);
    // The bars: (foot, top) across, and how far each has been bowed out.
    for (foot, top, out) in [
        (0.1, 0.098, 0.0),
        (0.052, 0.05, 0.012),
        (0.012, -0.03, 0.03),
        (-0.088, -0.09, 0.0),
    ] {
        let high = crown - 0.55 * (crown - spring) * (top / half as f32).abs().powi(2) * 1.6;
        let mid = 0.5 * (sill + high);
        let path = [
            at(foot, sill),
            at(0.5 * (foot + top) - 0.4 * out, mid) - Vec3::Z * out,
            at(top, high),
        ];
        rod(art, &path, 0.0095);
    }
    let cross = 0.62;
    let over = at(-0.02, cross + 0.012) - Vec3::Z * 0.012;
    rod(
        art,
        &[at(half, cross), over, at(-half, cross - 0.01)],
        0.0105,
    );
    // Hinges to its left.
    for y in [0.525, 0.665] {
        let a = at(-r, y) + Vec3::new(0.0, 0.0, -0.01);
        bar(
            art,
            &[a, Vec3::new(-0.24, y + 0.004, -0.205)],
            0.013,
            0.012,
            Vec3::NEG_Z,
        );
    }
    // What has run out of it and set.
    for (x, long, r) in [
        (0.05, 0.12, 0.022),
        (0.0, 0.07, 0.016),
        (-0.075, 0.155, 0.026),
    ] {
        let root = Vec3::new(x, sill - 0.012, z(sill) - 0.03);
        let tip = root + Vec3::new(0.012, -long, 0.055);
        along_path(art, L, skin::DRIP, &[root, tip], Vec3::NEG_Z, |a| {
            let line = [
                (root, r, r),
                (root.lerp(tip, 0.55), 0.66 * r, 0.66 * r),
                (tip, 0.0, 0.0),
            ];
            a.sweep(&line, 4, 0.3, Vec3::NEG_Z, false, SKIN);
        });
    }
}

/// The flues off its left shoulder: a tall one, bent, under a cap knocked
/// askew, and the stump of another; and a pipe across the back of the arm.
fn flues(art: &mut Art) {
    let tall = [
        (Vec3::new(-0.185, 0.96, 0.105), 0.062, 0.062),
        (Vec3::new(-0.225, 1.23, 0.15), 0.054, 0.054),
        (Vec3::new(-0.232, 1.355, 0.152), 0.053, 0.053),
        (Vec3::new(-0.232, 1.36, 0.152), 0.069, 0.069),
        (Vec3::new(-0.236, 1.4, 0.154), 0.072, 0.072),
        // Down inside it.
        (Vec3::new(-0.237, 1.4001, 0.154), 0.055, 0.055),
        (Vec3::new(-0.236, 1.34, 0.153), 0.0, 0.0),
    ];
    let stump = [
        (Vec3::new(-0.045, 1.0, 0.165), 0.05, 0.05),
        (Vec3::new(-0.04, 1.12, 0.19), 0.047, 0.047),
        (Vec3::new(-0.036, 1.175, 0.198), 0.05, 0.05),
        (Vec3::new(-0.036, 1.1752, 0.198), 0.037, 0.037),
        (Vec3::new(-0.037, 1.12, 0.192), 0.0, 0.0),
    ];
    art.smooth(ROLLED, |art| {
        for (path, sides) in [(&tall[..], 8), (&stump[..], 6)] {
            let first = art.mesh.vertices.len();
            let (foot, top) = (path[0].0, path[path.len() - 3].0);
            art.wrapped(L, skin::FLUE, foot, top, Vec3::NEG_Z, TAU, |art| {
                art.sweep(path, sides, 0.0, Vec3::Z, false, SKIN);
            });
            // Broken off short: its rim is not level.
            if sides == 6 {
                for v in &mut art.mesh.vertices[first..] {
                    if v.position[1] > 1.16 {
                        v.position[1] += 0.55 * (v.position[0] + 0.036) + 0.01;
                    }
                }
            }
        }
    });
    let pipe = [
        Vec3::new(-0.205, 0.98, -0.12),
        Vec3::new(-0.265, 1.035, -0.075),
        Vec3::new(-0.298, 1.0, 0.03),
        Vec3::new(-0.27, 0.88, 0.13),
    ];
    let line: Vec<(Vec3, f32, f32)> = pipe.iter().map(|&p| (p, 0.024, 0.024)).collect();
    art.smooth(ROLLED, |art| {
        along_path(art, L, skin::BAR, &pipe, Vec3::Y, |art| {
            art.sweep(&line, 5, 0.0, Vec3::new(-0.5, 0.2, 0.8), false, SKIN);
        });
    });
}

/// The bellows on its back, between two boards, with its nozzle let into the
/// boiler.
fn bellows(art: &mut Art) {
    let (low, high) = (0.55, 0.93);
    let steps = 8;
    let rings: Vec<Vec<Vec3>> = (0..=steps)
        .map(|i| {
            let f = i as f32 / steps as f32;
            // Out on the folds, in between them, and fuller at the top.
            let out = if i % 2 == 0 { 0.0 } else { 1.0 };
            let wide = 0.092 + 0.035 * f + 0.022 * out;
            let deep = 0.315 + 0.05 * f + 0.045 * out;
            let y = low + (high - low) * f;
            [(1.0, 0.24), (0.72, 1.0), (-0.72, 1.0), (-1.0, 0.24)]
                .map(|(x, z)| Vec3::new(x * wide + 0.02, y - 0.03 * z, 0.24 + (deep - 0.24) * z))
                .to_vec()
        })
        .collect();
    let first = art.mesh.vertices.len();
    for pair in rings.windows(2) {
        for k in 0..3 {
            let (lo, hi) = (&pair[0], &pair[1]);
            art.quad([lo[k + 1], lo[k], hi[k], hi[k + 1]], SKIN);
        }
    }
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, _] = v.position;
        v.uv = skin::BELLOWS.uv((x + 0.13) / 0.3, (high + 0.0 - y) / (high - low + 0.03));
        v.layer = L;
    }
    for (y, wide, deep) in [(low - 0.01, 0.12, 0.335), (high + 0.01, 0.15, 0.385)] {
        let slab = |x: f32| Vec3::new(x + 0.02, y, 0.5 * (deep + 0.2));
        art.projected(
            L,
            skin::PLATE,
            Vec3::new(0.17, y, 0.4),
            Vec3::new(-0.3, 0.0, 0.0),
            Vec3::new(0.0, -0.05, -0.2),
            |a| a.cuboid(slab(0.0), Vec3::new(wide, 0.016, 0.5 * (deep - 0.2)), SKIN),
        );
    }
}

/// Slag poured over it: a mantle of it over the right shoulder, run down the
/// breast, and a lump of it set round the left hip.
fn poured(art: &mut Art) {
    let mantle = [
        (Vec3::new(0.09, 1.0, 0.0), 0.0, 0.0),
        (Vec3::new(0.12, 1.02, 0.0), 0.085, 0.12),
        (Vec3::new(0.2, 1.015, 0.0), 0.105, 0.185),
        (Vec3::new(0.275, 0.97, -0.005), 0.115, 0.2),
        (Vec3::new(0.33, 0.9, -0.005), 0.095, 0.16),
        (Vec3::new(0.345, 0.84, -0.005), 0.0, 0.0),
    ];
    lump(art, &mantle, 9, 0.2, 40, skin::SLAG, Vec3::Y);
    let run = [
        (Vec3::new(0.21, 0.68, -0.235), 0.0, 0.0),
        (Vec3::new(0.2, 0.74, -0.235), 0.035, 0.03),
        (Vec3::new(0.19, 0.85, -0.235), 0.055, 0.04),
        (Vec3::new(0.175, 0.95, -0.21), 0.085, 0.06),
        (Vec3::new(0.16, 1.03, -0.13), 0.0, 0.0),
    ];
    lump(art, &run, 6, 0.16, 43, skin::SLAG, Vec3::NEG_Z);
    let hip = [
        (Vec3::new(-0.17, 0.4, -0.13), 0.0, 0.0),
        (Vec3::new(-0.185, 0.43, -0.13), 0.07, 0.07),
        (Vec3::new(-0.203, 0.5, -0.12), 0.075, 0.08),
        (Vec3::new(-0.215, 0.57, -0.11), 0.0, 0.0),
    ];
    lump(art, &hip, 6, 0.2, 46, skin::SLAG, Vec3::NEG_Z);
}

// ---------------------------------------------------------------------------
// The head.

/// The head's rings, from inside the collar to its crown: height, radius.
const HEAD_RINGS: [[f32; 2]; 6] = [
    [0.995, 0.1],
    [1.085, 0.108],
    [1.14, 0.104],
    [1.18, 0.08],
    [1.205, 0.04],
    [1.213, 0.0],
];
/// The middle of it, on the floor.
const HEAD_AT: Vec3 = Vec3::new(-0.012, 0.0, -0.17);

/// A blunt cap of iron, longer than it is wide, under a brow of thicker plate
/// that comes down lower on one side, in a collar slag has filled.
fn head(art: &mut Art) {
    let n = 10;
    let ring = |[y, r]: [f32; 2], proud: f32| -> Vec<Vec3> {
        (0..n)
            .map(|k| {
                let (s, c) = (TAU * k as f32 / n as f32).sin_cos();
                // Drawn out to a keel in front, and tipped forward.
                let front = if c > 0.0 { 1.12 } else { 1.0 };
                let lean = 0.16 * (y - 1.0);
                HEAD_AT + Vec3::new((r + proud) * s, y, -(r * front + proud) * c - lean)
            })
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = HEAD_RINGS.iter().map(|&r| ring(r, 0.0)).collect();
    let [foot, top] = skin::HEAD_SPAN;
    art.smooth(ROLLED, |art| {
        art.wrapped(
            L,
            skin::HEAD,
            HEAD_AT + Vec3::Y * foot,
            HEAD_AT + Vec3::Y * top,
            Vec3::NEG_Z,
            TAU,
            |art| shell(art, &rings, 0..n, SKIN),
        );
    });
    // The brow: over the slit from ear to ear, askew.
    let brow: Vec<Vec3> = [-100.0f32, -48.0, 0.0, 48.0, 100.0]
        .iter()
        .map(|deg| {
            let (s, c) = deg.to_radians().sin_cos();
            let front = if c > 0.0 { 1.12 } else { 1.0 };
            let y = 1.142 + 0.0001 * deg + 0.006 * c.max(0.0);
            HEAD_AT + Vec3::new(0.112 * s, y, -0.112 * front * c - 0.16 * (y - 1.0))
        })
        .collect();
    bar(art, &brow, 0.013, 0.012, Vec3::Y);
    // A nail or two of slag hanging off the chin of it.
    for (x, long) in [(0.035, 0.05), (-0.03, 0.035)] {
        let root = Vec3::new(x, 1.028, -0.283);
        let tip = root + Vec3::new(0.004, -long, 0.004);
        along_path(art, L, skin::DRIP, &[root, tip], Vec3::NEG_Z, |a| {
            a.cone(root, tip, 0.012, 4, SKIN);
        });
    }
    // The collar.
    art.smooth(ROLLED, |art| {
        let at = Vec3::new(-0.01, 1.02, -0.135);
        art.wrapped(
            L,
            skin::FLUE,
            at - Vec3::Y * 0.09,
            at + Vec3::Y * 0.02,
            Vec3::NEG_Z,
            TAU,
            |a| {
                a.hoop(at, Vec2::new(0.142, 0.145), 0.026, 9, 3, SKIN);
            },
        );
    });
}

// ---------------------------------------------------------------------------
// The arms.

/// An upper arm: a short run of pipe between two knuckles.
fn upper_arm(art: &mut Art, side: usize) {
    let [shoulder, elbow, _] = SLAG_GOLEM.arms[side];
    let way = (elbow - shoulder).normalize();
    let thick = if side == part::RIGHT { 1.12 } else { 1.0 };
    let path: Vec<(Vec3, f32, f32)> = [
        (-0.085, 0.0),
        (-0.05, 0.075),
        (0.03, 0.088),
        (0.09, 0.066),
        (0.19, 0.064),
        (0.25, 0.082),
        (0.32, 0.0),
    ]
    .map(|(f, r)| (shoulder + way * f, r * thick, r * thick))
    .to_vec();
    let out = Vec3::X * if side == part::RIGHT { 1.0 } else { -1.0 };
    art.smooth(ROLLED, |art| {
        art.wrapped(L, skin::SLEEVE, elbow, shoulder, out, TAU, |art| {
            art.sweep(&path, 6, 0.0, Vec3::Z, false, SKIN);
        });
    });
}

/// The right forearm and what was its hand: iron at the elbow, and from there
/// down slag on slag, heavier all the way to a boulder of it, with a smith's
/// hammer, a shovel and a broken bar set in it and a chain wound round.
fn slag_fist(art: &mut Art) {
    let [_, elbow, wrist] = SLAG_GOLEM.arms[part::RIGHT];
    let way = (wrist - elbow).normalize();
    let at = |f: f32| elbow + way * f;
    let arm = [
        (at(0.5), 0.0, 0.0),
        (at(0.475), 0.085, 0.09),
        (at(0.405), 0.133, 0.15),
        (at(0.32), 0.152, 0.17),
        (at(0.235), 0.134, 0.15),
        (at(0.15), 0.11, 0.115),
        (at(0.05), 0.098, 0.1),
        (at(-0.03), 0.075, 0.075),
        (at(-0.075), 0.0, 0.0),
    ];
    lump(art, &arm, 8, 0.17, 60, skin::SLAG, Vec3::X);
    // Lumps on the lump: one for a thumb, one over the knuckles.
    let thumb = [
        (at(0.44) + Vec3::new(-0.09, 0.0, -0.13), 0.0, 0.0),
        (at(0.4) + Vec3::new(-0.085, 0.0, -0.125), 0.052, 0.06),
        (at(0.33) + Vec3::new(-0.08, 0.0, -0.1), 0.066, 0.07),
        (at(0.25) + Vec3::new(-0.07, 0.0, -0.06), 0.0, 0.0),
    ];
    lump(art, &thumb, 6, 0.2, 63, skin::SLAG, Vec3::NEG_Z);
    let boss = [
        (at(0.36) + Vec3::new(0.175, 0.0, -0.01), 0.0, 0.0),
        (at(0.35) + Vec3::new(0.145, 0.0, -0.01), 0.055, 0.07),
        (at(0.32) + Vec3::new(0.095, 0.0, 0.0), 0.085, 0.1),
        (at(0.32) + Vec3::new(0.04, 0.0, 0.0), 0.0, 0.0),
    ];
    lump(art, &boss, 6, 0.18, 66, skin::SLAG, Vec3::Y);
    // The hammer: its haft out of the back of the fist, its head at the end
    // of it.
    let haft = |a: &mut Art, from: Vec3, to: Vec3, r: f32| {
        along_path(a, L, skin::HAFT, &[from, to], Vec3::Y, |a| {
            a.limb(from, to, r, 0.92 * r, 5, SKIN);
        });
    };
    let (from, to) = (at(0.33), at(0.2) + Vec3::new(0.1, 0.06, 0.25));
    haft(art, from, to, 0.0165);
    let block = |a: &mut Art, xf: Affine3A, half: Vec3| {
        let c = xf.transform_point3(Vec3::ZERO);
        let x = xf.transform_vector3(Vec3::X * half.x);
        let y = xf.transform_vector3(Vec3::Y * half.y);
        a.projected(L, skin::TOOL, c - x + y, 2.0 * x, -2.0 * y, |a| {
            a.taper(
                xf,
                -half.y,
                Vec2::new(half.x, half.z),
                half.y,
                Vec2::new(0.86 * half.x, 0.9 * half.z),
                SKIN,
            );
        });
    };
    let turned = Affine3A::from_rotation_translation(
        Quat::from_rotation_arc(Vec3::Z, (to - from).normalize()) * Quat::from_rotation_z(0.5),
        to,
    );
    block(art, turned, Vec3::new(0.034, 0.075, 0.034));
    // The shovel, blade out ahead and below.
    let (from, to) = (at(0.34), at(0.45) + Vec3::new(0.1, -0.005, -0.19));
    haft(art, from, to, 0.013);
    let turned = Affine3A::from_rotation_translation(
        Quat::from_rotation_arc(Vec3::NEG_Y, (to - from).normalize()) * Quat::from_rotation_y(0.7),
        to.lerp(from, 0.05),
    );
    block(art, turned, Vec3::new(0.062, 0.062, 0.007));
    // A bar broken off short.
    let (from, to) = (at(0.3), at(0.22) + Vec3::new(0.02, 0.0, -0.215));
    bar(art, &[from, to], 0.0105, 0.0105, Vec3::Y);
    // The chain: once and a half round it, then hanging.
    let mut links: Vec<Vec3> = (0..9)
        .map(|i| {
            let f = i as f32 / 8.0;
            let a = -2.4 + 4.6 * f;
            at(0.2 + 0.07 * f)
                + Vec3::new(0.149 * a.sin(), 0.0, -0.166 * a.cos()) * (0.96 + 0.1 * f)
        })
        .collect();
    let end = *links.last().expect("a chain has links");
    links.extend([
        end + Vec3::new(0.018, -0.05, 0.012),
        end + Vec3::new(0.02, -0.102, 0.012),
        end + Vec3::new(0.026, -0.155, 0.016),
    ]);
    chain(art, &links);
}

/// A chain from one of `links` to the next, each square to the last.
fn chain(art: &mut Art, links: &[Vec3]) {
    for (i, w) in links.windows(2).enumerate() {
        let reach = (w[1] - w[0]) * 0.14;
        let (a, b) = (w[0] - reach, w[1] + reach);
        let (wide, thin) = if i % 2 == 0 {
            (0.024, 0.0085)
        } else {
            (0.0085, 0.024)
        };
        along_path(
            art,
            L,
            skin::LINK,
            &[a, b],
            Vec3::Y + Vec3::Z * 0.3,
            |art| {
                art.sweep(
                    &[(a, wide, thin), (b, wide, thin)],
                    4,
                    PI / 4.0,
                    Vec3::new(0.3, 1.0, 0.2),
                    false,
                    SKIN,
                );
            },
        );
    }
}

/// The left forearm: a rolled sleeve crusted with slag down the outside, a
/// heavy cuff, and for a hand four tines and a spike, curled in like a rake.
fn rake(art: &mut Art) {
    let [_, elbow, wrist] = SLAG_GOLEM.arms[part::LEFT];
    let way = (wrist - elbow).normalize();
    let at = |f: f32| elbow + way * f;
    let path = [
        (at(-0.075), 0.0, 0.0),
        (at(-0.03), 0.074, 0.074),
        (at(0.05), 0.086, 0.088),
        (at(0.17), 0.108, 0.115),
        (at(0.225), 0.096, 0.1),
        (at(0.23), 0.118, 0.122),
        (at(0.29), 0.114, 0.118),
        (at(0.31), 0.0, 0.0),
    ];
    art.smooth(ROLLED, |art| {
        art.wrapped(
            L,
            skin::SLEEVE,
            at(0.3),
            at(-0.05),
            Vec3::NEG_X,
            TAU,
            |art| {
                art.sweep(&path, 7, 0.0, Vec3::Z, false, SKIN);
            },
        );
    });
    let crust = [
        (at(0.25) + Vec3::new(-0.075, 0.0, -0.02), 0.0, 0.0),
        (at(0.2) + Vec3::new(-0.06, 0.0, -0.015), 0.06, 0.085),
        (at(0.1) + Vec3::new(-0.05, 0.0, -0.01), 0.07, 0.095),
        (at(0.0) + Vec3::new(-0.03, 0.0, 0.0), 0.06, 0.075),
        (at(-0.07) + Vec3::new(-0.01, 0.0, 0.0), 0.0, 0.0),
    ];
    lump(art, &crust, 7, 0.2, 80, skin::SLAG, Vec3::NEG_X);
    // The tines: where each stands across the cuff, how long it is, and the
    // way they all curl, in towards the body.
    let palm = at(0.29);
    let inward = Vec3::new(1.0, 0.0, 0.0);
    for (across, long) in [
        (-0.08f32, 0.92f32),
        (-0.028, 1.06),
        (0.028, 0.8),
        (0.078, 1.0),
    ] {
        let root = palm + Vec3::new(-0.05, 0.02, across);
        let fan = Vec3::Z * across;
        let points = [
            root,
            root + (Vec3::new(-0.012, -0.075, 0.0) + 0.2 * fan) * long,
            root + (Vec3::new(0.022, -0.145, 0.0) + 0.3 * fan) * long,
            root + (Vec3::new(0.095, -0.175, 0.0) + 0.1 * fan) * long,
        ];
        let line = [0.021, 0.0205, 0.0165, 0.0];
        let line: Vec<(Vec3, f32, f32)> =
            points.iter().zip(line).map(|(&p, r)| (p, r, r)).collect();
        along_path(art, L, skin::BAR, &points, -inward, |art| {
            art.sweep(&line, 4, 0.0, Vec3::Z, false, SKIN);
        });
    }
    let root = palm + Vec3::new(0.07, 0.01, -0.03);
    let line = [
        (root, 0.021, 0.021),
        (root + Vec3::new(0.035, -0.07, -0.004), 0.017, 0.017),
        (root + Vec3::new(0.01, -0.125, -0.004), 0.0, 0.0),
    ];
    let points = line.map(|p| p.0);
    along_path(art, L, skin::BAR, &points, inward, |art| {
        art.sweep(&line, 4, 0.0, Vec3::Z, false, SKIN);
    });
}

// ---------------------------------------------------------------------------
// The legs.

/// The leg on `side`, short and thick: the right caked with slag from the
/// knee down and gone on a clod of it, the left still in its iron shoe.
fn leg(art: &mut Art, side: usize) {
    let [hip, knee, ankle] = SLAG_GOLEM.legs.expect("the golem has legs")[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = Vec3::X * sx;
    let limb = |art: &mut Art, a: Vec3, b: Vec3, girth: &[(f32, f32)]| {
        let path: Vec<(Vec3, f32, f32)> = girth
            .iter()
            .map(|&(f, r)| (a.lerp(b, f), r, 1.06 * r))
            .collect();
        art.smooth(ROLLED, |art| {
            art.wrapped(L, skin::LEG, b, a, out, TAU, |art| {
                art.sweep(&path, 7, 0.0, Vec3::Z, false, SKIN);
            });
        });
    };
    art.part(part::thigh(side), |art| {
        limb(
            art,
            hip,
            knee,
            &[
                (-0.3, 0.0),
                (-0.1, 0.092),
                (0.3, 0.1),
                (0.75, 0.086),
                (1.05, 0.09),
                (1.3, 0.0),
            ],
        );
    });
    art.part(part::shin(side), |art| {
        if side == part::RIGHT {
            let line = |f: f32| knee.lerp(ankle, f);
            let caked = [
                (
                    Vec3::new(ankle.x + 0.004, 0.0, ankle.z - 0.03),
                    0.135,
                    0.175,
                ),
                (
                    Vec3::new(ankle.x + 0.004, 0.055, ankle.z - 0.03),
                    0.128,
                    0.165,
                ),
                (line(0.8), 0.112, 0.125),
                (line(0.4), 0.108, 0.112),
                (line(0.0), 0.096, 0.1),
                (line(-0.35), 0.0, 0.0),
            ];
            lump(art, &caked, 8, 0.13, 90, skin::SLAG, out);
            for (x, z, r) in [(-0.05, -0.17, 0.05), (0.045, -0.185, 0.056)] {
                let toe = Vec3::new(ankle.x + x, 0.0, ankle.z + z);
                let toe = [
                    (toe + Vec3::new(0.0, 0.022, -0.055), 0.0, 0.0),
                    (toe + Vec3::new(0.0, 0.026, -0.03), 0.8 * r, 0.028),
                    (toe + Vec3::new(0.0, 0.034, 0.05), r, 0.042),
                ];
                lump(art, &toe, 5, 0.1, 93, skin::DRIP, Vec3::Y);
            }
        } else {
            limb(
                art,
                knee,
                ankle,
                &[
                    (-0.35, 0.0),
                    (-0.1, 0.088),
                    (0.2, 0.096),
                    (0.7, 0.1),
                    (1.0, 0.092),
                ],
            );
            shoe(art, ankle);
        }
    });
}

/// The iron shoe under the left `ankle`: a square box of a thing, its toe
/// trodden down, one plate of it lifting.
fn shoe(art: &mut Art, ankle: Vec3) {
    let at = |x: f32, y: f32, z: f32| Vec3::new(ankle.x + x, y, ankle.z + z);
    // Heel to toe: half its width, its height, how far forward.
    let ribs = [
        (0.082, 0.075, 0.1),
        (0.098, 0.105, 0.04),
        (0.108, 0.1, -0.08),
        (0.118, 0.066, -0.16),
        (0.1, 0.034, -0.215),
    ];
    let rings: Vec<[Vec3; 4]> = ribs
        .iter()
        .map(|&(w, h, z)| {
            let turn = 0.09 * z;
            [
                at(-w + turn, 0.0, z),
                at(-0.72 * w + turn, h, z),
                at(0.72 * w + turn, h, z),
                at(w + turn, 0.0, z),
            ]
        })
        .collect();
    art.projected(
        L,
        skin::SHOE,
        at(0.12, 0.1, -0.215),
        Vec3::new(-0.24, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.315),
        |art| {
            for w in rings.windows(2) {
                for k in 0..3 {
                    art.quad([w[0][k], w[0][k + 1], w[1][k + 1], w[1][k]], SKIN);
                }
            }
            let (heel, toe) = (rings[0], rings[rings.len() - 1]);
            art.quad([heel[3], heel[2], heel[1], heel[0]], SKIN);
            art.quad([toe[0], toe[1], toe[2], toe[3]], SKIN);
        },
    );
    bar(
        art,
        &[
            at(-0.115, 0.03, -0.035),
            at(-0.08, 0.118, -0.03),
            at(0.08, 0.116, -0.02),
            at(0.112, 0.03, -0.025),
        ],
        0.016,
        0.01,
        Vec3::NEG_Z,
    );
}

// ---------------------------------------------------------------------------
// What glows.

/// The body, to find places on it.
struct Hide(MeshData);

impl Hide {
    /// Where the line from `from` along `dir` last leaves this body, and the
    /// way out of it there.
    fn outermost(&self, from: Vec3, dir: Vec3) -> Option<(Vec3, Vec3)> {
        let mut best: Option<(f32, Vec3)> = None;
        for t in self.0.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(self.0.vertices[t[k] as usize].position));
            let n = (b - a).cross(c - a);
            let d = n.dot(dir);
            if d <= 1e-9 {
                continue;
            }
            let far = n.dot(a - from) / d;
            let p = from + dir * far;
            let inside = [(a, b), (b, c), (c, a)]
                .iter()
                .all(|(u, v)| (*v - *u).cross(p - *u).dot(n) >= -1e-9);
            if inside && far > best.map_or(0.0, |b| b.0) {
                best = Some((far, n.normalize()));
            }
        }
        best.map(|(far, n)| (from + dir * far, n))
    }
}

/// How bright the heart of a seam is, and its edges, and how far proud of
/// the slag it stands. In linear light, for a glow at its full: duller and
/// redder than the imp's, there being so much more of it.
const HEART: Vec3 = Vec3::new(0.74, 0.17, 0.026);
const EDGE: Vec3 = Vec3::new(0.17, 0.02, 0.0045);
const PROUD: f32 = 0.0045;

/// A seam split open in `hide`: a strip `wide` across at its widest, along
/// where the lines from each of `from` (a point inside, a way out) leave it.
fn seam(art: &mut Art, hide: &Hide, wide: f32, from: &[(Vec3, Vec3)]) {
    // Close enough together that the strip bends with the lumps it lies on.
    let mut looks = Vec::new();
    for w in from.windows(2) {
        for k in 0..3 {
            let f = k as f32 / 3.0;
            looks.push((w[0].0.lerp(w[1].0, f), w[0].1.lerp(w[1].1, f).normalize()));
        }
    }
    looks.push(from[from.len() - 1]);
    let line: Vec<(Vec3, Vec3)> = looks
        .iter()
        .filter_map(|&(p, way)| hide.outermost(p, way.normalize()))
        .collect();
    if line.len() < 2 {
        return;
    }
    let last = line.len() - 1;
    let rows: Vec<[(Vec3, Vec3); 3]> = (0..=last)
        .map(|i| {
            let (at, out) = line[i];
            let way = line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0;
            let side = way.cross(out).normalize_or(Vec3::X);
            let end = i == 0 || i == last;
            let half = 0.5
                * wide
                * if end {
                    0.1
                } else {
                    [1.0, 0.55, 0.85, 0.7][i % 4]
                };
            let hot = if end { 0.3 } else { [1.0, 0.75, 0.9][i % 3] };
            let at = at + out * PROUD;
            // The edges lie on the slag either side, where that is.
            let edge = |q: Vec3| {
                hide.outermost(q - out * 0.05, out)
                    .filter(|(p, _)| p.distance(q) < 0.03)
                    .map_or(q, |(p, n)| p + n * (0.6 * PROUD))
            };
            [
                (edge(at + side * half), EDGE * hot),
                (at, HEART * hot),
                (edge(at - side * half), EDGE * hot),
            ]
        })
        .collect();
    for (i, w) in rows.windows(2).enumerate() {
        let out = line[i].1 + line[i + 1].1;
        for k in 0..2 {
            light(art, [w[0][k], w[1][k], w[1][k + 1]], out);
            light(art, [w[0][k], w[1][k + 1], w[0][k + 1]], out);
        }
    }
}

/// Looks out from an axis between `a` and `b`: each of `line` how far along
/// it, and how far round from the front towards +X, in degrees.
fn round(a: Vec3, b: Vec3, line: &[[f32; 2]]) -> Vec<(Vec3, Vec3)> {
    let up = (a - b).normalize();
    let fore = (Vec3::NEG_Z - up * up.dot(Vec3::NEG_Z)).normalize();
    let side = fore.cross(up);
    line.iter()
        .map(|&[f, deg]| {
            let (s, c) = deg.to_radians().sin_cos();
            (a.lerp(b, f), side * s + fore * c)
        })
        .collect()
}

/// What glows on a slag golem: the coals behind its grate, the slit it looks
/// out of and the slots under it, and the seams of the slag at its joints.
/// Cut into the same parts as the body it lies on.
pub(super) fn slag_golem_glow(art: &mut Art) {
    let hides = SLAG_GOLEM_RIG.parts(false).map(Hide);
    // The iron of the boiler alone, so that the coals lie at the back of the
    // grate and not on its bars.
    let mut iron = Art::new(DENSITY);
    boiler(&mut iron);
    coals(art, &Hide(iron.mesh));
    let trunk = &hides[part::TORSO];
    let up =
        |x: f32, z: f32, line: &[[f32; 2]]| round(Vec3::new(x, 1.0, z), Vec3::new(x, 0.5, z), line);
    // Down the slag on its breast, and across the shoulder it lies on.
    let breast = up(
        0.05,
        0.0,
        &[
            [0.02, 40.0],
            [0.12, 47.0],
            [0.22, 39.0],
            [0.34, 45.0],
            [0.46, 41.0],
        ],
    );
    seam(art, trunk, 0.026, &breast);
    let over: Vec<(Vec3, Vec3)> = [(0.13, -0.16), (0.2, -0.08), (0.19, 0.02), (0.26, 0.1)]
        .map(|(x, z)| (Vec3::new(x, 0.95, z), Vec3::new(0.12, 1.0, 1.5 * z)))
        .to_vec();
    seam(art, trunk, 0.024, &over);
    art.part(part::HEAD, |art| face(art, &hides[part::HEAD]));
    for side in [part::RIGHT, part::LEFT] {
        let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
        let [shoulder, elbow, wrist] = SLAG_GOLEM.arms[side];
        let [hip, knee, ankle] = SLAG_GOLEM.legs.expect("the golem has legs")[side];
        let mirror = |line: &[[f32; 2]]| -> Vec<[f32; 2]> {
            line.iter().map(|&[f, deg]| [f, sx * deg]).collect()
        };
        // The crook of the elbow and the knee, where the slag never sets.
        art.part(part::arm(side), |art| {
            let line = mirror(&[[0.34, -30.0], [0.28, 10.0], [0.36, 50.0], [0.3, 95.0]]);
            seam(
                art,
                &hides[part::arm(side)],
                0.02,
                &round(shoulder, elbow, &line),
            );
        });
        art.part(part::thigh(side), |art| {
            let line = mirror(&[[0.42, -45.0], [0.52, -5.0], [0.44, 40.0]]);
            seam(
                art,
                &hides[part::thigh(side)],
                0.018,
                &round(hip, knee, &line),
            );
        });
        art.part(part::shin(side), |art| {
            let line = mirror(&[[0.12, -50.0], [0.24, -12.0], [0.14, 25.0], [0.3, 60.0]]);
            seam(
                art,
                &hides[part::shin(side)],
                0.02,
                &round(knee, ankle, &line),
            );
        });
        art.part(part::forearm(side), |art| {
            let hide = &hides[part::forearm(side)];
            let lines: &[(f32, &[[f32; 2]])] = if side == part::RIGHT {
                &[
                    (
                        0.024,
                        &[[0.1, -30.0], [0.16, 15.0], [0.08, 60.0], [0.18, 105.0]],
                    ),
                    (
                        0.034,
                        &[
                            [0.42, -8.0],
                            [0.62, 12.0],
                            [0.86, -4.0],
                            [1.1, 14.0],
                            [1.32, 2.0],
                        ],
                    ),
                    (0.026, &[[0.86, -4.0], [0.96, -38.0], [1.16, -62.0]]),
                    (
                        0.028,
                        &[[1.1, 14.0], [1.02, 48.0], [1.16, 84.0], [1.06, 122.0]],
                    ),
                    (
                        0.026,
                        &[[0.6, 160.0], [0.85, 176.0], [1.1, 162.0], [1.35, 178.0]],
                    ),
                ]
            } else {
                &[
                    (
                        0.022,
                        &[[0.02, 40.0], [0.2, 62.0], [0.42, 48.0], [0.66, 70.0]],
                    ),
                    (0.018, &[[0.2, 62.0], [0.3, 100.0], [0.5, 118.0]]),
                ]
            };
            for (wide, line) in lines {
                seam(art, hide, *wide, &round(elbow, wrist, &mirror(line)));
            }
        });
    }
}

/// The bed of coals: a sheet laid over the boiler inside the frame, wearing
/// their picture, dimmer up under the arch and out by the frame.
fn coals(art: &mut Art, iron: &Hide) {
    let [half, sill, spring, crown] = skin::GRATE;
    let (cols, rows) = (6, 5);
    let at = |i: usize, j: usize| {
        let y = sill - 0.01 + (crown + 0.015 - sill) * j as f32 / rows as f32;
        // In under the arch as it closes.
        let arch = ((y - spring) / (crown - spring)).clamp(0.0, 1.0);
        let wide = (half + 0.012) * (1.0 - 0.75 * arch * arch);
        let x = wide * (1.0 - 2.0 * i as f32 / cols as f32);
        let from = Vec3::new(x, y, 0.0);
        let (p, _) = iron
            .outermost(from, Vec3::NEG_Z)
            .expect("there is iron behind the grate");
        let edge = (2.0 * i as f32 / cols as f32 - 1.0).abs();
        let k = (1.0 - 0.35 * edge * edge) * (1.0 - 0.3 * arch);
        (p - Vec3::Z * 0.007, Vec3::splat(k))
    };
    let [w, h] = [2.0 * (half + 0.012), crown + 0.025 - sill];
    let first = art.mesh.vertices.len();
    for i in 0..cols {
        for j in 0..rows {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            light(art, [a, b, c], Vec3::NEG_Z);
            light(art, [a, c, d], Vec3::NEG_Z);
        }
    }
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, _] = v.position;
        v.uv = skin::COALS.uv(0.5 - x / w, 1.0 - (y - sill + 0.01) / h);
        v.layer = L;
    }
}

/// What it looks out of: the slit, in two uneven halves either side of the
/// bar left standing in it, and a duller light down in the slots.
fn face(art: &mut Art, hide: &Hide) {
    let [at, half, left, right] = skin::SLIT;
    let [bar, wide] = skin::SLIT_BAR;
    let out = |deg: f32, y: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        let from = Vec3::new(HEAD_AT.x, y, HEAD_AT.z - 0.16 * (y - 1.0));
        let (p, n) = hide
            .outermost(from, Vec3::new(s, 0.0, -c))
            .expect("the head goes all the way round");
        p + n * 0.0035
    };
    for (from, to) in [(left + 2.0, bar - wide), (bar + wide, right - 2.0)] {
        let steps = ((to - from) / 14.0).ceil().max(2.0) as usize;
        let row = |i: usize| {
            let f = i as f32 / steps as f32;
            let deg = from + (to - from) * f;
            // Drawn to nothing at the outer end of each, fullest inside.
            let inner = if from < 0.0 { f } else { 1.0 - f };
            let tall = 0.8 * half * (0.25 + 0.75 * (2.5 * inner).min(1.0));
            [
                (out(deg, at - tall), EDGE * 1.6),
                (out(deg, at), HEART * Vec3::new(1.35, 1.55, 1.4)),
                (out(deg, at + tall), EDGE * 1.6),
            ]
        };
        for i in 0..steps {
            let (a, b) = (row(i), row(i + 1));
            for k in 0..2 {
                light(art, [a[k], b[k], b[k + 1]], Vec3::NEG_Z);
                light(art, [a[k], b[k + 1], a[k + 1]], Vec3::NEG_Z);
            }
        }
    }
    for (i, deg) in [-36.0f32, -18.0, 0.0, 18.0, 36.0].into_iter().enumerate() {
        let (low, high) = (1.03, 1.062 + 0.004 * (i % 2) as f32);
        let w = 1.9;
        let (a, b) = (out(deg - w, low), out(deg + w, low));
        let (c, d) = (out(deg + w, high), out(deg - w, high));
        let (hot, dull) = (HEART * 0.62, EDGE * 0.8);
        light(art, [(a, hot), (b, hot), (c, dull)], Vec3::NEG_Z);
        light(art, [(a, hot), (c, dull), (d, dull)], Vec3::NEG_Z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &MeshData) -> impl Iterator<Item = Vec3> + '_ {
        mesh.vertices.iter().map(|v| Vec3::from(v.position))
    }

    fn bounds(mesh: &MeshData) -> (Vec3, Vec3) {
        points(mesh).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }

    #[test]
    fn the_golem_wears_its_painted_iron_and_counts_its_triangles() {
        let parts = SLAG_GOLEM_RIG.parts(false);
        for mesh in &parts {
            assert!(mesh.vertices.iter().all(|v| v.layer == L));
        }
        let triangles: usize = parts.iter().map(|m| m.indices.len() / 3).sum();
        assert!((1500..=2000).contains(&triangles), "{triangles}");
    }

    #[test]
    fn it_is_a_boiler_on_short_legs_with_arms_too_big_for_it() {
        let parts = SLAG_GOLEM_RIG.parts(false);
        let of = |part: usize| bounds(&parts[part]);
        let (trunk, head) = (of(part::TORSO), of(part::HEAD));
        // A flue stands over everything, and the head is sunk so far down
        // between the shoulders that the boiler comes up round it.
        assert!((1.3..1.45).contains(&trunk.1.y), "{}", trunk.1.y);
        assert!(head.1.y < trunk.1.y - 0.1, "{head:?}");
        assert!(head.0.y < SLAG_GOLEM.arms[part::RIGHT][0].y + 0.12);
        // Its legs are less than a third of it, and its fist is bigger than
        // both of them.
        let hip = SLAG_GOLEM.legs.unwrap()[0][0].y;
        assert!(hip < 0.36 * trunk.1.y, "{hip}");
        let girth = |(lo, hi): (Vec3, Vec3)| (hi.x - lo.x) * (hi.z - lo.z);
        let fist = of(part::forearm(part::RIGHT));
        assert!(girth(fist) > 1.5 * girth(of(part::shin(part::RIGHT))));
        // No two sides of it are alike: the right fist is the boulder.
        assert!(girth(fist) > 1.3 * girth(of(part::forearm(part::LEFT))));
        // Its hands hang clear of the floor, and its soles are on it.
        for side in [part::RIGHT, part::LEFT] {
            assert!(of(part::forearm(side)).0.y > 0.12);
            assert!((-1e-4..0.004).contains(&of(part::shin(side)).0.y));
        }
    }

    #[test]
    fn its_fire_is_a_dull_orange_and_shows_through_its_iron_and_its_slag() {
        let body = SLAG_GOLEM_RIG.parts(false);
        let glow = SLAG_GOLEM_RIG.glow_parts().expect("a slag golem glows");
        let mut triangles = 0;
        for (part, (body, glow)) in body.iter().zip(&glow).enumerate() {
            if body.is_empty() {
                assert!(glow.is_empty(), "a glow on part {part}, which it has not");
                continue;
            }
            assert!(!glow.is_empty(), "nothing glows on part {part}");
            triangles += glow.indices.len() / 3;
            for v in &glow.vertices {
                // The coals wear their picture; the rest is plain light.
                assert!(v.layer == layer::PLAIN || v.layer == L);
                if v.layer == layer::PLAIN {
                    let [r, g, b] = v.tint;
                    assert!(r > 2.0 * g && g > 3.0 * b, "{r} {g} {b}");
                }
            }
        }
        assert!(triangles <= 640, "{triangles}");
        // Out of the grate, in front and low, comes most of the light there
        // is in any one place.
        let coals = glow[part::TORSO].vertices.iter().filter(|v| v.layer == L);
        for v in coals {
            let [_, y, z] = v.position;
            assert!(z < -0.15 && (0.4..0.8).contains(&y), "{:?}", v.position);
        }
    }

    #[test]
    fn it_rakes_with_the_hand_it_can_put_in_its_own_grate() {
        // The palm is in the reach of the left hand's tines...
        let hand = bounds(&SLAG_GOLEM_RIG.parts(false)[part::forearm(part::LEFT)]);
        assert!(RAKE_PALM.cmpge(hand.0).all() && RAKE_PALM.cmple(hand.1).all());
        // ...and the arm is long enough to bring it to the bars.
        let [shoulder, elbow, wrist] = SLAG_GOLEM.arms[part::LEFT];
        let reach = shoulder.distance(elbow) + elbow.distance(wrist) + wrist.distance(RAKE_PALM);
        assert!(
            reach > shoulder.distance(Vec3::new(0.0, 0.6, -0.33)),
            "{reach}"
        );
    }
}
