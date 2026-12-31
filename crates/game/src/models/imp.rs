//! The imp, what glows in it, and what marks its elites.
//!
//! A small, hunched, horned thing out of the Burning Deep, a child's height:
//! a big low head on a bent back, with stub horns, ears like a bat's, a long
//! nose and a mouth of needles; long thin arms with big hands, legs folded
//! to jump, a bare tail curling up behind it. Its hide
//! ([`crate::textures::imp`]) is slag gone cold, split here and there down to
//! where it is not. What shows in the splits, and its eyes, is a mesh of its
//! own ([`imp_glow`]), standing just proud of the hide and drawn unlit.

use std::ops::Range;

use super::*;
use crate::textures::imp as skin;

/// The imp's hide, untinted: its colour is all painted.
const SKIN: Mat = Mat::new(layer::SKIN_IMP, 1.0, 1.0, 1.0);
/// Where faces meet at less than this, the hide is rounded off.
const ROUND: f32 = 80.0;

/// An imp crouched on its toes, its head thrust forward and its hands
/// hanging by its knees.
pub(super) fn imp(art: &mut Art) {
    torso(art);
    art.part(part::HEAD, head);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
    }
}

/// The imp's joints, as modelled.
pub(super) const IMP: Joints = Joints {
    neck: Vec3::new(0.0, 0.392, -0.062),
    waist: HIPS,
    arms: [
        [
            Vec3::new(0.074, 0.362, -0.03),
            Vec3::new(0.108, 0.244, -0.008),
            Vec3::new(0.112, 0.146, -0.1),
        ],
        [
            Vec3::new(-0.074, 0.362, -0.03),
            Vec3::new(-0.108, 0.244, -0.008),
            Vec3::new(-0.112, 0.146, -0.1),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.042, 0.2, 0.055),
            Vec3::new(0.066, 0.13, -0.04),
            Vec3::new(0.07, 0.04, 0.025),
        ],
        [
            Vec3::new(-0.042, 0.2, 0.055),
            Vec3::new(-0.066, 0.13, -0.04),
            Vec3::new(-0.07, 0.04, 0.025),
        ],
    ]),
};

/// Where a gob of fire sits in the imp's right hand, in its own model space
/// as it is modelled: in the cup of the fingers, under the wrist. The
/// forearm carries it.
pub const IMP_PALM: Vec3 = Vec3::new(0.108, 0.108, -0.142);

// ---------------------------------------------------------------------------
// The trunk.

/// The trunk's axis, from the middle of the hips to the base of the neck.
const HIPS: Vec3 = Vec3::new(0.0, 0.2, 0.055);
const NAPE: Vec3 = Vec3::new(0.0, 0.392, -0.045);

/// The way its chest faces: forward and down.
fn trunk_front() -> Vec3 {
    let up = (NAPE - HIPS).normalize();
    Vec3::new(0.0, up.z, -up.y)
}

/// The point `u` of the way up the trunk's axis.
fn axis(u: f32) -> Vec3 {
    HIPS.lerp(NAPE, u)
}

/// Columns round the trunk, in degrees from the chest towards its right.
const TRUNK_COLUMNS: [f32; 14] = [
    0.0, 26.0, 52.0, 76.0, 100.0, 126.0, 153.0, 180.0, 207.0, 234.0, 260.0, 284.0, 308.0, 334.0,
];

/// The trunk's rings, hips to shoulders: how far up the axis, half its
/// width, how far the chest and the back stand from the axis, and how flat
/// the chest is.
const TRUNK_RINGS: [[f32; 5]; 9] = [
    [0.0, 0.045, 0.033, 0.038, 1.0],
    // A tight little belly.
    [0.15, 0.047, 0.041, 0.039, 1.0],
    [0.3, 0.048, 0.046, 0.039, 1.0],
    [0.43, 0.049, 0.041, 0.043, 1.0],
    // The ribs.
    [0.56, 0.057, 0.043, 0.053, 0.9],
    [0.7, 0.066, 0.043, 0.067, 0.9],
    // The hunch behind the shoulders.
    [0.84, 0.071, 0.037, 0.074, 1.0],
    [0.94, 0.054, 0.028, 0.055, 1.0],
    [1.01, 0.034, 0.021, 0.034, 1.0],
];

/// The ring at `v` between those of `rings`, whose first numbers climb.
fn ring_at(rings: &[[f32; 5]], v: f32) -> [f32; 5] {
    let i = rings
        .windows(2)
        .position(|w| v <= w[1][0])
        .unwrap_or(rings.len() - 2);
    let (a, b) = (rings[i], rings[i + 1]);
    let f = ((v - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f)
}

/// A point of the trunk `deg` round from the chest on a ring.
fn trunk_point(deg: f32, [u, rx, chest, back, flat]: [f32; 5]) -> Vec3 {
    let a = deg.to_radians();
    let c = a.cos();
    let out = if c >= 0.0 {
        chest * c.powf(flat)
    } else {
        back * c
    };
    axis(u) + Vec3::X * (rx * a.sin()) + trunk_front() * out
}

/// The shards standing out of the imp's hunch: where each is rooted, just
/// under the hide, and which way it points.
fn shards() -> [(Vec3, Vec3); 5] {
    let up = (NAPE - HIPS).normalize();
    let back = -trunk_front();
    [0.36, 0.52, 0.66, 0.79, 0.91].map(|u| {
        let ring = ring_at(&TRUNK_RINGS, u);
        (
            axis(u) + back * (ring[3] - 0.008),
            (back * 0.85 + up * 0.35).normalize(),
        )
    })
}

/// The trunk: hips, belly, ribs and hunch, a row of slag shards down the
/// spine, and the tail.
fn torso(art: &mut Art) {
    let front = trunk_front();
    let n = TRUNK_COLUMNS.len();
    let mut rings: Vec<Vec<Vec3>> = vec![vec![axis(-0.06) + front * 0.006; n]];
    for ring in TRUNK_RINGS {
        rings.push(
            TRUNK_COLUMNS
                .iter()
                .map(|&d| trunk_point(d, ring))
                .collect(),
        );
    }
    rings.push(vec![axis(1.045) - front * 0.006; n]);
    let [foot, top] = skin::TORSO_SPAN;
    art.smooth(ROUND, |art| {
        art.wrapped(
            layer::SKIN_IMP,
            skin::TORSO,
            axis(foot),
            axis(top),
            front,
            TAU,
            |art| shell(art, &rings, 0..n, SKIN),
        );
    });
    for (i, (at, dir)) in shards().into_iter().enumerate() {
        let long = [0.022, 0.028, 0.034, 0.036, 0.028][i];
        spur(art, at, dir, long, 0.013, skin::SHARD);
    }
    let path = [
        (axis(0.02), 0.015, 0.015),
        (Vec3::new(0.0, 0.176, 0.112), 0.0105, 0.0105),
        (Vec3::new(0.008, 0.16, 0.152), 0.0088, 0.0088),
        (Vec3::new(0.022, 0.164, 0.194), 0.0074, 0.0074),
        (Vec3::new(0.034, 0.192, 0.228), 0.0062, 0.0062),
        (Vec3::new(0.034, 0.23, 0.244), 0.005, 0.005),
        (Vec3::new(0.02, 0.262, 0.238), 0.0038, 0.0038),
        (Vec3::new(0.004, 0.274, 0.216), 0.0, 0.0),
    ];
    bent(art, &path, 4, skin::TAIL, Vec3::X, Vec3::Y);
}

/// A thing bent along `path`, smooth, wearing `rect` along it with the top
/// of the patch to `up`. `hint` as for [`Art::sweep`].
fn bent(art: &mut Art, path: &[(Vec3, f32, f32)], sides: usize, rect: Rect, hint: Vec3, up: Vec3) {
    let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
    art.smooth(ROUND, |art| {
        along_path(art, layer::SKIN_IMP, rect, &line, up, |art| {
            art.sweep(path, sides, 0.0, hint, true, SKIN);
        });
    });
}

/// A spur standing out of the hide at `at`, pointing along `dir`, `long`
/// and `r` round at its root, wearing `rect`: broken, so its edges are
/// sharp.
fn spur(art: &mut Art, at: Vec3, dir: Vec3, long: f32, r: f32, rect: Rect) {
    let tip = at + dir * long;
    along_path(art, layer::SKIN_IMP, rect, &[at, tip], Vec3::X, |art| {
        art.cone(at, tip, r, 4, SKIN);
    });
}

// ---------------------------------------------------------------------------
// The head.

/// Columns round the head, in degrees from the front towards its right.
const HEAD_COLUMNS: [f32; 14] = [
    0.0, 18.0, 36.0, 54.0, 72.0, 112.0, 146.0, 180.0, 214.0, 248.0, 288.0, 306.0, 324.0, 342.0,
];
/// From the right of the face round the front to its left; the rest is
/// behind it.
const FACE_COLUMNS: Range<usize> = 10..18;
const BACK_COLUMNS: Range<usize> = 4..10;

/// The head's rings, upper lip to crown: height, half width, front and back
/// (z), and how flat the front is.
const HEAD_RINGS: [[f32; 5]; 9] = [
    [0.403, 0.034, -0.17, -0.108, 0.9],
    [0.412, 0.043, -0.173, -0.09, 0.75],
    // Cheekbones.
    [0.424, 0.051, -0.169, -0.072, 0.65],
    [0.434, 0.05, -0.161, -0.062, 0.55],
    [0.445, 0.05, -0.161, -0.056, 0.55],
    // The brow, jutting.
    [0.456, 0.052, -0.169, -0.054, 0.6],
    [0.472, 0.047, -0.156, -0.056, 0.8],
    [0.487, 0.036, -0.138, -0.066, 1.0],
    [0.496, 0.019, -0.12, -0.082, 1.0],
];

/// A point of the head `deg` round from the front on a ring, with the
/// sockets and the cheeks sunk in.
fn head_point(deg: f32, [y, rx, front, back, flat]: [f32; 5]) -> Vec3 {
    let a = deg.to_radians();
    let middle = (front + back) / 2.0;
    let c = a.cos();
    let z = if c >= 0.0 {
        middle - (middle - front) * c.powf(flat)
    } else {
        middle - (back - middle) * c
    };
    let mut p = Vec3::new(rx * a.sin(), y, z);
    if c > 0.2 {
        let ax = p.x.abs();
        let [ex, ey, ew, eh, _] = skin::EYE;
        let dent = |dx: f32, dy: f32, depth: f32| depth * (1.0 - dx * dx - dy * dy).max(0.0);
        p.z += dent((ax - ex) / (ew * 1.35), (y - ey) / (eh * 1.9), 0.01);
        p.z += dent((ax - 0.035) / 0.013, (y - 0.412) / 0.01, 0.007);
    }
    p
}

/// The front of the head at `x` across and `y` up, as the mesh has it: on
/// the flat between the columns either side.
fn face_at(x: f32, y: f32) -> Vec3 {
    let ring = ring_at(&HEAD_RINGS, y);
    let columns = [-72.0, -54.0, -36.0, -18.0, 0.0, 18.0, 36.0, 54.0, 72.0];
    // The sockets sink only where the head has corners to sink, so the
    // corners of the rings either side are what is measured.
    let i = HEAD_RINGS
        .windows(2)
        .position(|w| y <= w[1][0])
        .unwrap_or(HEAD_RINGS.len() - 2);
    let (lo, hi) = (HEAD_RINGS[i], HEAD_RINGS[i + 1]);
    let f = ((y - lo[0]) / (hi[0] - lo[0])).clamp(0.0, 1.0);
    let at = |deg: f32| head_point(deg, lo).lerp(head_point(deg, hi), f);
    let k = columns
        .windows(2)
        .position(|w| x <= at(w[1]).x)
        .unwrap_or(columns.len() - 2);
    let (a, b) = (at(columns[k]), at(columns[k + 1]));
    let across = ((x - a.x) / (b.x - a.x)).clamp(0.0, 1.0);
    Vec3::new(x.clamp(-ring[1], ring[1]), y, a.lerp(b, across).z)
}

/// The neck and head: a wide, low skull with a jutting brow over deep
/// sockets, a long drooping nose, the mouth hanging open from ear to ear
/// round a row of needles, a long chin, bat's ears and stub horns.
fn head(art: &mut Art) {
    let n = HEAD_COLUMNS.len();
    let mut rings: Vec<Vec<Vec3>> = vec![vec![Vec3::new(0.0, 0.397, -0.142); n]];
    for ring in HEAD_RINGS {
        rings.push(HEAD_COLUMNS.iter().map(|&d| head_point(d, ring)).collect());
    }
    rings.push(vec![Vec3::new(0.0, 0.5, -0.1); n]);
    let [half, top, bottom] = skin::FACE_SPAN;
    let face = |art: &mut Art, f: &dyn Fn(&mut Art)| {
        art.projected(
            layer::SKIN_IMP,
            skin::FACE,
            Vec3::new(half, top, 0.0),
            Vec3::new(-2.0 * half, 0.0, 0.0),
            Vec3::new(0.0, bottom - top, 0.0),
            f,
        );
    };
    let [foot, crown, z] = skin::SCALP_AXIS;
    art.smooth(ROUND, |art| {
        face(art, &|art| shell(art, &rings, FACE_COLUMNS, SKIN));
        art.wrapped(
            layer::SKIN_IMP,
            skin::SCALP,
            Vec3::new(0.0, foot, z),
            Vec3::new(0.0, crown, z),
            Vec3::Z,
            skin::SCALP_SPREAD,
            |art| shell(art, &rings, BACK_COLUMNS, SKIN),
        );
        // The lower jaw, hanging open from its hinges, long in the chin.
        face(art, &|art| {
            let half = [
                (Vec3::new(0.043, 0.419, -0.1), 0.006, 0.009),
                (Vec3::new(0.042, 0.4, -0.112), 0.0065, 0.011),
                (Vec3::new(0.032, 0.385, -0.136), 0.0065, 0.01),
                (Vec3::new(0.016, 0.374, -0.158), 0.006, 0.0095),
            ];
            let mut path: Vec<(Vec3, f32, f32)> = half.to_vec();
            path.push((Vec3::new(0.0, 0.369, -0.167), 0.007, 0.012));
            path.extend(
                half.iter()
                    .rev()
                    .map(|&(p, a, b)| (p * Vec3::new(-1.0, 1.0, 1.0), a, b)),
            );
            art.sweep(
                &path,
                3,
                PI,
                Vec3::new(0.0, 1.0, -1.0).normalize(),
                true,
                SKIN,
            );
        });
        // The neck, from inside the hunch to under the skull.
        let neck = [
            (Vec3::new(0.0, 0.386, -0.03), 0.03, 0.028),
            (Vec3::new(0.0, 0.398, -0.068), 0.024, 0.023),
            (Vec3::new(0.0, 0.414, -0.1), 0.024, 0.022),
        ];
        art.wrapped(
            layer::SKIN_IMP,
            skin::SCALP,
            neck[2].0,
            neck[0].0,
            Vec3::NEG_Y,
            TAU,
            |art| art.sweep(&neck, 6, PI / 6.0, Vec3::NEG_Y, false, SKIN),
        );
    });
    // The nose, long and hooked over the mouth.
    let nose = [
        (Vec3::new(0.0, 0.446, -0.156), 0.0075, 0.007),
        (Vec3::new(0.0, 0.431, -0.18), 0.0085, 0.0075),
        (Vec3::new(0.0, 0.418, -0.201), 0.0065, 0.0065),
        (Vec3::new(0.0, 0.404, -0.207), 0.0, 0.0),
    ];
    bent(art, &nose, 5, skin::SHARD, Vec3::Z, Vec3::Y);
    // The maw between the jaws.
    let [mh, mt, mb] = skin::MOUTH_SPAN;
    art.projected(
        layer::SKIN_IMP,
        skin::MOUTH,
        Vec3::new(mh, mt, 0.0),
        Vec3::new(-2.0 * mh, 0.0, 0.0),
        Vec3::new(0.0, mb - mt, 0.0),
        |art| {
            let throat = std::array::from_fn(|i| {
                let x = sign(i, 0);
                match (i & 2 != 0, i & 4 != 0) {
                    // Front bottom, front top, back bottom, back top.
                    (false, false) => Vec3::new(x * 0.014, 0.376, -0.154),
                    (true, false) => Vec3::new(x * 0.026, 0.405, -0.164),
                    (false, true) => Vec3::new(x * 0.032, 0.4, -0.112),
                    (true, true) => Vec3::new(x * 0.036, 0.414, -0.112),
                }
            });
            art.hexa(throat, SKIN);
        },
    );
    // Needles: a crooked row above, fewer and longer below.
    for (x, z, long, lean) in [
        (0.004, -0.17, 0.009, 0.001),
        (0.013, -0.167, 0.013, -0.001),
        (0.022, -0.16, 0.0095, 0.002),
        (0.03, -0.148, 0.012, -0.002),
        (-0.006, -0.17, 0.0125, 0.001),
        (-0.0145, -0.166, 0.0085, -0.001),
        (-0.023, -0.159, 0.0135, 0.002),
        (-0.0305, -0.147, 0.009, 0.0),
    ] {
        let base = Vec3::new(x, 0.406, z);
        needle(art, base, base + Vec3::new(lean, -long, -0.002), 0.003);
    }
    for (x, y, z, long) in [
        (0.009, 0.376, -0.162, 0.013),
        (0.021, 0.382, -0.151, 0.01),
        (-0.008, 0.376, -0.162, 0.01),
        (-0.0205, 0.382, -0.151, 0.0135),
    ] {
        let base = Vec3::new(x, y, z);
        needle(art, base, base + Vec3::new(-0.1 * x, long, -0.002), 0.0029);
    }
    art.smooth(ROUND, |art| art.mirrored(ear));
    art.mirrored(|art| {
        horn(
            art,
            &[
                (Vec3::new(0.026, 0.474, -0.142), 0.0125),
                (Vec3::new(0.038, 0.511, -0.144), 0.0098),
                (Vec3::new(0.047, 0.545, -0.128), 0.0066),
                (Vec3::new(0.046, 0.572, -0.1), 0.0),
            ],
            5,
        );
    });
}

/// The right ear: a wide thin leaf standing out from the side of the head,
/// a little up and back, cupped forward, drawn out to a point.
fn ear(art: &mut Art) {
    let root = Vec3::new(0.044, 0.436, -0.104);
    let tip = Vec3::new(0.156, 0.487, -0.052);
    let along = tip - root;
    // The way up across the leaf, and its thickness: its front is hollow.
    let up = (Vec3::Y - along * (along.y / along.length_squared())).normalize();
    let out = along.cross(up).normalize();
    let front = if out.z < 0.0 { out } else { -out };
    // How far along, how far above and below the middle its edges are.
    let ribs = [
        (0.0, 0.012, -0.014),
        (0.24, 0.026, -0.027),
        (0.52, 0.024, -0.026),
        (0.78, 0.014, -0.012),
    ];
    let row = |(f, hi, lo): (f32, f32, f32)| {
        let at = root + along * f;
        let cup = 0.007 * (1.0 - f);
        [at + up * lo, at - front * cup, at + up * hi]
    };
    let long = along.length();
    art.projected(
        layer::SKIN_IMP,
        skin::EAR,
        root + up * 0.029,
        along,
        up * -0.058,
        |art| {
            let mut faces = |a: Vec3, b: Vec3, c: Vec3| {
                // Seen from the front, and from behind.
                let (b, c) = if (b - a).cross(c - a).dot(front) > 0.0 {
                    (b, c)
                } else {
                    (c, b)
                };
                art.tri(a, b, c, SKIN);
                let back = -front * (0.004 * (1.0 - (a - root).dot(along) / (long * long)));
                art.tri(a + back, c + back, b + back, SKIN);
            };
            for w in ribs.windows(2) {
                let (p, q) = (row(w[0]), row(w[1]));
                for k in 0..2 {
                    faces(p[k], q[k], q[k + 1]);
                    faces(p[k], q[k + 1], p[k + 1]);
                }
            }
            let last = row(ribs[3]);
            for k in 0..2 {
                faces(last[k], tip, last[k + 1]);
            }
        },
    );
}

/// A horn through `path` of (point, radius), wearing the horn's patch.
fn horn(art: &mut Art, path: &[(Vec3, f32)], sides: usize) {
    let path: Vec<(Vec3, f32, f32)> = path.iter().map(|&(p, r)| (p, r, r)).collect();
    bent(art, &path, sides, skin::HORN, Vec3::Z, Vec3::X);
}

/// A tooth from its root at `base` to its point at `tip`.
fn needle(art: &mut Art, base: Vec3, tip: Vec3, r: f32) {
    along_path(
        art,
        layer::SKIN_IMP,
        skin::TOOTH,
        &[base, tip],
        Vec3::NEG_Z,
        |art| art.cone(base, tip, r, 3, SKIN),
    );
}

// ---------------------------------------------------------------------------
// The limbs.

/// How thick a limb is along it: (share of the way from its top to its
/// foot, radius).
type Girth = [(f32, f32)];

const ARM_GIRTH: [(f32, f32); 4] = [(0.0, 0.0205), (0.4, 0.0165), (0.82, 0.0125), (1.0, 0.0155)];
const FOREARM_GIRTH: [(f32, f32); 4] = [(0.0, 0.015), (0.3, 0.0165), (0.82, 0.0115), (1.0, 0.0125)];
const THIGH_GIRTH: [(f32, f32); 4] = [(0.0, 0.031), (0.35, 0.03), (0.78, 0.02), (1.0, 0.021)];
const SHIN_GIRTH: [(f32, f32); 4] = [(0.0, 0.0195), (0.36, 0.018), (0.8, 0.0125), (1.0, 0.0125)];

/// How thick a limb is `f` of the way down it.
fn girth_at(girth: &Girth, f: f32) -> f32 {
    let i = girth
        .windows(2)
        .position(|w| f <= w[1].0)
        .unwrap_or(girth.len() - 2);
    let ((a, r), (b, q)) = (girth[i], girth[i + 1]);
    r + (q - r) * ((f - a) / (b - a)).clamp(0.0, 1.0)
}

/// A limb from `a` (its top) to `b`, as thick as `girth` says, wearing
/// `rect` wrapped round it with its middle facing `front`. It is closed
/// off in a rounded knob past either end, buried in the next part, so where
/// two parts meet no step shows.
fn limb(art: &mut Art, a: Vec3, b: Vec3, girth: &Girth, sides: usize, rect: Rect, front: Vec3) {
    let way = (b - a).normalize();
    let (first, last) = (girth[0].1, girth[girth.len() - 1].1);
    let mut path = vec![(a - way * (0.9 * first), 0.0, 0.0)];
    path.extend(girth.iter().map(|&(f, r)| (a.lerp(b, f), r, r)));
    path.push((b + way * (0.9 * last), 0.0, 0.0));
    art.smooth(ROUND, |art| {
        art.wrapped(layer::SKIN_IMP, rect, b, a, front, TAU, |art| {
            art.sweep(&path, sides, PI / sides as f32, Vec3::X, true, SKIN);
        });
    });
}

/// +1 for the right side of the body, -1 for the left, and the way out
/// from the body on that side.
fn outward(side: usize) -> (f32, Vec3) {
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    (sx, Vec3::new(sx, 0.0, 0.0))
}

/// The arm on `side`: thin and very long, all cord and knobs, with a hand
/// too big for it.
fn arm(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = IMP.arms[side];
    let (sx, out) = outward(side);
    art.part(part::arm(side), |art| {
        limb(art, shoulder, elbow, &ARM_GIRTH, 5, skin::ARM, out);
    });
    art.part(part::forearm(side), |art| {
        limb(art, elbow, wrist, &FOREARM_GIRTH, 5, skin::FOREARM, out);
        let hang = ((wrist - elbow).normalize() * 0.7 - Vec3::Y * 0.5).normalize();
        art.smooth(ROUND, |art| claw(art, wrist, hang, sx));
    });
}

/// A big hand at `wrist` hanging along `dir`, its back up: a palm, three
/// long fingers and a thumb, half curled, each ending in a claw, so that
/// they make a cup under it.
fn claw(art: &mut Art, wrist: Vec3, dir: Vec3, sx: f32) {
    let knuckles = wrist + dir * 0.034;
    let frame = along(wrist, knuckles, 1.0, 1.0);
    let across = frame.transform_vector3(Vec3::X).normalize();
    let up = frame.transform_vector3(Vec3::Z).normalize();
    // The back of the hand is the side away from the body's front.
    let up = if up.dot(Vec3::new(0.0, 0.7, -0.7)) < 0.0 {
        -up
    } else {
        up
    };
    art.wrapped(
        layer::SKIN_IMP,
        skin::HAND,
        wrist,
        knuckles,
        up,
        TAU,
        |art| {
            art.taper(
                frame,
                -0.15,
                Vec2::new(0.0105, 0.0075),
                1.0,
                Vec2::new(0.0165, 0.0065),
                SKIN,
            );
        },
    );
    for (spread, long) in [(-1.0, 0.9), (0.0, 1.0), (1.0, 0.88)] {
        let base = knuckles + across * (spread * 0.0115) - dir * 0.002;
        let fan = across * (spread * 0.2);
        let p1 = base + (dir + fan - up * 0.3).normalize() * (0.02 * long);
        let p2 = p1 + (dir * 0.5 + fan * 0.5 - up * 0.8).normalize() * (0.017 * long);
        let p3 = p2 + (dir * 0.1 - up).normalize() * (0.016 * long);
        clawed(art, &[base, p1, p2, p3], 0.0053, up);
    }
    let inner = across * -(across.x.signum() * sx);
    let base = wrist + dir * 0.012 + inner * 0.011 - up * 0.003;
    let p1 = base + (dir * 0.5 + inner * 0.65 - up * 0.4).normalize() * 0.018;
    let p2 = p1 + (dir * 0.5 - up).normalize() * 0.015;
    clawed(art, &[base, p1, p2], 0.005, up);
}

/// A finger or toe through `path`, thinning to its claw's point.
fn clawed(art: &mut Art, path: &[Vec3], r: f32, up: Vec3) {
    let last = path.len() - 1;
    let rings: Vec<(Vec3, f32, f32)> = path
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let k = if i == last {
                0.0
            } else {
                r - 0.0006 * i as f32
            };
            (p, k, k)
        })
        .collect();
    along_path(art, layer::SKIN_IMP, skin::FINGER, path, up, |art| {
        art.sweep(&rings, 3, 0.0, up, true, SKIN);
    });
}

/// The leg on `side`: a short bent thigh, a thin shin, and a long foot it
/// goes on the toes of.
fn leg(art: &mut Art, side: usize) {
    let [hip, knee, ankle] = IMP.legs.expect("the imp has legs")[side];
    let (sx, out) = outward(side);
    art.part(part::thigh(side), |art| {
        limb(art, hip, knee, &THIGH_GIRTH, 6, skin::THIGH, out);
    });
    art.part(part::shin(side), |art| {
        limb(art, knee, ankle, &SHIN_GIRTH, 5, skin::SHIN, Vec3::NEG_Z);
        art.smooth(ROUND, |art| foot(art, ankle, sx));
    });
}

/// A long foot under `ankle`: a jutting heel, two big clawed toes splayed.
fn foot(art: &mut Art, ankle: Vec3, sx: f32) {
    let ground = Vec3::new(ankle.x, 0.0, ankle.z);
    let heel = ground + Vec3::new(0.0, 0.014, 0.022);
    let toes = ground + Vec3::new(0.005 * sx, 0.0105, -0.052);
    art.wrapped(
        layer::SKIN_IMP,
        skin::FOOT,
        heel,
        toes,
        Vec3::Y,
        TAU,
        |art| {
            art.beam(
                heel,
                ankle + Vec3::new(0.0, -0.008, -0.004),
                Vec2::new(0.011, 0.013),
                Vec2::new(0.013, 0.012),
                SKIN,
            );
            art.beam(
                ankle + Vec3::new(0.0, -0.019, -0.006),
                toes,
                Vec2::new(0.0135, 0.0095),
                Vec2::new(0.021, 0.007),
                SKIN,
            );
        },
    );
    for dx in [-0.0125, 0.0, 0.0125] {
        let base = toes + Vec3::new(dx, 0.0, 0.004);
        let p1 = base + Vec3::new(dx * 0.6, -0.001, -0.02);
        let p2 = p1 + Vec3::new(dx * 0.3, -0.0075, -0.016);
        clawed(art, &[base, p1, p2], 0.0063, Vec3::Y);
    }
}

// ---------------------------------------------------------------------------
// What glows.

/// How bright the heart of a split is, and its edge, which is all but gone
/// out; then the heart and the rim of an eye. In linear light, for a glow
/// at its full: a soft ember's, never a lamp's.
const HEART: Vec3 = Vec3::new(0.78, 0.2, 0.034);
const EDGE: Vec3 = Vec3::new(0.2, 0.026, 0.006);
const EYE_HEART: Vec3 = Vec3::new(0.95, 0.29, 0.038);
const EYE_RIM: Vec3 = Vec3::new(0.5, 0.085, 0.012);
/// How wide a split glows at its widest, and how far proud of the hide it
/// stands: enough to clear the flats between the hide's corners.
const SPLIT_WIDE: f32 = 0.0062;
const PROUD: f32 = 0.0022;

/// One triangle that is only light, a colour to each corner, turned to face
/// `out`.
pub(super) fn light(art: &mut Art, corners: [(Vec3, Vec3); 3], out: Vec3) {
    let [a, b, c] = corners;
    let (b, c) = if (b.0 - a.0).cross(c.0 - a.0).dot(out) > 0.0 {
        (b, c)
    } else {
        (c, b)
    };
    let first = art.mesh.vertices.len();
    art.tri(a.0, b.0, c.0, Mat::new(layer::PLAIN, 1.0, 1.0, 1.0));
    for (v, (_, tint)) in art.mesh.vertices[first..].iter_mut().zip([a, b, c]) {
        v.tint = tint.to_array();
    }
}

/// The glow down in a split along `line`, whose points are each on the hide
/// with the way out of it there: a thin strip, brightest along its middle,
/// running out to nothing at either end.
fn vein(art: &mut Art, line: &[(Vec3, Vec3)]) {
    let last = line.len() - 1;
    let rows: Vec<[(Vec3, Vec3); 3]> = (0..=last)
        .map(|i| {
            let (at, out) = line[i];
            let way = line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0;
            let side = way.cross(out).normalize();
            let wide = match i {
                0 => 0.12,
                i if i == last => 0.1,
                // No split is the same width all along.
                i => [1.0, 0.72, 0.9][i % 3],
            } * 0.5
                * SPLIT_WIDE;
            // Dying out towards the ends.
            let hot = if i == 0 || i == last { 0.35 } else { 1.0 };
            let at = at + out * PROUD;
            [
                (at + side * wide, EDGE * hot),
                (at, HEART * hot),
                (at - side * wide, EDGE * hot),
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

/// What glows on an imp: its eyes, and what shows down in the splits of its
/// hide. Cut into the same parts as the body it lies on, plain light with
/// its colours in its corners, to be drawn unlit over the hide.
pub(super) fn imp_glow(art: &mut Art) {
    let front = trunk_front();
    for split in skin::TORSO_SPLITS {
        // A corner between every two, so that the strip bends with the
        // trunk's round.
        let mut corners = vec![split[0]];
        for w in split.windows(2) {
            corners.push([0.5 * (w[0][0] + w[1][0]), 0.5 * (w[0][1] + w[1][1])]);
            corners.push(w[1]);
        }
        let line: Vec<(Vec3, Vec3)> = corners
            .into_iter()
            .map(|[deg, u]| {
                // The patch counts towards its left, the trunk to its right.
                let at = trunk_point(-deg, ring_at(&TRUNK_RINGS, u));
                let (s, c) = (-deg.to_radians()).sin_cos();
                (at, (Vec3::X * s + front * c).normalize())
            })
            .collect();
        vein(art, &line);
    }
    art.part(part::HEAD, |art| {
        for split in skin::FACE_SPLITS {
            let line: Vec<(Vec3, Vec3)> = split
                .iter()
                .map(|&[x, y]| {
                    let out = Vec3::new(9.0 * x, 6.0 * (y - 0.44).max(0.0), -1.0);
                    (face_at(x, y), out.normalize())
                })
                .collect();
            vein(art, &line);
        }
        art.mirrored(eye);
    });
    for side in [part::RIGHT, part::LEFT] {
        let (_, out) = outward(side);
        let [shoulder, elbow, wrist] = IMP.arms[side];
        let [hip, knee, ankle] = IMP.legs.expect("the imp has legs")[side];
        type Limb = (usize, [Vec3; 2], &'static Girth, skin::Split, Vec3);
        let limbs: [Limb; 4] = [
            (
                part::arm(side),
                [shoulder, elbow],
                &ARM_GIRTH,
                skin::ARM_SPLIT,
                out,
            ),
            (
                part::forearm(side),
                [elbow, wrist],
                &FOREARM_GIRTH,
                skin::FOREARM_SPLIT,
                out,
            ),
            (
                part::thigh(side),
                [hip, knee],
                &THIGH_GIRTH,
                skin::THIGH_SPLIT,
                out,
            ),
            (
                part::shin(side),
                [knee, ankle],
                &SHIN_GIRTH,
                skin::SHIN_SPLIT,
                Vec3::NEG_Z,
            ),
        ];
        for (of, [a, b], girth, split, front) in limbs {
            // As [`Art::wrapped`] turns the patch round the limb.
            let up = (a - b).normalize();
            let fore = (front - up * up.dot(front)).normalize();
            let round = up.cross(fore);
            let line: Vec<(Vec3, Vec3)> = split
                .iter()
                .map(|&[deg, f]| {
                    let (s, c) = deg.to_radians().sin_cos();
                    let out = fore * c + round * s;
                    (a.lerp(b, f) + out * (0.95 * girth_at(girth, f)), out)
                })
                .collect();
            art.part(of, |art| vein(art, &line));
        }
    }
}

/// The right eye: a slanting almond of ember in its socket.
fn eye(art: &mut Art) {
    let [ex, ey, ew, eh, slant] = skin::EYE;
    let at = |dx: f32, dy: f32| {
        let p = face_at(ex, ey);
        Vec3::new(
            ex + dx * ew,
            ey + dy * eh + slant * dx,
            // Bulging a little, and lying back towards the temple.
            p.z - 0.0062 + 0.004 * (dx * dx + dy * dy) + 0.0035 * dx,
        )
    };
    let rim: Vec<Vec3> = [
        (-1.0, -0.15),
        (-0.4, -0.85),
        (0.4, -0.8),
        (1.0, 0.1),
        (0.4, 0.75),
        (-0.4, 0.55),
    ]
    .into_iter()
    .map(|(dx, dy)| at(dx, dy))
    .collect();
    let heart = at(-0.05, -0.05);
    for k in 0..rim.len() {
        light(
            art,
            [
                (heart, EYE_HEART),
                (rim[k], EYE_RIM),
                (rim[(k + 1) % rim.len()], EYE_RIM),
            ],
            Vec3::NEG_Z,
        );
    }
}

// ---------------------------------------------------------------------------
// The elite's marks.

/// What marks an elite imp: a second pair of horns, great curling ones, a
/// rusted iron collar with a length of broken chain on it, and taller shards
/// down its back.
pub(super) fn imp_elite_gear(art: &mut Art) {
    for (at, dir) in shards().into_iter().skip(1) {
        spur(art, at, dir, 0.07, 0.016, skin::SHARD);
    }
    art.part(part::HEAD, |art| {
        art.mirrored(|art| {
            horn(
                art,
                &[
                    (Vec3::new(0.03, 0.47, -0.128), 0.0165),
                    (Vec3::new(0.062, 0.506, -0.128), 0.0145),
                    (Vec3::new(0.098, 0.546, -0.108), 0.0115),
                    (Vec3::new(0.114, 0.598, -0.076), 0.0085),
                    (Vec3::new(0.1, 0.645, -0.064), 0.005),
                    (Vec3::new(0.076, 0.668, -0.078), 0.0),
                ],
                4,
            );
        });
        collar(art);
    });
}

/// The iron ring round its neck, a spike either side of it, and what is
/// left of the chain that it broke hanging from the front.
fn collar(art: &mut Art) {
    let (a, b) = (Vec3::new(0.0, 0.39, -0.048), Vec3::new(0.0, 0.402, -0.074));
    let frame = along(a, b, 1.0, 1.0);
    art.wrapped(layer::SKIN_IMP, skin::IRON, a, b, Vec3::Y, TAU, |art| {
        art.revolve(
            frame,
            &[(0.0, 0.035), (1.0, 0.034)],
            6,
            PI / 6.0,
            false,
            SKIN,
        );
        let side = frame.transform_vector3(Vec3::X).normalize();
        let mid = a.lerp(b, 0.5);
        for k in [-1.0, 1.0] {
            let base = mid + side * (0.034 * k);
            art.cone(base, base + side * (0.03 * k), 0.0085, 4, SKIN);
        }
        let mut link = mid + Vec3::new(0.0, -0.036, -0.012);
        for k in 0..2 {
            // Links turned square to each other, the last hanging crooked.
            let wide = if k == 0 {
                Vec2::new(0.0062, 0.0026)
            } else {
                Vec2::new(0.0026, 0.0062)
            };
            let next = link + Vec3::new(0.003 * k as f32, -0.017, -0.001);
            art.beam(link, next, wide, wide, SKIN);
            link = next + Vec3::Y * 0.004;
        }
    });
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
    fn the_imp_wears_its_painted_hide_and_counts_its_triangles() {
        let triangles = |elite| {
            let parts = IMP_RIG.parts(elite);
            for mesh in &parts {
                assert!(mesh.vertices.iter().all(|v| v.layer == layer::SKIN_IMP));
            }
            parts.iter().map(|m| m.indices.len() / 3).sum::<usize>()
        };
        let (plain, elite) = (triangles(false), triangles(true));
        assert!((900..=1500).contains(&plain), "{plain}");
        assert!((60..=160).contains(&(elite - plain)), "{}", elite - plain);
    }

    #[test]
    fn it_is_a_child_s_height_and_known_by_its_horns_its_ears_and_its_crouch() {
        let parts = IMP_RIG.parts(false);
        let (head, trunk) = (bounds(&parts[part::HEAD]), bounds(&parts[part::TORSO]));
        assert!((0.55..0.6).contains(&head.1.y), "{}", head.1.y);
        // The horns stand well over the crown, the ears far out past the
        // shoulders, and the face is thrust out ahead of the chest.
        assert!(head.1.y > HEAD_RINGS[8][0] + 0.06);
        assert!(head.1.x > 1.8 * trunk.1.x, "{} {}", head.1.x, trunk.1.x);
        assert!(head.0.z < trunk.0.z - 0.07);
        // The tail curls up behind it, clear of the floor.
        assert!(trunk.1.z > 0.2 && trunk.0.y > 0.14, "{trunk:?}");
        // Its hands hang to its knees, and an elite's horns are bigger.
        let hand = bounds(&parts[part::forearm(part::RIGHT)]);
        assert!(hand.0.y < IMP.legs.unwrap()[0][1].y);
        let elite = bounds(&IMP_RIG.parts(true)[part::HEAD]);
        assert!(elite.1.y > head.1.y + 0.07);
        // Everything rests on the floor.
        let foot = bounds(&parts[part::shin(part::LEFT)]);
        assert!((-1e-4..0.004).contains(&foot.0.y), "{foot:?}");
    }

    #[test]
    fn what_glows_lies_on_the_hide_a_dull_ember_and_never_white() {
        let body = IMP_RIG.parts(false);
        let glow = IMP_RIG.glow_parts().expect("an imp glows");
        let mut triangles = 0;
        for (part, (body, glow)) in body.iter().zip(&glow).enumerate() {
            // The legs between that only a spider has: nothing there at all.
            if body.is_empty() {
                assert!(glow.is_empty(), "a glow on part {part}, which it has not");
                continue;
            }
            assert!(!glow.is_empty(), "nothing glows on part {part}");
            triangles += glow.indices.len() / 3;
            for v in &glow.vertices {
                assert_eq!(v.layer, layer::PLAIN);
                let [r, g, b] = v.tint;
                assert!(r > 2.0 * g && g > 3.0 * b, "{r} {g} {b}");
                // Just proud of the hide: never off in the air, and never
                // sunk far enough into it to be lost.
                let p = Vec3::from(v.position);
                let near = nearest(body, p);
                assert!(near < 0.0095, "part {part}: {near} off the hide at {p}");
            }
        }
        assert!(triangles <= 420, "{triangles}");
        // Its face looks out of two eyes, one to a side.
        let bright: Vec<Vec3> = glow[part::HEAD]
            .vertices
            .iter()
            .filter(|v| v.tint[0] > 0.9)
            .map(|v| Vec3::from(v.position))
            .collect();
        assert!(bright.iter().any(|p| p.x > 0.0) && bright.iter().any(|p| p.x < 0.0));
        // Nothing else of the enemies' does.
        assert!(GHOUL_RIG.glow_parts().is_none());
    }

    #[test]
    fn the_glow_is_not_under_the_hide() {
        // The middle of every strip of light is outside the body: straight
        // out from it there is none of its own part's hide close by.
        let body = IMP_RIG.parts(false);
        let glow = IMP_RIG.glow_parts().unwrap();
        let (mut seen, mut all) = (0, 0);
        for (body, glow) in body.iter().zip(&glow) {
            for t in glow.indices.chunks(3) {
                let p = [0, 1, 2].map(|k| Vec3::from(glow.vertices[t[k] as usize].position));
                let out = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
                let from = (p[0] + p[1] + p[2]) / 3.0;
                all += 1;
                seen += usize::from(!covered(body, from, out));
            }
        }
        assert!(seen as f32 > 0.97 * all as f32, "{seen} of {all}");
    }

    fn corners(mesh: &MeshData) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        mesh.indices
            .chunks(3)
            .map(|t| [0, 1, 2].map(|k| Vec3::from(mesh.vertices[t[k] as usize].position)))
    }

    /// Whether `mesh` is in the way within a finger's breadth of `from`
    /// along `out`.
    fn covered(mesh: &MeshData, from: Vec3, out: Vec3) -> bool {
        corners(mesh).any(|[a, b, c]| {
            let n = (b - a).cross(c - a);
            let d = n.dot(out);
            if d.abs() < 1e-9 {
                return false;
            }
            let t = n.dot(a - from) / d;
            let p = from + out * t;
            let inside = [(a, b), (b, c), (c, a)]
                .iter()
                .all(|(u, v)| (*v - *u).cross(p - *u).dot(n) >= 0.0);
            (0.0..0.006).contains(&t) && inside
        })
    }

    /// How far `p` is from the nearest point of `mesh`'s faces, sampled.
    fn nearest(mesh: &MeshData, p: Vec3) -> f32 {
        let mut best = f32::MAX;
        for [a, b, c] in corners(mesh) {
            for i in 0..=4 {
                for j in 0..=(4 - i) {
                    let (u, v) = (i as f32 / 4.0, j as f32 / 4.0);
                    best = best.min(p.distance(a + (b - a) * u + (c - a) * v));
                }
            }
        }
        best
    }
}
