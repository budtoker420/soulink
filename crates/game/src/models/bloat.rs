//! The bloat, what lights up in it as it goes, and what marks its elites.
//!
//! A corpse blown up with its own gas, dragged forward by a gut that hangs
//! over its thighs, its head lolling low out of a hump of swollen shoulders
//! that stands higher than it does. Somebody opened it and sewed it up
//! again: the seam down the gut is pulling apart between the stitches, and
//! that is where it will go. The gas has gone where it could: one arm is a
//! club, the other skin on two sticks, held to the seam; the shins under it
//! all have rotted to the bone. Everything wears a patch of its painted skin
//! ([`crate::textures::bloat`]). Its trunk is the part that swells before it
//! bursts (see [`crate::anim::Pose::swell`]), and then what is behind the
//! stitches shows by its own light ([`bloat_glow`]).

use std::{f32::consts::FRAC_PI_2, ops::Range};

use super::*;
use crate::textures::bloat as skin;

/// The bloat's skin, untinted: its colour is all painted.
const SKIN: Mat = Mat::new(layer::SKIN_BLOAT, 1.0, 1.0, 1.0);
/// Where faces meet at less than this, flesh is rounded off.
const ROUND: f32 = 70.0;

/// A bloat standing under the weight of itself.
pub(super) fn bloat(art: &mut Art) {
    trunk(art);
    laces(art);
    sheet(art);
    art.part(part::HEAD, |art| art.transformed(head_frame(), head));
    club(art);
    stick(art);
    for side in [part::RIGHT, part::LEFT] {
        leg(art, side);
    }
}

/// The bloat's joints, as modelled: the right arm is the swollen one.
pub(super) const BLOAT: Joints = Joints {
    neck: Vec3::new(-0.035, 0.735, -0.1),
    waist: Vec3::new(0.0, 0.4, 0.05),
    arms: [
        [
            Vec3::new(0.2, 0.745, 0.02),
            Vec3::new(0.29, 0.545, 0.02),
            Vec3::new(0.305, 0.35, -0.05),
        ],
        [
            Vec3::new(-0.142, 0.715, -0.025),
            Vec3::new(-0.232, 0.54, 0.005),
            Vec3::new(-0.255, 0.39, -0.11),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.09, 0.36, 0.06),
            Vec3::new(0.125, 0.21, 0.025),
            Vec3::new(0.132, 0.055, 0.05),
        ],
        [
            Vec3::new(-0.09, 0.36, 0.06),
            Vec3::new(-0.125, 0.21, 0.025),
            Vec3::new(-0.132, 0.055, 0.05),
        ],
    ]),
};

// ---------------------------------------------------------------------------
// The trunk.

/// The trunk's rings, from under the gut to the top of the hump: how high,
/// and how far it stands from the upright through the origin to its right,
/// to its left, before it and behind.
const RINGS: [[f32; 5]; 12] = [
    [0.268, 0.1, 0.115, 0.215, 0.02],
    [0.3, 0.165, 0.185, 0.275, 0.07],
    [0.345, 0.2, 0.225, 0.306, 0.115],
    [0.4, 0.218, 0.243, 0.318, 0.14],
    [0.46, 0.222, 0.244, 0.316, 0.155],
    [0.52, 0.217, 0.232, 0.3, 0.165],
    [0.58, 0.2, 0.202, 0.262, 0.165],
    [0.64, 0.184, 0.178, 0.205, 0.172],
    [0.7, 0.187, 0.166, 0.155, 0.19],
    // Over the gut, the hump.
    [0.78, 0.196, 0.138, 0.105, 0.208],
    [0.85, 0.156, 0.088, 0.06, 0.186],
    [0.9, 0.09, 0.045, 0.02, 0.134],
];
/// Where it is closed off under the gut and over the hump.
const UNDER: Vec3 = Vec3::new(-0.01, 0.257, -0.095);
const PEAK: Vec3 = Vec3::new(0.022, 0.922, 0.06);

/// What makes one side of it unlike the other: how far round (from dead
/// ahead towards its right) and how high each swelling or hollow is, how
/// broad both ways, and how far it stands out.
const LUMPS: [[f32; 5]; 9] = [
    // The gut has slid to its left, and stands out over the right hip.
    [-0.55, 0.35, 0.6, 0.09, 0.022],
    [1.05, 0.5, 0.45, 0.08, 0.014],
    // The shoulder the wasted arm hangs from.
    [-1.65, 0.725, 0.55, 0.075, 0.034],
    // Blisters of it under the hump.
    [2.15, 0.79, 0.6, 0.08, 0.026],
    [-2.4, 0.68, 0.45, 0.08, 0.022],
    // What fat it had, slid down its back, and the spine sunk above it.
    [2.3, 0.47, 0.6, 0.09, 0.018],
    [PI, 0.62, 0.35, 0.2, -0.018],
    // Sunk where the ribs are bare.
    [skin::BARED[0], skin::BARED[1], 0.5, 0.09, -0.014],
    [0.75, 0.68, 0.5, 0.06, -0.012],
];

/// The ring at height `y`, between the ones listed.
fn ring_at(y: f32) -> [f32; 5] {
    let i = RINGS
        .windows(2)
        .position(|w| y <= w[1][0])
        .unwrap_or(RINGS.len() - 2);
    let (a, b) = (RINGS[i], RINGS[i + 1]);
    let f = ((y - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f)
}

/// The trunk's skin `a` radians round from dead ahead (towards its right)
/// at height `y`, and `proud` of it. The seam is not cut into it.
fn trunk_at(a: f32, y: f32, proud: f32) -> Vec3 {
    let [_, right, left, front, back] = ring_at(y);
    let (s, c) = a.sin_cos();
    let across = s / if s >= 0.0 { right } else { left };
    let ahead = c / if c >= 0.0 { front } else { back };
    let mut out = across.hypot(ahead).recip() + proud;
    for [at, up, wide, tall, by] in LUMPS {
        let round = (a - at + PI).rem_euclid(TAU) - PI;
        let near = 1.0 - (round / wide).powi(2) - ((y - up) / tall).powi(2);
        out += by * near.max(0.0);
    }
    Vec3::new(out * s, y, -out * c)
}

/// Columns round the trunk but for the five of the seam, towards its right.
const COLUMNS: [f32; 9] = [0.6, 1.0, FRAC_PI_2, 2.3, PI, -2.3, -FRAC_PI_2, -1.0, -0.6];
/// From its left side round the front to its right, with the five of the
/// seam; the rest is its back.
const FRONT_COLUMNS: Range<usize> = 9..19;
const BACK_HALF: Range<usize> = 5..9;

/// How far the bottom of the seam lies under its lips, against how far it
/// gapes, and how far the lips are turned out.
const SUNK: f32 = 0.4;
const LIP: f32 = 0.09;

/// A point in the seam at height `y`, `across` it from its right lip (1) to
/// its left (-1), `proud` of what is there.
fn in_seam(y: f32, across: f32, proud: f32) -> Vec3 {
    let [middle, gape] = skin::seam_at(y);
    let deep = LIP * across.abs() - SUNK * (1.0 - across.abs());
    trunk_at(middle + across * gape.max(0.012), y, gape * deep + proud)
}

/// The trunk: the gut, slack and lopsided, with the seam gaping down it,
/// running up into the hump of the back.
fn trunk(art: &mut Art) {
    let n = COLUMNS.len() + 5;
    let mut rings = vec![vec![UNDER; n]];
    for [y, ..] in RINGS {
        let [middle, gape] = skin::seam_at(y);
        let beside = gape.max(0.012) + 0.11;
        let mut ring = vec![
            in_seam(y, 0.0, 0.0),
            in_seam(y, 1.0, 0.0),
            trunk_at(middle + beside, y, 0.0),
        ];
        ring.extend(COLUMNS.map(|a| trunk_at(a, y, 0.0)));
        ring.push(trunk_at(middle - beside, y, 0.0));
        ring.push(in_seam(y, -1.0, 0.0));
        rings.push(ring);
    }
    rings.push(vec![PEAK; n]);
    let [foot, top] = skin::TRUNK_SPAN;
    art.smooth(ROUND, |art| {
        for (rect, middle, columns) in [
            (skin::TRUNK, Vec3::NEG_Z, FRONT_COLUMNS),
            (skin::BACK, Vec3::Z, BACK_HALF),
        ] {
            art.wrapped(
                layer::SKIN_BLOAT,
                rect,
                Vec3::Y * foot,
                Vec3::Y * top,
                middle,
                PI,
                |art| shell(art, &rings, columns, SKIN),
            );
        }
    });
}

/// A thing bent along `path`, wearing `rect` along it.
fn bent(art: &mut Art, path: &[(Vec3, f32, f32)], sides: usize, rect: Rect, hint: Vec3) {
    let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
    art.smooth(ROUND, |art| {
        along_path(art, layer::SKIN_BLOAT, rect, &line, hint, |art| {
            art.sweep(path, sides, 0.0, hint, false, SKIN);
        });
    });
}

/// The cord through the lips of the seam: drawn tight across it where it
/// still holds, an end of it hanging where it has gone.
fn laces(art: &mut Art) {
    for (i, (y, holds)) in skin::STITCHES.into_iter().enumerate() {
        let [middle, gape] = skin::seam_at(y);
        let edge = gape.max(0.012) + 0.06;
        // No two of them quite level.
        let slant = 0.09 * (i as f32 * 2.4).sin();
        let at = |across: f32, proud: f32| {
            trunk_at(middle + across * edge, y - slant * across * edge, proud)
        };
        let r = 0.0048;
        if holds {
            let path = [
                (at(1.0, -0.002), r * 0.8, r * 0.8),
                (at(0.0, 0.007), r, r),
                (at(-1.0, -0.002), r * 0.8, r * 0.8),
            ];
            bent(art, &path, 3, skin::CORD, Vec3::Y);
        } else {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (root, bow) = (at(side, -0.002), at(side * 0.5, 0.017));
            let path = [
                (root, r * 0.8, r * 0.8),
                (bow, r, r),
                (bow + Vec3::new(-0.012 * side, -0.042, -0.002), 0.0, 0.0),
            ];
            bent(art, &path, 3, skin::CORD, Vec3::X);
        }
    }
}

// ---------------------------------------------------------------------------
// The winding sheet.

/// What is left of the sheet it was buried in: a turn of it slung under the
/// gut and round the hips, another dragged over the hump like a shawl, and
/// the rags hanging from both.
fn sheet(art: &mut Art) {
    let sling = [
        (0.85, 0.305, 0.022),
        (1.45, 0.33, 0.034),
        (1.95, 0.355, 0.03),
        (2.5, 0.385, 0.046),
        (PI, 0.41, 0.032),
        (TAU - 2.5, 0.44, 0.048),
        (TAU - 1.95, 0.43, 0.028),
        (TAU - 1.45, 0.37, 0.036),
        (TAU - 0.85, 0.32, 0.018),
    ];
    let shawl = [
        (1.2, 0.735, 0.012),
        (1.45, 0.775, 0.036),
        (1.95, 0.805, 0.046),
        (2.5, 0.81, 0.035),
        (PI, 0.79, 0.05),
        (TAU - 2.5, 0.8, 0.034),
        (TAU - 1.95, 0.775, 0.042),
        (TAU - 1.3, 0.72, 0.008),
    ];
    bound(art, &sling);
    bound(art, &shawl);
    // From where, which way it stands off as it falls, how wide, how long.
    let rags = [
        (Vec3::new(-0.01, 0.285, -0.12), Vec3::NEG_Z, 0.075, 0.21),
        (trunk_at(1.3, 0.33, 0.004), Vec3::X, 0.055, 0.17),
        (trunk_at(2.7, 0.39, 0.006), Vec3::Z, 0.085, 0.31),
        (trunk_at(-2.6, 0.43, 0.006), Vec3::Z, 0.075, 0.2),
        (trunk_at(2.3, 0.79, 0.01), Vec3::Z, 0.075, 0.24),
    ];
    for (i, (top, off, wide, long)) in rags.into_iter().enumerate() {
        rag(art, i, top, off, wide, long);
    }
}

/// A turn of the sheet round the trunk through `path`: how far round, how
/// high, and half its width there.
fn bound(art: &mut Art, path: &[(f32, f32, f32)]) {
    let line: Vec<Vec3> = path
        .iter()
        .map(|&(a, y, _)| trunk_at(a, y, 0.008))
        .collect();
    art.smooth(ROUND, |art| {
        along_path(art, layer::SKIN_BLOAT, skin::CLOTH, &line, Vec3::Y, |art| {
            for w in path.windows(2) {
                // Torn along its lower edge, more in one place than the
                // next.
                let edge = |(a, y, half): (f32, f32, f32), up: f32| {
                    let torn = if up < 0.0 {
                        1.0 + 0.55 * (a * 4.3).sin()
                    } else {
                        1.0
                    };
                    trunk_at(a, y + up * half * torn, 0.008)
                };
                art.quad(
                    [
                        edge(w[1], -1.0),
                        edge(w[0], -1.0),
                        edge(w[0], 1.0),
                        edge(w[1], 1.0),
                    ],
                    SKIN,
                );
            }
        });
    });
}

/// A torn strip hanging from `top`, `wide` at its widest and `long`,
/// standing `off` what it hangs against and twisting as it falls. `i` tells
/// it from the others.
fn rag(art: &mut Art, i: usize, top: Vec3, off: Vec3, wide: f32, long: f32) {
    let turn = |k: f32| (i as f32 * 2.1 + k * 1.9).sin();
    let along = off.cross(Vec3::Y);
    let rows: Vec<(Vec3, Vec3)> = [(0.0, 0.5), (0.34, 0.46), (0.7, 0.36), (1.0, 0.1)]
        .into_iter()
        .map(|(f, half)| {
            let at = top - Vec3::Y * (long * f)
                + off * (0.02 * f + 0.012 * f * turn(3.0 * f))
                + along * (0.03 * f * turn(1.0 + f));
            let across = Quat::from_rotation_y(0.7 * f * turn(2.0)) * along;
            // Torn slantwise.
            let across = across + Vec3::Y * (0.5 * f * turn(4.0));
            (at, across * (wide * half))
        })
        .collect();
    let line: Vec<Vec3> = rows.iter().map(|r| r.0).collect();
    along_path(art, layer::SKIN_BLOAT, skin::CLOTH, &line, along, |art| {
        for w in rows.windows(2) {
            let ((a, p), (b, q)) = (w[0], w[1]);
            art.sheet(&[a - p, b - q, b + q, a + p], SKIN, SKIN);
        }
    });
}

// ---------------------------------------------------------------------------
// The head.

/// Where the head hangs: built upright about where it joins the neck, then
/// let fall forward and over to its left.
fn head_frame() -> Affine3A {
    let turn =
        Quat::from_rotation_z(0.3) * Quat::from_rotation_y(0.1) * Quat::from_rotation_x(-0.2);
    Affine3A::from_scale_rotation_translation(Vec3::splat(1.14), turn, BLOAT.neck)
}

/// Columns round the head, in degrees from the front towards its right.
const HEAD_COLUMNS: [f32; 10] = [
    0.0, 28.0, 56.0, 90.0, 135.0, 180.0, 225.0, 270.0, 304.0, 332.0,
];
/// From the right of the face round the front to its left; the rest is
/// behind it.
const FACE_COLUMNS: Range<usize> = 7..13;
const BACK_COLUMNS: Range<usize> = 3..7;

/// The head's rings, upper lip to crown: height, half width, front and back
/// (z).
const HEAD_RINGS: [[f32; 4]; 7] = [
    [-0.012, 0.037, -0.128, -0.03],
    [0.001, 0.043, -0.126, -0.014],
    // Cheekbones.
    [0.014, 0.054, -0.124, -0.002],
    [0.031, 0.05, -0.114, 0.004],
    // The brow.
    [0.05, 0.054, -0.122, 0.004],
    [0.071, 0.044, -0.104, -0.006],
    [0.085, 0.025, -0.08, -0.028],
];

/// A point of the head `deg` round from the front on a ring, `proud` of it.
fn head_point(deg: f32, [y, rx, front, back]: [f32; 4], proud: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    let deep = (back - front) / 2.0 + proud;
    let flat = c.signum() * c.abs().powf(if c > 0.0 { 0.75 } else { 1.0 });
    Vec3::new((rx + proud) * s, y, (front + back) / 2.0 - deep * flat)
}

/// The head: a skull with the skin shrunk onto it, a strip of the sheet
/// bound over its eyes, the jaw come off its hinges and hanging by the
/// cheeks, and the throat under it blown out like a toad's.
fn head(art: &mut Art) {
    let n = HEAD_COLUMNS.len();
    let mut rings = vec![vec![Vec3::new(0.0, -0.014, -0.08); n]];
    for ring in HEAD_RINGS {
        rings.push(HEAD_COLUMNS.map(|d| head_point(d, ring, 0.0)).to_vec());
    }
    rings.push(vec![Vec3::new(0.0, 0.09, -0.055); n]);
    let [half, top, bottom] = skin::FACE_SPAN;
    let face = |art: &mut Art, f: &dyn Fn(&mut Art)| {
        art.projected(
            layer::SKIN_BLOAT,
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
            layer::SKIN_BLOAT,
            skin::SCALP,
            Vec3::new(0.0, foot, z),
            Vec3::new(0.0, crown, z),
            Vec3::Z,
            skin::SCALP_SPREAD,
            |art| shell(art, &rings, BACK_COLUMNS, SKIN),
        );
        face(art, &|art| {
            // The jaw, hanging to one side.
            let jaw = [
                (Vec3::new(0.044, -0.012, -0.036), 0.006, 0.009),
                (Vec3::new(0.043, -0.038, -0.056), 0.007, 0.012),
                (Vec3::new(0.034, -0.062, -0.082), 0.007, 0.012),
                (Vec3::new(0.017, -0.077, -0.104), 0.007, 0.013),
                (Vec3::new(-0.006, -0.081, -0.11), 0.0075, 0.014),
                (Vec3::new(-0.026, -0.073, -0.096), 0.007, 0.013),
                (Vec3::new(-0.041, -0.053, -0.072), 0.007, 0.012),
                (Vec3::new(-0.046, -0.018, -0.042), 0.006, 0.009),
            ];
            let hint = Vec3::new(0.0, 1.0, -1.0).normalize();
            art.sweep(&jaw, 3, PI, hint, true, SKIN);
            // What is left of either cheek, holed between.
            for (sx, low) in [(1.0, -0.06), (-1.0, -0.068)] {
                let at = |x: f32, y: f32, z: f32| Vec3::new(sx * x, y, z);
                let back = [at(0.047, 0.004, -0.04), at(0.047, -0.03, -0.05)];
                let front = [at(0.047, 0.004, -0.076), at(0.043, -0.03, -0.062)];
                let rag = [at(0.04, 0.0, -0.1), at(0.036, low, -0.092)];
                art.sheet(&[back[0], back[1], front[1], front[0]], SKIN, SKIN);
                art.sheet(&[front[0], front[1], rag[1]], SKIN, SKIN);
                art.sheet(&[front[0], rag[1], rag[0]], SKIN, SKIN);
            }
        });
        // The neck, from inside the hump to under the skull, and the throat.
        let neck = [
            (Vec3::new(0.03, 0.035, 0.1), 0.066, 0.06),
            (Vec3::new(0.0, 0.012, -0.03), 0.045, 0.042),
        ];
        art.wrapped(
            layer::SKIN_BLOAT,
            skin::SCALP,
            neck[1].0,
            neck[0].0,
            Vec3::NEG_Y,
            TAU,
            |art| art.sweep(&neck, 6, PI / 6.0, Vec3::NEG_Y, false, SKIN),
        );
        art.wrapped(
            layer::SKIN_BLOAT,
            skin::SAC,
            Vec3::new(0.0, -0.1, -0.035),
            Vec3::new(0.0, -0.01, -0.035),
            Vec3::NEG_Z,
            TAU,
            |art| {
                let middle = Vec3::new(-0.004, -0.058, -0.032);
                art.ball(middle, Vec3::new(0.058, 0.048, 0.056), 6, 3, SKIN);
            },
        );
    });
    art.projected(
        layer::SKIN_BLOAT,
        skin::MAW,
        Vec3::new(0.038, -0.004, 0.0),
        Vec3::new(-0.076, 0.0, 0.0),
        Vec3::new(0.0, -0.076, 0.0),
        |art| {
            let throat = std::array::from_fn(|i| {
                let x = sign(i, 0);
                match (i & 2 != 0, i & 4 != 0) {
                    // Front bottom, front top, back bottom, back top.
                    (false, false) => Vec3::new(x * 0.022 - 0.004, -0.075, -0.094),
                    (true, false) => Vec3::new(x * 0.032, -0.008, -0.108),
                    (false, true) => Vec3::new(x * 0.036, -0.05, -0.05),
                    (true, true) => Vec3::new(x * 0.036, -0.008, -0.05),
                }
            });
            art.hexa(throat, SKIN);
        },
    );
    // Long in the tooth, the gums gone: a few left above, fewer below.
    for (x, z, long, lean) in [
        (0.005, -0.126, 0.014, 0.001),
        (0.0135, -0.123, 0.019, -0.002),
        (-0.007, -0.126, 0.01, 0.002),
        (-0.016, -0.121, 0.0205, 0.002),
        (-0.0245, -0.114, 0.012, -0.002),
    ] {
        let base = Vec3::new(x, -0.008, z);
        fang(art, base, base + Vec3::new(lean, -long, 0.002), 0.0044);
    }
    for (x, y, z, long) in [
        (0.02, -0.068, -0.1, 0.019),
        (0.006, -0.073, -0.107, 0.012),
        (-0.018, -0.07, -0.102, 0.021),
        (-0.03, -0.061, -0.09, 0.012),
    ] {
        let base = Vec3::new(x, y, z);
        fang(art, base, base + Vec3::new(-0.12 * x, long, -0.003), 0.0044);
    }
    // The blindfold, bound tight, slanting, an end of it hanging.
    let row = |lift: f32| -> Vec<Vec3> {
        HEAD_COLUMNS
            .map(|d| {
                let y = skin::EYE[1] + lift + 0.007 * d.to_radians().sin();
                let i = HEAD_RINGS
                    .windows(2)
                    .position(|w| y <= w[1][0])
                    .unwrap_or(HEAD_RINGS.len() - 2);
                let (a, b) = (HEAD_RINGS[i], HEAD_RINGS[i + 1]);
                let f = (y - a[0]) / (b[0] - a[0]);
                head_point(d, std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f), 0.0055)
            })
            .to_vec()
    };
    let (low, high) = (row(-0.0165), row(0.0165));
    art.wrapped(
        layer::SKIN_BLOAT,
        skin::BLIND,
        Vec3::new(0.0, skin::EYE[1] - 0.018, -0.06),
        Vec3::new(0.0, skin::EYE[1] + 0.018, -0.06),
        Vec3::NEG_Z,
        TAU,
        |art| art.smooth(ROUND, |art| shell(art, &[low, high], 0..n, SKIN)),
    );
    let knot = Vec3::new(0.056, 0.036, -0.045);
    rag(art, 9, knot, Vec3::X, 0.024, 0.1);
}

/// A tooth from its root at `base` to its point at `tip`.
fn fang(art: &mut Art, base: Vec3, tip: Vec3, r: f32) {
    along_path(
        art,
        layer::SKIN_BLOAT,
        skin::TOOTH,
        &[base, tip],
        Vec3::NEG_Z,
        |art| art.cone(base, tip, r, 3, SKIN),
    );
}

// ---------------------------------------------------------------------------
// The limbs.

/// How thick a limb is along it: (share of the way down it, half its width
/// from side to side, half its depth from front to back).
type Girth = [(f32, f32, f32)];

/// A limb from `a` (its top) to `b`, as thick as `girth` says, wearing
/// `rect` wrapped round it with its middle facing `front`, and closed off
/// past either end inside whatever it joins.
/// Swollen flesh (more than a hand's breadth through) is lumped.
fn limb(art: &mut Art, a: Vec3, b: Vec3, girth: &Girth, sides: usize, rect: Rect, front: Vec3) {
    let way = (b - a).normalize();
    let (first, last) = (girth[0].1, girth[girth.len() - 1].1);
    let mut path = vec![(a - way * (0.8 * first), 0.0, 0.0)];
    path.extend(girth.iter().map(|&(f, rx, rz)| (a.lerp(b, f), rx, rz)));
    path.push((b + way * (0.8 * last), 0.0, 0.0));
    art.smooth(ROUND, |art| {
        art.wrapped(layer::SKIN_BLOAT, rect, b, a, front, TAU, |art| {
            let from = art.mesh.vertices.len();
            art.sweep(&path, sides, PI / sides as f32, Vec3::Z, false, SKIN);
            for v in &mut art.mesh.vertices[from..] {
                let p = Vec3::from(v.position);
                let off = p - a - way * (p - a).dot(way);
                let fat = smooth_step((off.length() - 0.045) / 0.03);
                let lump = (p.y * 67.0 + 2.0).sin() * (p.z * 49.0 - p.x * 38.0).sin();
                v.position = (p + off * (0.17 * fat * lump)).to_array();
            }
        });
    });
}

/// 0 up to 0, 1 from 1 on, and eased between.
fn smooth_step(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A knob of bone come through the skin at `at`, along `dir`.
fn knob(art: &mut Art, at: Vec3, dir: Vec3, long: f32, r: f32) {
    let path = [
        (at, r, r),
        (at + dir * (long * 0.7), r * 0.95, r * 0.8),
        (at + dir * long, 0.0, 0.0),
    ];
    bent(art, &path, 4, skin::BONE_END, Vec3::Y);
}

/// The swollen arm, on its right: hung from the hump like a sack, thicker
/// the further down it goes, ending in a fist it can only just close.
fn club(art: &mut Art) {
    let [shoulder, elbow, wrist] = BLOAT.arms[part::RIGHT];
    art.part(part::arm(part::RIGHT), |art| {
        let girth = [
            (-0.24, 0.05, 0.062),
            (0.02, 0.078, 0.092),
            (0.38, 0.076, 0.084),
            (0.72, 0.064, 0.07),
            (1.0, 0.062, 0.066),
        ];
        limb(art, shoulder, elbow, &girth, 7, skin::ARM, Vec3::X);
    });
    art.part(part::forearm(part::RIGHT), |art| {
        let girth = [
            (0.0, 0.064, 0.068),
            (0.3, 0.08, 0.088),
            (0.62, 0.088, 0.096),
            (0.9, 0.066, 0.074),
            (1.0, 0.054, 0.06),
        ];
        limb(art, elbow, wrist, &girth, 8, skin::FOREARM, Vec3::X);
        art.smooth(ROUND, |art| fist(art, wrist, (wrist - elbow).normalize()));
    });
}

/// The swollen hand at `wrist`, hanging along `dir`: a slab with four
/// fingers half curled under it, no two as swollen as each other.
fn fist(art: &mut Art, wrist: Vec3, dir: Vec3) {
    let back = (Vec3::X - dir * dir.x).normalize();
    let fore = dir.cross(back).normalize();
    let fore = if fore.z > 0.0 { -fore } else { fore };
    let pad = [
        (wrist - dir * 0.02, 0.05, 0.056),
        (wrist + dir * 0.035, 0.05, 0.068),
        (wrist + dir * 0.078, 0.04, 0.066),
        (wrist + dir * 0.1, 0.0, 0.0),
    ];
    art.wrapped(
        layer::SKIN_BLOAT,
        skin::HAND,
        pad[3].0,
        wrist,
        back,
        TAU,
        |art| art.sweep(&pad, 6, 0.0, fore, false, SKIN),
    );
    for (across, r, long) in [
        (0.05, 0.0215, 0.062),
        (0.017, 0.025, 0.07),
        (-0.018, 0.0195, 0.066),
        (-0.049, 0.0225, 0.05),
    ] {
        let base = wrist + dir * 0.068 + fore * across + back * 0.008;
        let fan = fore * (across * 1.6);
        let knuckle = base + (dir + fan + back * 0.12).normalize() * (long * 0.55);
        let tip = knuckle + (dir * 0.55 + fan * 0.5 - back * 0.8).normalize() * long;
        let path = [(base, r, r), (knuckle, r, r * 0.95), (tip, 0.0, 0.0)];
        claw(art, &path, 4, back);
    }
    // The thumb, across the front of it.
    let base = wrist + dir * 0.015 + fore * 0.05;
    let knuckle = base + (dir * 0.6 + fore * 0.6 - back * 0.3).normalize() * 0.042;
    let tip = knuckle + (dir * 0.8 - back * 0.7 + fore * 0.1).normalize() * 0.045;
    let path = [
        (base, 0.022, 0.024),
        (knuckle, 0.0225, 0.021),
        (tip, 0.0, 0.0),
    ];
    claw(art, &path, 4, back);
}

/// The wasted arm, on its left: two bones with the skin shrunk onto them,
/// the elbow through it, and a long hand splayed against the seam.
fn stick(art: &mut Art) {
    let [shoulder, elbow, wrist] = BLOAT.arms[part::LEFT];
    art.part(part::arm(part::LEFT), |art| {
        let girth = [
            (-0.07, 0.02, 0.022),
            (0.06, 0.03, 0.034),
            (0.3, 0.021, 0.025),
            (0.75, 0.0155, 0.018),
            (1.0, 0.022, 0.023),
        ];
        limb(art, shoulder, elbow, &girth, 5, skin::WASTED, Vec3::NEG_X);
    });
    art.part(part::forearm(part::LEFT), |art| {
        let girth = [
            (0.0, 0.021, 0.022),
            (0.28, 0.021, 0.019),
            (0.8, 0.013, 0.0145),
            (1.0, 0.017, 0.0165),
        ];
        limb(art, elbow, wrist, &girth, 5, skin::WASTED, Vec3::NEG_X);
        let dir = (wrist - elbow).normalize();
        knob(
            art,
            elbow,
            (Vec3::new(-0.5, -0.1, 0.6) - dir * 0.5).normalize(),
            0.036,
            0.0115,
        );
        // Its back is turned out, and the wrist bent to lay its palm to the
        // gut.
        let out = Vec3::new(-1.0, 0.1, -0.25);
        let out = (out - dir * dir.dot(out)).normalize();
        let (s, c) = 0.85f32.sin_cos();
        let (dir, back) = (dir * c - out * s, out * c + dir * s);
        let across = dir.cross(back).normalize();
        art.smooth(ROUND, |art| {
            let knuckles = wrist + dir * 0.052;
            let palm = [
                (wrist, 0.014, 0.012),
                (wrist + dir * 0.03, 0.026, 0.0115),
                (knuckles, 0.025, 0.009),
                (knuckles + dir * 0.006, 0.0, 0.0),
            ];
            art.wrapped(
                layer::SKIN_BLOAT,
                skin::HAND,
                knuckles,
                wrist,
                back,
                TAU,
                |art| art.sweep(&palm, 5, 0.0, back, false, SKIN),
            );
            for (spread, long) in [(-1.5, 0.062), (-0.5, 0.076), (0.5, 0.07), (1.5, 0.056)] {
                let base = knuckles + across * (spread * 0.0135) - dir * 0.004;
                let fan = across * (spread * 0.24);
                let knuckle = base + (dir + fan + back * 0.3).normalize() * (long * 0.5);
                let tip = knuckle + (dir + fan - back * 0.55).normalize() * (long * 0.62);
                let path = [
                    (base, 0.0072, 0.0072),
                    (knuckle, 0.0076, 0.0076),
                    (tip, 0.0, 0.0),
                ];
                claw(art, &path, 3, back);
            }
            let front = if across.y > 0.0 { across } else { -across };
            let base = wrist + dir * 0.016 + front * 0.016;
            let knuckle = base + (dir * 0.6 + front * 0.8).normalize() * 0.03;
            let tip = knuckle + (dir * 0.9 + front * 0.3 - back * 0.4).normalize() * 0.032;
            let path = [
                (base, 0.0078, 0.0078),
                (knuckle, 0.0072, 0.0072),
                (tip, 0.0, 0.0),
            ];
            claw(art, &path, 3, back);
        });
    });
}

/// A finger or a toe along `path`, thinning to the point of its nail, which
/// faces `up`.
fn claw(art: &mut Art, path: &[(Vec3, f32, f32)], sides: usize, up: Vec3) {
    let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
    along_path(art, layer::SKIN_BLOAT, skin::FINGER, &line, up, |art| {
        art.sweep(path, sides, 0.0, up, false, SKIN);
    });
}

/// The leg on `side`: a shrunk thigh, a shin rotted thin, and a great bare
/// foot spread flat by what it has to carry. The left knee has come
/// through.
fn leg(art: &mut Art, side: usize) {
    let [hip, knee, ankle] = BLOAT.legs.expect("the bloat has legs")[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = Vec3::new(sx, 0.0, 0.0);
    art.part(part::thigh(side), |art| {
        let girth = [
            (0.0, 0.07, 0.074),
            (0.45, 0.055, 0.058),
            (1.0, 0.037, 0.039),
        ];
        limb(art, hip, knee, &girth, 6, skin::THIGH, out);
    });
    art.part(part::shin(side), |art| {
        let girth = [
            (0.0, 0.0375, 0.039),
            (0.3, 0.029, 0.033),
            (0.72, 0.0205, 0.0225),
            (1.0, 0.03, 0.031),
        ];
        limb(art, knee, ankle, &girth, 6, skin::SHIN, Vec3::NEG_Z);
        if side == part::LEFT {
            let front = Vec3::new(-0.12, 0.2, -1.0).normalize();
            knob(art, knee + front * 0.018, front, 0.034, 0.019);
        }
        foot(art, ankle, sx);
    });
}

/// A foot under `ankle`, turned out, its toes spread and gripping.
fn foot(art: &mut Art, ankle: Vec3, sx: f32) {
    let ground = Vec3::new(ankle.x, 0.0, ankle.z);
    let ahead = Vec3::new(0.34 * sx, 0.0, -1.0).normalize();
    let across = Vec3::new(-ahead.z, 0.0, ahead.x);
    let heel = ground - ahead * 0.034 + Vec3::Y * 0.027;
    let ball = ground + ahead * 0.094 + Vec3::Y * 0.018;
    let path = [
        (heel - ahead * 0.014, 0.0, 0.0),
        (heel, 0.03, 0.027),
        (ground + ahead * 0.03 + Vec3::Y * 0.03, 0.039, 0.03),
        (ball, 0.055, 0.018),
        (ball + ahead * 0.014, 0.0, 0.0),
    ];
    art.smooth(ROUND, |art| {
        art.wrapped(
            layer::SKIN_BLOAT,
            skin::FOOT,
            heel,
            ball,
            Vec3::Y,
            TAU,
            |art| art.sweep(&path, 6, 0.0, Vec3::Y, false, SKIN),
        );
        // From the great toe, on the inside, out to the least.
        for (k, (r, long)) in [
            (0.0165, 0.05),
            (0.0125, 0.053),
            (0.0125, 0.046),
            (0.0115, 0.04),
            (0.0115, 0.031),
        ]
        .into_iter()
        .enumerate()
        {
            let place = (k as f32 - 2.0) * sx;
            let base = ball + across * (place * 0.0225) - ahead * (0.004 * k as f32)
                + Vec3::Y * (r - 0.018);
            let way = (ahead + across * (place * 0.2)).normalize();
            let knuckle = base + way * (long * 0.45) + Vec3::Y * 0.009;
            let tip = base + way * long + Vec3::Y * (0.003 - r);
            let path = [(base, r, r), (knuckle, r, r * 0.95), (tip, 0.0, 0.0)];
            claw(art, &path, 3, Vec3::Y);
        }
    });
}

// ---------------------------------------------------------------------------
// What lights up as it goes.

/// What is behind the stitches at its brightest, and the raw edge of it. In
/// linear light: sick, never white.
const HEART: Vec3 = Vec3::new(0.74, 0.8, 0.08);
const EDGE: Vec3 = Vec3::new(0.34, 0.12, 0.015);

/// What lights up in a bloat about to burst: all down the seam under the
/// cord, and up out of its throat. Only light, to be drawn over the body by
/// the same transforms, and only as it swells (see
/// [`crate::anim::glow_of`]).
pub(super) fn bloat_glow(art: &mut Art) {
    let rows: Vec<[(Vec3, Vec3); 3]> = [
        0.315, 0.345, 0.37, 0.4, 0.43, 0.46, 0.49, 0.52, 0.55, 0.58, 0.61, 0.64, 0.68,
    ]
    .into_iter()
    .map(|y| {
        [
            (in_seam(y, 0.9, 0.003), EDGE),
            (in_seam(y, 0.0, 0.007), HEART),
            (in_seam(y, -0.9, 0.003), EDGE),
        ]
    })
    .collect();
    for w in rows.windows(2) {
        for k in 0..2 {
            light(art, [w[0][k], w[1][k], w[1][k + 1]], Vec3::NEG_Z);
            light(art, [w[0][k], w[1][k + 1], w[0][k + 1]], Vec3::NEG_Z);
        }
    }
    art.part(part::HEAD, |art| {
        art.transformed(head_frame(), |art| {
            let rim = [
                (0.024, -0.014, -0.1095),
                (-0.024, -0.014, -0.1095),
                (-0.03, -0.045, -0.1025),
                (-0.018, -0.068, -0.0975),
                (0.012, -0.068, -0.0975),
                (0.026, -0.045, -0.1025),
            ]
            .map(|(x, y, z)| (Vec3::new(x, y, z), EDGE * 0.5));
            let heart = (Vec3::new(-0.002, -0.046, -0.104), HEART * 0.8);
            for k in 0..rim.len() {
                light(art, [heart, rim[k], rim[(k + 1) % rim.len()]], Vec3::NEG_Z);
            }
        });
    });
}

// ---------------------------------------------------------------------------
// The elite's marks.

/// Its iron, darker than what it is driven into.
const RUST: Mat = Mat::new(layer::SKIN_BLOAT, 0.72, 0.7, 0.72);

/// What marks an elite bloat: the irons somebody put on it to keep it in. A
/// hoop forced on round the gut over the seam, and coffin nails as long as a
/// hand driven into the hump and through the skull.
pub(super) fn bloat_elite_gear(art: &mut Art) {
    let around: Vec<f32> = [0.0, 0.3]
        .into_iter()
        .chain(COLUMNS)
        .chain([-0.3])
        .collect();
    let n = around.len();
    // Not level: it was hammered on.
    let row = |y: f32, proud: f32| -> Vec<Vec3> {
        around
            .iter()
            .map(|&a| trunk_at(a, y + 0.022 * a.sin() - 0.012 * a.cos(), proud))
            .collect()
    };
    let rings = [row(0.476, -0.012), row(0.482, 0.02), row(0.536, 0.018)];
    // Four plates riveted end to end.
    let quarter = |a: f32| around.iter().position(|&b| b == a).expect("a column there");
    let ends = [0.0, FRAC_PI_2, PI, -FRAC_PI_2].map(quarter);
    for (i, middle) in [
        Vec3::new(1.0, 0.0, -1.0),
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(-1.0, 0.0, 1.0),
        Vec3::new(-1.0, 0.0, -1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let columns = ends[i]..ends.get(i + 1).copied().unwrap_or(n);
        art.wrapped(
            layer::SKIN_BLOAT,
            skin::IRON,
            Vec3::Y * 0.445,
            Vec3::Y * 0.56,
            middle,
            FRAC_PI_2,
            |art| shell(art, &rings, columns, RUST),
        );
    }
    for (a, y, lean, long) in [
        (2.1, 0.87, Vec3::new(0.5, 1.0, 0.2), 0.15),
        (-2.2, 0.83, Vec3::new(-0.7, 1.0, 0.25), 0.15),
        // And through the hoop, to hold it there.
        (0.62, 0.515, Vec3::new(0.7, 0.2, -1.0), 0.1),
        (-1.0, 0.495, Vec3::new(-1.0, 0.1, -0.7), 0.09),
    ] {
        nail(art, trunk_at(a, y, -0.02), lean.normalize(), long, 0.018);
    }
    art.part(part::HEAD, |art| {
        art.transformed(head_frame(), |art| {
            let way = Vec3::new(0.35, 1.0, -0.25).normalize();
            nail(art, Vec3::new(0.012, 0.066, -0.075), way, 0.09, 0.0125);
        });
    });
}

/// A square iron nail driven in at `at`, standing out `long` along `way`
/// from there to its head.
fn nail(art: &mut Art, at: Vec3, way: Vec3, long: f32, r: f32) {
    let head = at + way * long;
    art.wrapped(
        layer::SKIN_BLOAT,
        skin::IRON,
        at,
        head,
        Vec3::NEG_Z,
        TAU,
        |art| {
            art.tube(at, head, r * 0.6, r, 4, RUST);
            let cap = along(head - way * 0.004, head + way * 0.012, 1.0, 1.0);
            art.lathe(cap, &[(0.0, r * 2.0), (1.0, r * 1.4)], 4, 0.6, RUST);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &MeshData) -> impl Iterator<Item = Vec3> + '_ {
        mesh.vertices.iter().map(|v| Vec3::from(v.position))
    }

    fn span(mesh: &MeshData) -> (Vec3, Vec3) {
        points(mesh).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }

    #[test]
    fn the_bloat_wears_its_painted_skin_and_counts_its_triangles() {
        let plain = build(Model::Bloat);
        let elite = build_elite(Model::Bloat).unwrap();
        for mesh in [&plain, &elite] {
            assert!(mesh.vertices.iter().all(|v| v.layer == layer::SKIN_BLOAT));
        }
        let p = plain.indices.len() / 3;
        assert!((900..=1600).contains(&p), "{p}");
    }

    #[test]
    fn the_bloat_is_a_gut_under_a_hump_with_its_head_hung_between() {
        let parts = build_parts(Model::Bloat, false).unwrap();
        let (trunk, head) = (span(&parts[part::TORSO]), span(&parts[part::HEAD]));
        // The gut is out in front of the face and hangs over the thighs;
        // the hump stands higher than the crown.
        assert!(trunk.0.z < head.0.z - 0.05, "{trunk:?} {head:?}");
        assert!(trunk.1.x - trunk.0.x > 0.42);
        let [hip, knee, _] = BLOAT.legs.unwrap()[0];
        assert!(UNDER.y < hip.y - 0.08 && UNDER.y > knee.y);
        assert!(trunk.1.y > head.1.y + 0.04, "{trunk:?} {head:?}");
        // And it is no wider than what the fight takes it to be.
        let radius = EnemyKind::Bloat.base().radius;
        assert!(trunk.1.x < radius && -trunk.0.x < radius && -trunk.0.z < radius);
    }

    #[test]
    fn one_arm_is_a_club_and_the_other_a_stick() {
        // The breadth of each forearm half way down it.
        let parts = build_parts(Model::Bloat, false).unwrap();
        let [club, stick] = [part::RIGHT, part::LEFT].map(|side| {
            let [_, elbow, wrist] = BLOAT.arms[side];
            let way = (wrist - elbow).normalize();
            points(&parts[part::forearm(side)])
                .filter(|p| (0.05..0.13).contains(&(*p - elbow).dot(way)))
                .map(|p| (p - elbow).cross(way).length())
                .fold(0.0, f32::max)
        });
        assert!(club > 3.5 * stick, "{club} {stick}");
    }

    #[test]
    fn what_lights_up_lies_in_the_seam_and_is_never_white() {
        let glow = BLOAT_RIG.glow_parts().expect("a bloat lights up");
        for (i, mesh) in glow.iter().enumerate() {
            assert_eq!(mesh.is_empty(), i != part::TORSO && i != part::HEAD);
            for v in &mesh.vertices {
                assert_eq!(v.layer, layer::PLAIN);
                assert!(v.tint[2] < 0.2 * v.tint[0], "{:?}", v.tint);
            }
        }
        // Behind the cord, wherever the cord still holds.
        for (y, holds) in skin::STITCHES {
            let [middle, _] = skin::seam_at(y);
            let lit = in_seam(y, 0.0, 0.007);
            assert!(!holds || lit.z > trunk_at(middle, y, 0.007).z, "{y}");
        }
    }
}
