//! The mourner, and what marks her elites.
//!
//! A dead woman hung with everything she put on to weep in: a veil over her
//! bowed head and shoulders, a rotten black dress falling narrow from the
//! waist to a hem in strings, and out of it two long bare arms. Under the
//! veil is a face with the eyes gone and a jaw that comes open a good deal
//! further than one should. The one pale thing on her besides her skin is a
//! funeral band, knotted at her waist.
//!
//! No two sides of her match, so nothing here is mirrored. She has no legs
//! to show: her skirts hang from the whole of her and swing by themselves
//! ([`MOURNER_HINGES`]), whatever the rest of her is doubled over.

use super::{brute::ring_point, skeleton::along_path, *};
use crate::textures::mourner as skin;

/// Her skin and all she wears, untinted: the picture carries the colour.
const SKIN: Mat = Mat::new(layer::SKIN_MOURNER, 1.0, 1.0, 1.0);
const L: u32 = layer::SKIN_MOURNER;
/// Where faces meet at less than this, cloth and skin are rounded off.
const ROUND: f32 = 80.0;

/// A mourner, bowed a little over her clasped arms.
pub(super) fn mourner(art: &mut Art) {
    trunk(art);
    skirts(art);
    head(art);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
    }
}

/// Her joints, as modelled: upright, her arms hanging a little before her.
pub(super) const MOURNER: Joints = Joints {
    neck: Vec3::new(0.0, 0.905, -0.035),
    waist: Vec3::new(0.0, 0.6, 0.03),
    arms: [
        [
            Vec3::new(0.1, 0.852, -0.012),
            Vec3::new(0.122, 0.612, -0.045),
            Vec3::new(0.114, 0.395, -0.165),
        ],
        [
            Vec3::new(-0.1, 0.852, -0.012),
            Vec3::new(-0.122, 0.612, -0.045),
            Vec3::new(-0.114, 0.395, -0.165),
        ],
    ],
    legs: None,
};

/// How much bigger her head is made than it is written down here, about the
/// neck.
const HEAD_SCALE: f32 = 1.12;
/// The hinge of the jaw, as written down.
const JAW: Vec3 = Vec3::new(0.0, 0.975, -0.04);

/// What moves by itself, in this order: her jaw; the tail of the veil down
/// her back; her skirts from the waist; and the lower half of them, which
/// swings after the rest.
pub(super) const MOURNER_HINGES: [Hinge; 4] = [
    Hinge {
        on: Some(part::HEAD),
        at: Vec3::new(
            0.0,
            MOURNER.neck.y + (JAW.y - MOURNER.neck.y) * HEAD_SCALE,
            MOURNER.neck.z + (JAW.z - MOURNER.neck.z) * HEAD_SCALE,
        ),
    },
    Hinge {
        on: Some(part::TORSO),
        at: Vec3::new(0.0, 0.88, 0.06),
    },
    Hinge {
        on: None,
        at: Vec3::new(0.0, 0.6, 0.03),
    },
    Hinge {
        on: Some(part::hinged(2)),
        at: Vec3::new(0.0, 0.36, 0.04),
    },
];

/// One ring of hung cloth: its middle, and its half width and depth.
type Ring = (Vec3, f32, f32);

const fn ring(y: f32, z: f32, rx: f32, rz: f32) -> Ring {
    (Vec3::new(0.0, y, z), rx, rz)
}

/// Cloth hung through `rings` (bottom to top) over the angles `arc` from the
/// front, in as many folds as there are entries in `hem`, one of which each
/// lifts the bottom edge there: long points and deep rents, no two alike.
/// `depth` is how far each ring is folded in and out. Facing out, or in for
/// its lining.
fn cloth(
    art: &mut Art,
    rings: &[Ring],
    (a0, a1): (f32, f32),
    depth: &[f32],
    hem: &[f32],
    inward: bool,
) {
    let segments = hem.len();
    let shrink = if inward { 0.004 } else { 0.0 };
    let grid: Vec<Vec<Vec3>> = rings
        .iter()
        .zip(depth)
        .enumerate()
        .map(|(i, (&(c, rx, rz), depth))| {
            (0..=segments)
                .map(|k| {
                    let a = a0 + (a1 - a0) * k as f32 / segments as f32;
                    // What hangs lowest hangs outermost.
                    let fold = 0.5 - hem[k % segments] / 0.08;
                    let grow = 1.0 + depth * fold.clamp(-1.0, 1.0);
                    let lift = if i == 0 { hem[k % segments] } else { 0.0 };
                    ring_point(c, rx * grow - shrink, rz * grow - shrink, a, 1.0) + Vec3::Y * lift
                })
                .collect()
        })
        .collect();
    for pair in grid.windows(2) {
        for k in 0..segments {
            let [a, b, c, d] = [pair[0][k + 1], pair[0][k], pair[1][k], pair[1][k + 1]];
            art.quad(if inward { [d, c, b, a] } else { [a, b, c, d] }, SKIN);
        }
    }
}

const ALL_ROUND: (f32, f32) = (-PI, PI);

/// Runs `f` with `rect` wrapped right round what it builds, between the
/// heights `y0` and `y1`.
fn dressed(art: &mut Art, rect: Rect, [y0, y1]: [f32; 2], f: impl FnOnce(&mut Art)) {
    let at = |y: f32| Vec3::new(0.0, y, 0.02);
    art.smooth(ROUND, |art| {
        art.wrapped(L, rect, at(y0), at(y1), Vec3::NEG_Z, TAU, f)
    });
}

/// A strip of cloth through `path`, `wide` across at its top and lying that
/// way along `across`, drawn out to a point: seen from both sides.
fn rag(art: &mut Art, rect: Rect, path: &[Vec3], wide: f32, across: Vec3) {
    let last = path.len() - 1;
    let half = |i: usize| across * (0.5 * wide * (1.0 - (i as f32 / last as f32).powi(3)));
    along_path(art, L, rect, path, across, |art| {
        for (i, w) in path.windows(2).enumerate() {
            let (p, q) = (half(i), half(i + 1));
            art.sheet(&[w[0] - p, w[1] - q, w[1] + q, w[0] + p], SKIN, SKIN);
        }
    });
}

/// The bodice, tight on her ribs, the band round her waist, and the veil
/// where it lies over her shoulders and hangs down her back.
fn trunk(art: &mut Art) {
    dressed(art, skin::BODICE, skin::BODICE_SPAN, |art| {
        let rings = [
            ring(0.55, 0.03, 0.088, 0.08),
            ring(0.625, 0.028, 0.074, 0.066),
            ring(0.72, 0.012, 0.09, 0.076),
            ring(0.82, -0.008, 0.104, 0.08),
            ring(0.88, -0.02, 0.066, 0.056),
        ];
        cloth(art, &rings, ALL_ROUND, &[0.0; 5], &[0.0; 9], false);
    });
    // The neck, thrust forward and all sinew.
    limb(
        art,
        Vec3::new(0.0, 0.965, -0.055),
        Vec3::new(0.0, 0.86, -0.018),
        &[(0.0, 0.024), (0.5, 0.021), (1.0, 0.034)],
        skin::ARM,
    );
    // The band, pulled round skew.
    let band = [
        (Vec3::new(0.0, 0.598, 0.029), 0.09, 0.083),
        (Vec3::new(0.0, 0.62, 0.028), 0.086, 0.079),
        (Vec3::new(0.0, 0.648, 0.026), 0.083, 0.075),
    ];
    art.smooth(50.0, |art| {
        art.wrapped(
            L,
            skin::BAND,
            Vec3::new(0.008, 0.592, 0.03),
            Vec3::new(-0.004, 0.652, 0.026),
            Vec3::NEG_Z,
            TAU,
            |art| cloth(art, &band, ALL_ROUND, &[0.02, 0.0, 0.02], &[0.0; 10], false),
        );
    });
    dressed(art, skin::VEIL, skin::VEIL_SPAN, |art| {
        let over = [
            ring(0.765, 0.0, 0.152, 0.116),
            ring(0.845, -0.005, 0.146, 0.104),
            ring(0.9, -0.014, 0.098, 0.084),
            ring(0.94, -0.022, 0.055, 0.056),
        ];
        // Caught up over each arm, and torn right up the left breast.
        let hem = [
            0.0, 0.03, -0.03, 0.05, 0.075, 0.05, 0.01, 0.085, -0.02, 0.03, 0.055, 0.08, 0.045,
            -0.01, 0.04,
        ];
        cloth(art, &over, ALL_ROUND, &[0.05, 0.02, 0.0, 0.0], &hem, false);
        cloth(art, &over[..2], ALL_ROUND, &[0.05, 0.02], &hem, true);
    });
    art.part(part::hinged(1), |art| {
        dressed(art, skin::VEIL, skin::VEIL_SPAN, |art| {
            let tail = [
                ring(0.42, 0.035, 0.152, 0.158),
                ring(0.6, 0.02, 0.137, 0.137),
                ring(0.76, 0.01, 0.13, 0.12),
                ring(0.9, -0.005, 0.088, 0.082),
            ];
            let hem = [
                0.2, 0.06, 0.13, -0.03, 0.09, 0.0, 0.15, -0.05, 0.05, 0.11, 0.02, 0.17,
            ];
            let arc = (1.6, TAU - 1.6);
            let depth = [0.1, 0.07, 0.04, 0.0];
            cloth(art, &tail, arc, &depth, &hem, false);
            cloth(art, &tail[..3], arc, &depth, &hem, true);
        });
    });
}

/// The skirts: a torn overskirt from the waist to the knee, and from under
/// it the longer one to the floor, both rotted up into strings.
fn skirts(art: &mut Art) {
    art.part(part::hinged(2), |art| {
        dressed(art, skin::DRESS, skin::DRESS_SPAN, |art| {
            let over = [
                ring(0.2, 0.052, 0.178, 0.175),
                ring(0.36, 0.044, 0.146, 0.138),
                ring(0.5, 0.036, 0.11, 0.102),
                ring(0.625, 0.03, 0.079, 0.071),
            ];
            let hem = [
                0.02, 0.16, -0.02, 0.1, 0.03, 0.19, 0.0, 0.07, -0.03, 0.13, 0.05, 0.17, 0.01, 0.09,
                -0.02, 0.14, 0.04, 0.11,
            ];
            cloth(art, &over, ALL_ROUND, &[0.07, 0.07, 0.04, 0.0], &hem, false);
        });
        // The ends of the band, one long and one torn short, and its knot.
        let knot = Vec3::new(-0.05, 0.615, -0.045);
        rag(
            art,
            skin::BAND_END,
            &[
                knot,
                Vec3::new(-0.066, 0.5, -0.085),
                Vec3::new(-0.066, 0.36, -0.118),
                Vec3::new(-0.082, 0.23, -0.15),
                Vec3::new(-0.078, 0.14, -0.163),
            ],
            0.036,
            Vec3::new(0.93, 0.0, -0.36),
        );
        rag(
            art,
            skin::BAND_END,
            &[
                knot,
                Vec3::new(-0.094, 0.52, -0.066),
                Vec3::new(-0.118, 0.42, -0.082),
                Vec3::new(-0.13, 0.33, -0.1),
            ],
            0.03,
            Vec3::new(0.8, 0.0, -0.6),
        );
        art.wrapped(
            L,
            skin::BAND,
            knot - Vec3::Y * 0.04,
            knot + Vec3::Y * 0.04,
            Vec3::NEG_Z,
            TAU,
            |art| art.ball(knot, Vec3::new(0.021, 0.024, 0.018), 5, 3, SKIN),
        );
    });
    art.part(part::hinged(3), |art| {
        let under = [
            ring(0.0, 0.07, 0.208, 0.222),
            ring(0.13, 0.058, 0.176, 0.182),
            ring(0.27, 0.048, 0.146, 0.142),
            ring(0.4, 0.042, 0.118, 0.11),
        ];
        let hem = [
            0.0, 0.1, 0.015, 0.12, 0.0, 0.07, 0.03, 0.11, 0.0, 0.05, 0.0, 0.12, 0.02, 0.08, 0.0,
            0.1, 0.0, 0.06, 0.012, 0.11,
        ];
        let depth = [0.09, 0.09, 0.05, 0.0];
        dressed(art, skin::DRESS, skin::DRESS_SPAN, |art| {
            cloth(art, &under, ALL_ROUND, &depth, &hem, false);
        });
        dressed(art, skin::LINING, [0.0, 0.3], |art| {
            cloth(art, &under[..2], ALL_ROUND, &depth, &hem, true);
        });
        // What is left of a petticoat, hanging in threads through the rents.
        for (deg, top, long) in [
            (-14.0f32, 0.17, 0.165),
            (38.0, 0.2, 0.19),
            (108.0, 0.18, 0.17),
            (151.0, 0.2, 0.2),
            (-74.0, 0.18, 0.17),
            (-139.0, 0.21, 0.205),
        ] {
            let a = deg.to_radians();
            let out = Vec3::new(a.sin(), 0.0, -a.cos());
            let at = |r: f32, y: f32| Vec3::new(0.0, y, 0.06) + out * r;
            let path = [
                at(0.155, top),
                at(0.182, top - 0.5 * long),
                at(0.196, top - long),
            ];
            rag(art, skin::RAG, &path, 0.024, out.cross(Vec3::Y));
        }
    });
}

/// Columns across the face, in degrees from the front towards its right; the
/// rest of her head is under the veil.
const FACE_COLUMNS: [f32; 9] = [-95.0, -58.0, -36.0, -18.0, 0.0, 18.0, 36.0, 58.0, 95.0];

/// The head's rings, upper teeth to brow: height, half width, front and
/// back (z), and how flat the front is.
const FACE_RINGS: [[f32; 5]; 8] = [
    [0.965, 0.021, -0.103, -0.03, 1.0],
    [0.973, 0.029, -0.106, -0.015, 0.9],
    // Cheekbones, all there is under the skin.
    [0.986, 0.041, -0.104, 0.0, 0.7],
    [0.996, 0.04, -0.1, 0.01, 0.6],
    [1.007, 0.039, -0.1, 0.012, 0.6],
    // The brow.
    [1.019, 0.041, -0.107, 0.014, 0.7],
    [1.038, 0.039, -0.097, 0.012, 0.9],
    [1.056, 0.026, -0.075, 0.0, 1.0],
];

/// A point of the face `deg` round from the front on a ring, with the
/// sockets, the nose and the cheeks sunk in.
fn face_point(deg: f32, [y, rx, front, back, flat]: [f32; 5]) -> Vec3 {
    let a = deg.to_radians();
    let middle = (front + back) / 2.0;
    let c = a.cos();
    let z = if c >= 0.0 {
        middle - (middle - front) * c.powf(flat)
    } else {
        middle - (back - middle) * c
    };
    let mut p = Vec3::new(rx * a.sin(), y, z);
    let ax = p.x.abs();
    let [ex, ey, ew, eh] = skin::EYE;
    let dent = |dx: f32, dy: f32, depth: f32| depth * (1.0 - dx * dx - dy * dy).max(0.0);
    p.z += dent((ax - ex) / (ew * 1.3), (y - ey) / (eh * 1.3), 0.02);
    p.z += dent((ax - 0.03) / 0.014, (y - 0.974) / 0.012, 0.012);
    // The bridge of a thin nose.
    p.z -= dent(ax / 0.008, (y - 0.994) / 0.016, 0.008);
    p
}

/// The head: the face, the dark behind the teeth, the jaw on its own hinge,
/// and the veil over all of it with a few torn strips down across the eyes.
fn head(art: &mut Art) {
    let neck = MOURNER.neck;
    let [half, top, bottom] = skin::FACE_SPAN;
    let face = |art: &mut Art, f: &dyn Fn(&mut Art)| {
        art.projected(
            L,
            skin::FACE,
            Vec3::new(half, top, 0.0),
            Vec3::new(-2.0 * half, 0.0, 0.0),
            Vec3::new(0.0, bottom - top, 0.0),
            f,
        );
    };
    art.part(part::HEAD, |art| {
        art.scaled(neck, HEAD_SCALE, |art| {
            let rings: Vec<Vec<Vec3>> = FACE_RINGS
                .iter()
                .map(|&r| FACE_COLUMNS.iter().map(|&d| face_point(d, r)).collect())
                .collect();
            art.smooth(ROUND, |art| {
                face(art, &|art| {
                    skeleton::shell(art, &rings, 0..FACE_COLUMNS.len() - 1, SKIN)
                });
            });
            // The roof of the mouth and the throat behind it, which only
            // show when the jaw drops.
            maw(art, |art| {
                let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
                art.hexa(
                    [
                        at(-0.024, 0.93, -0.052),
                        at(0.024, 0.93, -0.052),
                        at(-0.027, 0.974, -0.088),
                        at(0.027, 0.974, -0.088),
                        at(-0.026, 0.92, -0.02),
                        at(0.026, 0.92, -0.02),
                        at(-0.028, 0.978, -0.02),
                        at(0.028, 0.978, -0.02),
                    ],
                    SKIN,
                );
            });
            for (x, z, long) in [
                (0.004, -0.099, 0.017),
                (0.0125, -0.094, 0.011),
                (0.019, -0.085, 0.015),
                (-0.007, -0.098, 0.009),
                (-0.0155, -0.09, 0.018),
            ] {
                let base = Vec3::new(x, 0.969, z);
                tooth(art, base, base - Vec3::Y * long);
            }
            veil(art);
        });
    });
    art.part(part::hinged(0), |art| {
        art.scaled(neck, HEAD_SCALE, |art| jaw(art, &face));
    });
}

/// Runs `f`, wearing the black inside of her mouth.
fn maw(art: &mut Art, f: impl FnOnce(&mut Art)) {
    art.projected(
        L,
        skin::MAW,
        Vec3::new(0.035, 0.98, 0.0),
        Vec3::new(-0.07, 0.0, 0.0),
        Vec3::new(0.0, -0.06, 0.0),
        f,
    );
}

/// A long, bad tooth from its root at `base` to its point.
fn tooth(art: &mut Art, base: Vec3, tip: Vec3) {
    along_path(art, L, skin::TOOTH, &[base, tip], Vec3::X, |art| {
        art.cone(base, tip, 0.0038, 3, SKIN);
    });
}

/// The lower jaw, long and narrow, hung from under the ears: the bone of it
/// under drawn skin, the black floor of the mouth within, a few teeth.
fn jaw(art: &mut Art, face: &dyn Fn(&mut Art, &dyn Fn(&mut Art))) {
    // The line of the jaw's lower edge, and of the lip over it.
    let edge = [
        (
            Vec3::new(0.0385, 0.968, -0.04),
            Vec3::new(0.0375, 0.98, -0.045),
        ),
        (
            Vec3::new(0.036, 0.94, -0.058),
            Vec3::new(0.034, 0.968, -0.066),
        ),
        (
            Vec3::new(0.025, 0.919, -0.082),
            Vec3::new(0.0245, 0.962, -0.09),
        ),
        (
            Vec3::new(0.0105, 0.909, -0.1),
            Vec3::new(0.0125, 0.96, -0.104),
        ),
    ];
    let left = |p: Vec3| p * Vec3::new(-1.0, 1.0, 1.0);
    let line: Vec<(Vec3, Vec3)> = edge
        .iter()
        .copied()
        .chain(edge.iter().rev().map(|&(a, b)| (left(a), left(b))))
        .collect();
    art.smooth(ROUND, |art| {
        face(art, &|art| {
            for w in line.windows(2) {
                let ((a, up_a), (b, up_b)) = (w[0], w[1]);
                art.quad([a, b, up_b, up_a], SKIN);
            }
            // The slack skin under it, back to the throat.
            let throat = Vec3::new(0.0, 0.925, -0.03);
            for w in line.windows(2) {
                art.tri(throat, w[1].0, w[0].0, SKIN);
            }
        });
    });
    maw(art, |art| {
        let floor = Vec3::new(0.0, 0.942, -0.05);
        for w in line.windows(2) {
            let ((a, up_a), (b, up_b)) = (w[0], w[1]);
            let sunk = |p: Vec3, up: Vec3| floor.lerp(p.lerp(up, 0.5), 0.8);
            let (p, q) = (sunk(a, up_a), sunk(b, up_b));
            art.quad([up_a, up_b, q, p], SKIN);
            art.tri(floor, p, q, SKIN);
        }
    });
    for (x, z, long) in [
        (0.0085, -0.098, 0.013),
        (0.018, -0.09, 0.009),
        (-0.003, -0.1, 0.01),
        (-0.0145, -0.093, 0.014),
    ] {
        let base = Vec3::new(x, 0.956, z);
        tooth(art, base, base + Vec3::Y * long);
    }
}

/// The veil over her head: drawn close over the crown, open round the face
/// and hanging forward past it, so that the eyes are in its shadow.
fn veil(art: &mut Art) {
    // Each ring, and how far round from the front it is open.
    let rings: [(Ring, f32); 7] = [
        (ring(0.89, -0.022, 0.1, 0.1), 0.62),
        (ring(0.935, -0.03, 0.079, 0.098), 0.66),
        (ring(0.975, -0.036, 0.067, 0.094), 0.68),
        (ring(1.01, -0.038, 0.061, 0.09), 0.6),
        (ring(1.04, -0.038, 0.054, 0.079), 0.28),
        (ring(1.064, -0.036, 0.034, 0.05), 0.0),
        (ring(1.076, -0.034, 0.0, 0.0), 0.0),
    ];
    const N: usize = 14;
    let hem = [
        -0.02, 0.03, 0.0, 0.04, 0.015, 0.045, 0.0, 0.03, 0.05, 0.01, 0.04, -0.01, 0.035, 0.01, 0.0,
    ];
    let grid: Vec<Vec<Vec3>> = rings
        .iter()
        .enumerate()
        .map(|(i, &((c, rx, rz), open))| {
            (0..=N)
                .map(|k| {
                    let a = open + (TAU - 2.0 * open) * k as f32 / N as f32;
                    let mut p = ring_point(c, rx, rz, a, 1.0);
                    if i == 0 {
                        p.y += hem[k];
                    }
                    // Its edge hangs forward of the cheek it lies along.
                    if (k == 0 || k == N) && open > 0.0 {
                        p.z -= 0.012;
                    }
                    p
                })
                .collect()
        })
        .collect();
    dressed(art, skin::VEIL, skin::VEIL_SPAN, |art| {
        for pair in grid.windows(2) {
            for k in 0..N {
                let [a, b, c, d] = [pair[0][k + 1], pair[0][k], pair[1][k], pair[1][k + 1]];
                art.quad([a, b, c, d], SKIN);
            }
        }
        // Its inside, where the opening shows it.
        for pair in grid[..6].windows(2) {
            for k in [0, 1, N - 2, N - 1] {
                let [a, b, c, d] = [pair[0][k + 1], pair[0][k], pair[1][k], pair[1][k + 1]];
                let in_from = |p: Vec3| p + Vec3::new(-0.03 * p.x, 0.0, 0.003);
                art.quad([d, c, b, a].map(in_from), SKIN);
            }
        }
    });
    // The rest of the front of it, torn away to strips.
    for (from, mid, to, wide) in [
        (
            [0.022, 1.047, -0.112],
            [0.024, 1.018, -0.127],
            [0.028, 0.984, -0.121],
            0.021,
        ),
        (
            [0.004, 1.052, -0.112],
            [0.005, 1.032, -0.124],
            [0.002, 1.012, -0.125],
            0.02,
        ),
        (
            [-0.014, 1.05, -0.112],
            [-0.017, 1.026, -0.126],
            [-0.013, 1.0, -0.13],
            0.016,
        ),
        (
            [-0.03, 1.042, -0.106],
            [-0.036, 0.995, -0.121],
            [-0.034, 0.915, -0.119],
            0.022,
        ),
    ] {
        let path = [from, mid, to].map(Vec3::from);
        rag(art, skin::VEIL_RAG, &path, wide, Vec3::X);
    }
}

/// How thick a limb is along it: (share of the way from its top to its
/// foot, radius).
type Girth = [(f32, f32)];

/// A limb from `a` (its top) to `b`, wearing `rect` wrapped round it, its
/// front in the middle. Closed off past either end in a knob buried in the
/// next part, so where two parts meet no step shows.
fn limb(art: &mut Art, a: Vec3, b: Vec3, girth: &Girth, rect: Rect) {
    let way = (b - a).normalize();
    let (first, last) = (girth[0].1, girth[girth.len() - 1].1);
    let mut path = vec![(a - way * (0.9 * first), 0.0, 0.0)];
    path.extend(girth.iter().map(|&(f, r)| (a.lerp(b, f), r, r)));
    path.push((b + way * (0.9 * last), 0.0, 0.0));
    art.smooth(ROUND, |art| {
        art.wrapped(L, rect, b, a, Vec3::NEG_Z, TAU, |art| {
            art.sweep(&path, 5, 0.0, Vec3::X, true, SKIN);
        });
    });
}

/// The arm on `side`: skin on bone, longer than an arm is, bare from a
/// torn-off sleeve down, with a rag of it still hanging by the elbow.
fn arm(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = MOURNER.arms[side];
    let right = side == part::RIGHT;
    let sx = if right { 1.0 } else { -1.0 };
    art.part(part::arm(side), |art| {
        brute::hung(art, shoulder, elbow - shoulder, |art| {
            let long = shoulder.distance(elbow);
            let foot = Vec3::new(0.0, -long, 0.0);
            let girth = [(0.0, 0.021), (0.35, 0.0165), (0.8, 0.0125), (1.0, 0.0165)];
            limb(art, Vec3::ZERO, foot, &girth, skin::ARM);
            // The sleeve, one torn off shorter than the other.
            let short = if right { 0.0 } else { 0.03 };
            let sleeve = [
                (Vec3::new(0.0, -0.13 + short, 0.0), 0.041, 0.041),
                (Vec3::new(0.0, -0.05, 0.0), 0.035, 0.035),
                (Vec3::new(0.0, 0.01, 0.0), 0.032, 0.032),
                (Vec3::new(0.0, 0.034, 0.0), 0.0, 0.0),
            ];
            let hem = [0.03, -0.012, 0.045, 0.0, 0.035, -0.022, 0.02];
            let (low, high) = (Vec3::new(0.0, -0.16, 0.0), Vec3::new(0.0, 0.034, 0.0));
            art.smooth(ROUND, |art| {
                art.wrapped(L, skin::SLEEVE, low, high, Vec3::NEG_Z, TAU, |art| {
                    cloth(art, &sleeve, ALL_ROUND, &[0.08, 0.0, 0.0, 0.0], &hem, false);
                });
            });
            let from = Vec3::new(0.02 * sx, -0.09 + short, 0.03);
            let path = [
                from,
                from + Vec3::new(0.012 * sx, -0.08, 0.006),
                from + Vec3::new(0.004 * sx, -0.17 + 2.0 * short, -0.004),
            ];
            rag(art, skin::RAG, &path, 0.03, Vec3::new(0.5, 0.0, -0.87 * sx));
        });
    });
    art.part(part::forearm(side), |art| {
        brute::hung(art, elbow, wrist - elbow, |art| {
            let long = elbow.distance(wrist);
            let foot = Vec3::new(0.0, -long, 0.0);
            let girth = [
                (0.0, 0.0165),
                (0.14, 0.0125),
                (0.4, 0.0145),
                (0.85, 0.009),
                (1.0, 0.0115),
            ];
            limb(art, Vec3::ZERO, foot, &girth, skin::FOREARM);
            hand(art, foot, sx);
        });
    });
}

/// A long hand below `wrist` in the forearm's frame, its palm to the front:
/// thin fingers half curled, each with a nail as long again as its last
/// joint.
fn hand(art: &mut Art, wrist: Vec3, sx: f32) {
    let knuckles = wrist - Vec3::Y * 0.05;
    art.smooth(ROUND, |art| {
        art.wrapped(L, skin::HAND, knuckles, wrist, Vec3::Z, TAU, |art| {
            art.taper(
                Affine3A::from_translation(knuckles),
                -0.003,
                Vec2::new(0.0185, 0.0055),
                0.054,
                Vec2::new(0.0095, 0.0075),
                SKIN,
            );
        });
    });
    // Along the hand, out of its palm, and across it towards the thumb.
    let digit = |art: &mut Art, base: Vec3, fan: f32, long: f32, curl: f32| {
        let way = |down: f32, fore: f32| Vec3::new(fan, -down, -fore).normalize();
        let p1 = base + way(1.0, 0.15 * curl) * (0.032 * long);
        let p2 = p1 + way(0.9, 0.5 * curl) * (0.026 * long);
        let p3 = p2 + way(0.75, 0.85 * curl) * (0.044 * long);
        let path = [(base, 0.0052), (p1, 0.005), (p2, 0.0042), (p3, 0.0)];
        let line = path.map(|(p, _)| p);
        art.smooth(ROUND, |art| {
            along_path(art, L, skin::FINGER, &line, Vec3::Z, |art| {
                art.sweep(&path.map(|(p, r)| (p, r, r)), 3, PI, Vec3::Z, true, SKIN);
            });
        });
    };
    for (i, (long, curl)) in [(0.95, 0.9), (1.08, 0.6), (1.04, 1.0), (0.84, 1.35)]
        .into_iter()
        .enumerate()
    {
        let across = 0.0145 - 0.0097 * i as f32;
        let base = knuckles + Vec3::new(across * -sx, 0.0, 0.0);
        digit(art, base, 4.0 * across * -sx, long, curl);
    }
    let thumb = wrist + Vec3::new(-0.012 * sx, -0.014, -0.003);
    digit(art, thumb, -0.75 * sx, 0.78, 0.8);
}

/// What marks an elite: a mourning crown of iron thorns driven down over the
/// veil, long and crooked, standing out round her head like the rays on a
/// saint's.
pub(super) fn mourner_elite_gear(art: &mut Art) {
    art.part(part::HEAD, |art| {
        art.scaled(MOURNER.neck, HEAD_SCALE, |art| {
            let (c, rx, rz) = ring(1.024, -0.038, 0.066, 0.09);
            let around = |deg: f32, r: f32, y: f32| {
                let a = deg.to_radians();
                ring_point(c, rx + r, rz + r, a, 1.0) + Vec3::Y * (y + 0.007 * (1.7 * a).sin())
            };
            // Two bands of it, wound over each other.
            for (tilt, r) in [(0.008, 0.0), (-0.008, 0.002)] {
                let at =
                    |deg: f32, y: f32| around(deg, r, y + tilt * (2.0 * deg.to_radians()).cos());
                art.wrapped(
                    L,
                    skin::IRON,
                    c - Vec3::Y * 0.02,
                    c + Vec3::Y * 0.02,
                    Vec3::NEG_Z,
                    TAU,
                    |art| {
                        for k in 0..10 {
                            let (d, e) = (36.0 * k as f32, 36.0 * (k + 1) as f32);
                            let [a, b] = [d, e].map(|d| at(d, -0.0045));
                            let [p, q] = [d, e].map(|d| at(d, 0.0055));
                            art.quad([b, a, p, q], SKIN);
                        }
                    },
                );
            }
            for (deg, long, lean, crook) in [
                (0.0, 0.13, 0.3, 0.02),
                (38.0, 0.17, 0.45, -0.022),
                (76.0, 0.2, 0.75, 0.024),
                (118.0, 0.14, 0.8, -0.02),
                (180.0, 0.16, 0.5, 0.02),
                (242.0, 0.17, 0.8, 0.02),
                (286.0, 0.15, 0.75, -0.022),
                (322.0, 0.2, 0.42, 0.022),
            ] {
                let base = around(deg, -0.004, 0.0);
                let out = (around(deg, 1.0, 0.0) - base).normalize();
                let way = (Vec3::Y + out * lean).normalize();
                let side = way.cross(out).normalize();
                let elbow = base + way * (0.45 * long) + side * crook;
                let tip = base + way * long;
                let path = [(base, 0.0085), (elbow, 0.0055), (tip, 0.0)];
                along_path(art, L, skin::THORN, &path.map(|(p, _)| p), side, |art| {
                    art.sweep(&path.map(|(p, r)| (p, r, r)), 3, 0.0, side, false, SKIN);
                });
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(mesh: &MeshData) -> (Vec3, Vec3) {
        mesh.vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
        )
    }

    #[test]
    fn she_wears_her_skin_and_counts_her_triangles() {
        let plain = build(Model::Mourner);
        assert!(plain.vertices.iter().all(|v| v.layer == L));
        let tris = plain.indices.len() / 3;
        assert!((1200..=1600).contains(&tris), "{tris}");
    }

    #[test]
    fn she_is_a_narrow_bell_to_the_floor_no_wider_than_the_fight_has_her() {
        let parts = build_parts(Model::Mourner, false).unwrap();
        let half = |m: &MeshData| bounds(m).1.x.max(-bounds(m).0.x);
        let hem = half(&parts[part::hinged(3)]);
        let shoulders = half(&parts[part::TORSO]);
        assert!(
            hem < 0.25 && shoulders < 0.75 * hem + 0.01,
            "{hem} {shoulders}"
        );
        assert!(bounds(&parts[part::hinged(3)]).0.y.abs() < 0.01);
        // Torn: as much of the hem hangs high as reaches the floor.
        let foot: Vec<f32> = parts[part::hinged(3)]
            .vertices
            .iter()
            .map(|v| v.position[1])
            .filter(|&y| y < 0.125)
            .collect();
        let low = foot.iter().filter(|&&y| y < 0.035).count();
        assert!(low * 4 > foot.len() && low * 4 < 3 * foot.len(), "{low}");
    }

    #[test]
    fn an_elite_s_thorns_stand_up_and_out_past_the_veil() {
        let of = |elite| build_parts(Model::Mourner, elite).unwrap();
        let (plain, elite) = (of(false), of(true));
        let (_, hi) = bounds(&plain[part::HEAD]);
        let (lo, crowned) = bounds(&elite[part::HEAD]);
        assert!(crowned.y > hi.y + 0.08, "{crowned} {hi}");
        assert!(crowned.x - lo.x > 0.28, "{lo} {crowned}");
        assert!(crowned.y * crate::anim::ELITE_SCALE < 1.5);
    }
}
