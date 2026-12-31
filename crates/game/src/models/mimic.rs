//! The mimic: a chest that is not one.
//!
//! Its boards and its lid are the real chest's own mesh ([`chest`],
//! [`chest_lid`]), so that shut and down on the floor there is nothing to
//! tell them apart by. All the rest of it is packed inside: gums and teeth
//! under the lid and round the rim, a tongue, four short limbs hinged just
//! inside the end walls, and two swellings behind the boards. Awake, the lid
//! is thrown back for its upper jaw, the limbs come out through its sides,
//! each in a collar of torn flesh and split wood that it brings with it, and
//! the swellings push out between the boards.
//!
//! It is modelled awake, gaping, up on its hands; what folds it away again
//! is its pose (`tucked` in the animator).

use super::skeleton::along_path;
use super::slag_golem::knocked;
use super::*;
use crate::textures::mimic as skin;

const L: u32 = layer::SKIN_MIMIC;
const SKIN: Mat = Mat::new(L, 1.0, 1.0, 1.0);

/// Where its underside is, just clear of the chest's own.
const UNDER: f32 = -0.001;

/// How high its boards ride over the floor as it is modelled.
pub const RAISED: f32 = 0.1;
/// How far its lid is thrown back as it is modelled, in radians.
pub const GAPING: f32 = 1.15;

pub(super) const MIMIC: Joints = Joints {
    neck: Vec3::new(0.0, CHEST_SEAM + RAISED, CHEST_HALF.y),
    waist: Vec3::new(0.0, 0.05 + RAISED, 0.06),
    // Its hands...
    arms: [
        [
            Vec3::new(0.19, 0.17, -0.085),
            Vec3::new(0.352, 0.252, -0.125),
            Vec3::new(0.384, 0.068, -0.175),
        ],
        [
            Vec3::new(-0.19, 0.17, -0.085),
            Vec3::new(-0.352, 0.252, -0.125),
            Vec3::new(-0.384, 0.068, -0.175),
        ],
    ],
    // ...and what it has for feet, which are hands as well.
    legs: Some([
        [
            Vec3::new(0.19, 0.17, 0.09),
            Vec3::new(0.348, 0.258, 0.115),
            Vec3::new(0.374, 0.068, 0.15),
        ],
        [
            Vec3::new(-0.19, 0.17, 0.09),
            Vec3::new(-0.348, 0.258, 0.115),
            Vec3::new(-0.374, 0.068, 0.15),
        ],
    ]),
};

/// What it has where a spider has its middle legs, as roots, joints and ends:
/// its tongue and a swelling low in its left end, and then a swelling in its
/// right end and one beside its lock.
pub(super) const MIMIC_INSIDE: [[[Vec3; 3]; 2]; 2] = [
    [
        [
            Vec3::new(-0.09, 0.2, 0.05),
            Vec3::new(0.02, 0.388, -0.19),
            Vec3::new(0.066, 0.2, -0.292),
        ],
        [
            Vec3::new(-0.19, 0.17, 0.01),
            Vec3::new(-0.295, 0.17, 0.01),
            Vec3::new(-0.325, 0.235, 0.045),
        ],
    ],
    [
        [
            Vec3::new(0.19, 0.18, 0.005),
            Vec3::new(0.315, 0.18, 0.005),
            Vec3::new(0.35, 0.215, -0.045),
        ],
        [
            Vec3::new(-0.098, 0.21, -0.08),
            Vec3::new(-0.098, 0.21, -0.212),
            Vec3::new(-0.13, 0.3, -0.238),
        ],
    ],
];

pub(super) fn mimic(art: &mut Art) {
    art.transformed(Affine3A::from_translation(Vec3::Y * RAISED), |art| {
        chest(art);
        gullet(art);
        // Its underside, which no chest has to show anybody.
        art.projected(
            L,
            skin::PALATE,
            Vec3::new(-0.277, UNDER, -0.177),
            Vec3::X * 0.554,
            Vec3::Z * 0.354,
            |art| {
                let at = |x: f32, z: f32| Vec3::new(0.277 * x, UNDER, 0.177 * z);
                art.tri(at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), SKIN);
                art.tri(at(-1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0), SKIN);
            },
        );
        for &(root, tip, r) in &LOWER {
            tooth(art, root, tip, r, Vec3::Y);
        }
    });
    art.part(part::HEAD, |art| {
        art.transformed(thrown_back(), |art| {
            chest_lid(art);
            palate(art);
            for &(root, tip, r) in &UPPER {
                tooth(art, root, tip, r, Vec3::NEG_Y);
            }
        });
    });
    tongue(art);
    for side in [part::RIGHT, part::LEFT] {
        front_limb(art, side);
        hind_limb(art, side);
    }
    swelling(
        art,
        part::middle(0, part::LEFT),
        MIMIC_INSIDE[0][1],
        0.036,
        11,
    );
    swelling(
        art,
        part::middle(1, part::RIGHT),
        MIMIC_INSIDE[1][0],
        0.046,
        12,
    );
    swelling(
        art,
        part::middle(1, part::LEFT),
        MIMIC_INSIDE[1][1],
        0.05,
        13,
    );
}

/// From the lid as the chest has it, shut, to where it is modelled.
fn thrown_back() -> Affine3A {
    Affine3A::from_translation(MIMIC.neck)
        * Affine3A::from_rotation_x(GAPING)
        * Affine3A::from_translation(-CHEST_HINGE)
}

// ---------------------------------------------------------------------------
// The mouth. All of it in the chest's own space, shut on the floor: what is
// under the seam is inside the box, what is over it inside the lid.

/// Once round inside the rim, starting at the front on its left: shares of
/// half its width and depth.
const ROUND: [[f32; 2]; 13] = [
    [-1.0, -1.0],
    [-0.52, -1.0],
    [0.06, -1.0],
    [0.55, -1.0],
    [1.0, -1.0],
    [1.0, -0.3],
    [1.0, 0.4],
    [1.0, 1.0],
    [0.35, 1.0],
    [-0.4, 1.0],
    [-1.0, 1.0],
    [-1.0, 0.36],
    [-1.0, -0.34],
];

/// A ring of flesh inside the rim, `x` and `z` out from its middle and `y`
/// high, no two points of it quite where they should be.
fn ring(x: f32, y: f32, z: f32, rough: f32, seed: u32) -> Vec<Vec3> {
    ROUND
        .iter()
        .enumerate()
        .map(|(k, &[sx, sz])| {
            let off = |n: u32| rough * knocked(k, seed + n);
            Vec3::new(sx * x + off(0), y + 1.4 * off(1), sz * z + off(2))
        })
        .collect()
}

/// Flesh through `rings`, from the rim in, closed over `middle`, seen from
/// above (`up` 1) or below (-1) and wearing `rect` spread over the mouth.
fn flesh(art: &mut Art, rings: &[Vec<Vec3>], middle: Vec3, up: f32, rect: Rect) {
    let (x, z) = (0.252, 0.152);
    // The model's right is the left of a picture seen from above it, its
    // front at the foot.
    art.projected(
        L,
        rect,
        Vec3::new(x, 0.0, z),
        Vec3::X * (-2.0 * x),
        Vec3::Z * (-2.0 * z),
        |art| {
            art.smooth(70.0, |art| {
                let n = ROUND.len();
                let mut face = |a: Vec3, b: Vec3, c: Vec3| {
                    if up > 0.0 {
                        art.tri(a, c, b, SKIN);
                    } else {
                        art.tri(a, b, c, SKIN);
                    }
                };
                for w in rings.windows(2) {
                    for k in 0..n {
                        let next = (k + 1) % n;
                        face(w[0][k], w[0][next], w[1][next]);
                        face(w[0][k], w[1][next], w[1][k]);
                    }
                }
                let last = &rings[rings.len() - 1];
                for k in 0..n {
                    face(last[k], last[(k + 1) % n], middle);
                }
            });
        },
    );
}

/// The box's inside: gums swollen up over the rim, and wet flesh from them
/// down to a hole.
fn gullet(art: &mut Art) {
    let rings = [
        ring(0.249, 0.247, 0.149, 0.0, 0),
        ring(0.226, 0.268, 0.128, 0.006, 20),
        ring(0.186, 0.212, 0.098, 0.009, 23),
        ring(0.1, 0.112, 0.05, 0.007, 26),
    ];
    flesh(art, &rings, Vec3::new(0.01, 0.066, 0.02), 1.0, skin::GULLET);
}

/// The lid's inside: gums hanging under its edge and a ridged palate.
fn palate(art: &mut Art) {
    let rings = [
        ring(0.249, 0.2495, 0.149, 0.0, 0),
        ring(0.23, 0.228, 0.13, 0.005, 30),
        ring(0.182, 0.238, 0.094, 0.004, 33),
    ];
    flesh(
        art,
        &rings,
        Vec3::new(-0.012, 0.226, 0.01),
        -1.0,
        skin::PALATE,
    );
}

/// A tooth: where it is rooted, where it ends and how thick it is.
type Tooth = (Vec3, Vec3, f32);

const fn t(x: f32, y: f32, z: f32, tx: f32, ty: f32, tz: f32, r: f32) -> Tooth {
    (Vec3::new(x, y, z), Vec3::new(tx, ty, tz), r)
}

/// The teeth that have come up out of the front board and the ends, none of
/// them where a tooth should be, with a gap where one has gone.
const LOWER: [Tooth; 14] = [
    t(-0.236, 0.24, -0.146, -0.25, 0.342, -0.146, 0.0145),
    t(-0.19, 0.24, -0.148, -0.186, 0.296, -0.16, 0.012),
    t(-0.148, 0.24, -0.147, -0.158, 0.318, -0.158, 0.0145),
    t(-0.098, 0.24, -0.149, -0.09, 0.288, -0.163, 0.0135),
    t(-0.058, 0.24, -0.147, -0.066, 0.333, -0.155, 0.0155),
    t(0.052, 0.24, -0.148, 0.045, 0.302, -0.162, 0.014),
    t(0.098, 0.24, -0.147, 0.112, 0.34, -0.15, 0.0165),
    t(0.15, 0.24, -0.149, 0.146, 0.29, -0.162, 0.012),
    t(0.192, 0.24, -0.147, 0.205, 0.322, -0.156, 0.015),
    t(0.238, 0.24, -0.142, 0.246, 0.3, -0.15, 0.013),
    t(0.248, 0.24, -0.084, 0.262, 0.318, -0.09, 0.0135),
    t(0.248, 0.24, -0.02, 0.26, 0.288, -0.012, 0.0115),
    t(-0.248, 0.24, -0.078, -0.26, 0.302, -0.07, 0.013),
    t(-0.248, 0.24, -0.018, -0.262, 0.326, -0.026, 0.014),
];

/// The lid's, longer, and leaning in.
const UPPER: [Tooth; 15] = [
    t(-0.243, 0.254, -0.148, -0.236, 0.146, -0.142, 0.0165),
    t(-0.204, 0.254, -0.15, -0.214, 0.196, -0.146, 0.012),
    t(-0.162, 0.254, -0.149, -0.15, 0.158, -0.138, 0.0155),
    t(-0.118, 0.254, -0.15, -0.124, 0.2, -0.143, 0.013),
    t(-0.072, 0.254, -0.149, -0.078, 0.132, -0.128, 0.0175),
    t(-0.026, 0.254, -0.15, -0.016, 0.192, -0.14, 0.013),
    t(0.02, 0.254, -0.149, 0.012, 0.17, -0.138, 0.0145),
    t(0.064, 0.254, -0.15, 0.076, 0.204, -0.146, 0.0115),
    t(0.158, 0.254, -0.149, 0.146, 0.138, -0.13, 0.017),
    t(0.204, 0.254, -0.15, 0.208, 0.186, -0.142, 0.0135),
    t(0.244, 0.254, -0.146, 0.234, 0.162, -0.138, 0.0155),
    t(0.249, 0.254, -0.088, 0.238, 0.178, -0.092, 0.014),
    t(0.249, 0.254, -0.026, 0.242, 0.2, -0.018, 0.012),
    t(-0.249, 0.254, -0.09, -0.24, 0.192, -0.084, 0.013),
    t(-0.249, 0.254, -0.03, -0.236, 0.168, -0.038, 0.0145),
];

/// One tooth from `root` to `tip`, `r` thick, bellied out and hooked over at
/// its end, growing the way `up`.
fn tooth(art: &mut Art, root: Vec3, tip: Vec3, r: f32, up: Vec3) {
    let bent = root.lerp(tip, 0.5) + (tip - root).reject_from_normalized(up) * -0.35;
    let path = [root, bent, tip];
    along_path(art, L, skin::TOOTH, &path, Vec3::Z, |art| {
        art.smooth(50.0, |art| {
            let line = [
                (root, r, 0.8 * r),
                (bent, 0.78 * r, 0.62 * r),
                (tip, 0.0, 0.0),
            ];
            art.sweep(&line, 3, 0.4, Vec3::NEG_Z, false, SKIN);
        });
    });
}

/// The tongue: broad and thick, up out of the hole, over the teeth and down
/// the front of the box.
fn tongue(art: &mut Art) {
    let [root, over, end] = MIMIC_INSIDE[0][0];
    let at = part::middle(0, part::RIGHT);
    // Broad side up all the way along: `lie` is what its flat faces.
    let mut length = |part: usize, path: &[(Vec3, f32, f32)], rect: Rect, lie: Vec3| {
        let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
        art.part(part, |art| {
            along_path(art, L, rect, &line, Vec3::X, |art| {
                art.smooth(80.0, |art| {
                    art.sweep(path, 6, 0.0, lie, false, SKIN);
                });
            });
        });
    };
    length(
        at,
        &[
            (root + Vec3::new(-0.01, -0.03, 0.0), 0.0, 0.0),
            (root + Vec3::new(0.0, 0.01, -0.012), 0.044, 0.028),
            (root.lerp(over, 0.45) + Vec3::Y * 0.012, 0.055, 0.026),
            (root.lerp(over, 0.82) + Vec3::Y * 0.016, 0.058, 0.023),
            (over, 0.053, 0.02),
            (over.lerp(end, 0.12) + Vec3::NEG_Z * 0.012, 0.0, 0.0),
        ],
        skin::TONGUE,
        Vec3::new(0.0, 1.0, 0.45),
    );
    length(
        at + 1,
        &[
            (over.lerp(root, 0.08), 0.0, 0.0),
            (over + Vec3::new(0.0, 0.002, -0.004), 0.054, 0.02),
            (
                over.lerp(end, 0.3) + Vec3::new(0.0, 0.0, -0.034),
                0.055,
                0.0185,
            ),
            (
                over.lerp(end, 0.68) + Vec3::new(0.008, 0.0, -0.022),
                0.047,
                0.016,
            ),
            (end, 0.035, 0.013),
            (end + Vec3::new(0.012, -0.04, -0.03), 0.0, 0.0),
        ],
        skin::TONGUE,
        Vec3::new(0.0, 0.5, -1.0),
    );
}

// ---------------------------------------------------------------------------
// The limbs.

fn front_limb(art: &mut Art, side: usize) {
    let joints = MIMIC.arms[side];
    upper(art, part::arm(side), joints, 40 + side as u32);
    lower(
        art,
        part::forearm(side),
        joints,
        side,
        Vec3::new(0.1, 0.0, -1.0),
    );
}

fn hind_limb(art: &mut Art, side: usize) {
    let joints = MIMIC.legs.expect("the mimic has hind limbs")[side];
    upper(art, part::thigh(side), joints, 50 + side as u32);
    lower(
        art,
        part::shin(side),
        joints,
        side,
        Vec3::new(0.75, 0.0, -0.65),
    );
}

/// The upper part of a limb: a thick root of flesh out through the board and
/// thinning to a bald knob of an elbow, the wood it came through standing
/// round it in splinters.
fn upper(art: &mut Art, part: usize, [root, elbow, _]: [Vec3; 3], seed: u32) {
    art.part(part, |art| {
        let at = |f: f32| root.lerp(elbow, f);
        art.smooth(65.0, |art| {
            art.wrapped(L, skin::HIDE, elbow, root, Vec3::Y, TAU, |art| {
                let line = [
                    (at(0.0), 0.0, 0.0),
                    (at(0.5), 0.05, 0.053),
                    (at(0.76), 0.031, 0.033),
                    (at(1.0), 0.036, 0.035),
                    (at(1.2), 0.0, 0.0),
                ];
                art.sweep(&line, 6, 0.3, Vec3::Y, false, SKIN);
            });
        });
        // Out where the board was.
        splinters(art, at(0.5), (elbow - root).normalize(), 0.046, 4, seed);
    });
}

/// Splinters of board round a thing of radius `r` that has come through it
/// at `at`, going `out`.
fn splinters(art: &mut Art, at: Vec3, out: Vec3, r: f32, n: usize, seed: u32) {
    let side = out.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(out);
    for k in 0..n {
        let turn = TAU * (k as f32 + 0.4 * knocked(k, seed)) / n as f32 + 0.5;
        let way = side * turn.cos() + up * turn.sin();
        let long = 0.034 + 0.014 * knocked(k, seed + 1);
        let root = at + way * (0.86 * r) - out * 0.012;
        let tip = root + way * 0.02 + out * long;
        along_path(art, L, skin::BOARD, &[root, tip], way, |art| {
            art.sweep(
                &[(root, 0.015, 0.007), (tip, 0.0, 0.0)],
                3,
                0.0,
                way,
                false,
                SKIN,
            );
        });
    }
}

/// The lower part: shank and wrist, with one knuckle more in it than there
/// ought to be, and a hand put down flat, its fingers `ahead`.
fn lower(art: &mut Art, part: usize, [_, elbow, wrist]: [Vec3; 3], side: usize, ahead: Vec3) {
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let ahead = Vec3::new(sx * ahead.x, 0.0, ahead.z).normalize();
    let across = ahead.cross(Vec3::Y) * sx;
    let at = |f: f32| elbow.lerp(wrist, f);
    art.part(part, |art| {
        art.smooth(65.0, |art| {
            art.wrapped(L, skin::HIDE, wrist, elbow, ahead, TAU, |art| {
                let line = [
                    (at(-0.16), 0.0, 0.0),
                    (at(0.08), 0.032, 0.03),
                    (at(0.52) + Vec3::X * (0.012 * sx), 0.0265, 0.028),
                    (at(0.82), 0.018, 0.02),
                    (at(1.12), 0.024, 0.024),
                ];
                art.sweep(&line, 5, 0.0, ahead, false, SKIN);
            });
            // The heel of the hand.
            let palm = wrist + ahead * 0.016 - Vec3::Y * 0.042;
            art.projected(
                L,
                skin::HAND,
                palm + across * 0.045 + ahead * 0.05,
                across * -0.09,
                ahead * -0.1,
                |art| {
                    let line = [
                        (palm - ahead * 0.052, 0.0, 0.0),
                        (palm - ahead * 0.026, 0.026, 0.019),
                        (palm + ahead * 0.024, 0.037, 0.02),
                        (palm + ahead * 0.046, 0.0, 0.0),
                    ];
                    art.sweep(&line, 5, 0.0, Vec3::Y, false, SKIN);
                },
            );
        });
        // Fingers arched up off their knuckles on to their nails, spread, the
        // last of them stunted.
        for (k, (spread, long)) in [(-0.62, 0.052), (-0.16, 0.07), (0.27, 0.066), (0.8, 0.044)]
            .into_iter()
            .enumerate()
        {
            let way = (ahead + across * spread).normalize();
            let knuckle = palm_edge(wrist, ahead, across, spread);
            let joint = knuckle + way * (0.46 * long) + Vec3::Y * (0.012 + 0.003 * k as f32);
            let mut nail = knuckle + way * long;
            nail.y = 0.001;
            let path = [knuckle, joint, nail];
            along_path(art, L, skin::CLAW, &path, Vec3::Y, |art| {
                art.smooth(50.0, |art| {
                    let line = [
                        (knuckle, 0.0105, 0.0105),
                        (joint, 0.0105, 0.01),
                        (nail, 0.0, 0.0),
                    ];
                    art.sweep(&line, 3, 0.0, Vec3::Y, false, SKIN);
                });
            });
        }
    });
}

/// Where a finger `spread` across the hand leaves it.
fn palm_edge(wrist: Vec3, ahead: Vec3, across: Vec3, spread: f32) -> Vec3 {
    let out = 0.05 - 0.014 * spread.abs();
    wrist + ahead * out + across * (0.034 * spread) - Vec3::Y * 0.045
}

// ---------------------------------------------------------------------------
// Between the boards.

/// Something pushing out between the boards from `root` to `out`, `r` wide:
/// skin stretched over whatever it is, splinters of the board round it, and
/// one length of the board itself sprung off as far as `end`.
fn swelling(art: &mut Art, at: usize, [root, out, end]: [Vec3; 3], r: f32, seed: u32) {
    let way = (out - root).normalize();
    let deep = root.distance(out);
    // It has found the crack between two boards, and is as long as that.
    let crack = way.cross(Vec3::Y);
    art.part(at, |art| {
        art.smooth(80.0, |art| {
            art.wrapped(L, skin::BULGE, root, out, Vec3::Y, TAU, |art| {
                let line = [
                    (root + way * (0.3 * deep), 1.3 * r, 0.62 * r),
                    (root + way * (0.74 * deep), 1.5 * r, 0.7 * r),
                    (
                        root + way * (0.95 * deep) + crack * (0.2 * r),
                        0.95 * r,
                        0.46 * r,
                    ),
                    (out + way * 0.004 + crack * (0.5 * r), 0.0, 0.0),
                ];
                art.sweep(&line, 6, 0.2, Vec3::Y, false, SKIN);
            });
        });
        splinters(art, root + way * (0.68 * deep), way, r, 3, seed);
    });
    art.part(at + 1, |art| {
        let from = out - way * 0.03;
        along_path(art, L, skin::BOARD, &[from, end], way, |art| {
            art.taper(
                along(from, end, 1.0, 1.0),
                0.0,
                Vec2::new(0.02, 0.006),
                1.0,
                Vec2::new(0.007, 0.004),
                SKIN,
            );
        });
    });
}

// ---------------------------------------------------------------------------
// The elite's.

/// An elite's: shut, a richer chest than most, its lid barred with iron and
/// spiked along the front. Open, there is gold stuck in its teeth.
pub(super) fn mimic_elite_gear(art: &mut Art) {
    art.part(part::HEAD, |art| {
        art.transformed(thrown_back(), |art| {
            // A bar over the lid's shoulder, front and back.
            for z in [-1.0, 1.0] {
                let (a, b) = (
                    Vec3::new(-0.286, 0.336, 0.167 * z),
                    Vec3::new(0.286, 0.336, 0.167 * z),
                );
                along_path(art, L, skin::IRON, &[a, b], Vec3::Y, |art| {
                    let out = Vec3::new(0.0, 0.55, 0.83 * z);
                    art.sweep(
                        &[(a, 0.02, 0.0125), (b, 0.02, 0.0125)],
                        4,
                        PI / 4.0,
                        out,
                        true,
                        SKIN,
                    );
                });
            }
            for (k, x) in [-0.255, -0.1, 0.0, 0.1, 0.255].into_iter().enumerate() {
                let root = Vec3::new(x, 0.342, -0.168);
                let tip = root + Vec3::new(0.0, 0.042, -0.05) * (1.0 + 0.12 * knocked(k, 70));
                along_path(art, L, skin::IRON, &[root, tip], Vec3::Y, |art| {
                    art.cone(root, tip, 0.017, 4, SKIN);
                });
            }
            coins(
                art,
                &[
                    (-0.183, 0.236, -0.132),
                    (0.112, 0.232, -0.134),
                    (0.226, 0.232, -0.06),
                ],
                80,
            );
        });
    });
    art.transformed(Affine3A::from_translation(Vec3::Y * RAISED), |art| {
        coins(
            art,
            &[
                (-0.012, 0.272, -0.136),
                (0.172, 0.268, -0.128),
                (-0.12, 0.266, -0.13),
                (-0.226, 0.27, -0.05),
            ],
            90,
        );
    });
}

/// Coins on edge in the gums at each of `places`, no two the same way round.
fn coins(art: &mut Art, places: &[(f32, f32, f32)], seed: u32) {
    for (k, &(x, y, z)) in places.iter().enumerate() {
        let at = Vec3::new(x, y, z);
        let face = Vec3::new(knocked(k, seed), 0.9, -0.8 + 0.5 * knocked(k, seed + 1)).normalize();
        let side = face.cross(Vec3::X).normalize();
        let up = side.cross(face);
        let rim: Vec<Vec3> = (0..6)
            .map(|i| {
                let turn = TAU * i as f32 / 6.0;
                at + (side * turn.cos() + up * turn.sin()) * 0.0165
            })
            .collect();
        art.projected(
            L,
            skin::COIN,
            at - side * 0.0165 + up * 0.0165,
            side * 0.033,
            up * -0.033,
            |art| art.sheet(&rim, SKIN, SKIN),
        );
    }
}

/// Whether `p`, in the chest's own space, is somewhere inside it with its lid
/// shut, where nobody can see it.
#[cfg(test)]
pub(crate) fn inside(p: Vec3) -> bool {
    use crate::textures::gear::CHEST_LID_PROFILE;
    let deep = if p.y <= CHEST_SEAM {
        CHEST_HALF.y
    } else {
        // The lid closes in as it goes up.
        CHEST_LID_PROFILE
            .windows(2)
            .find(|w| p.y <= w[1].0)
            .map_or(-1.0, |w| {
                let ((y0, z0), (y1, z1)) = (w[0], w[1]);
                z0 + (z1 - z0) * (p.y - y0) / (y1 - y0)
            })
    };
    p.y >= 1.1 * UNDER && p.x.abs() < CHEST_HALF.x && p.z.abs() < deep
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &MeshData) -> impl Iterator<Item = Vec3> + '_ {
        mesh.vertices.iter().map(|v| Vec3::from(v.position))
    }

    fn triangles(elite: bool) -> usize {
        let parts = MIMIC_RIG.parts(elite);
        parts.iter().map(|m| m.indices.len() / 3).sum()
    }

    #[test]
    fn its_boards_are_the_chest_s_own() {
        let parts = MIMIC_RIG.parts(false);
        let built = |f: fn(&mut Art)| {
            let mut art = Art::new(DENSITY);
            f(&mut art);
            art.mesh
        };
        let shut = thrown_back().inverse();
        for (part, real, back) in [
            (
                part::TORSO,
                built(chest),
                Affine3A::from_translation(Vec3::NEG_Y * RAISED),
            ),
            (part::HEAD, built(chest_lid), shut),
        ] {
            // Corner for corner, and wearing the same pictures.
            let corner = |mesh: &MeshData, i: usize| mesh.vertices[mesh.indices[i] as usize];
            for i in 0..real.indices.len() {
                let (mine, its) = (corner(&parts[part], i), corner(&real, i));
                let at = back.transform_point3(Vec3::from(mine.position));
                assert!(at.distance(Vec3::from(its.position)) < 1e-5);
                assert_eq!(
                    (mine.uv, mine.layer, mine.tint),
                    (its.uv, its.layer, its.tint)
                );
            }
            // What is its own wears its own skin, and all of it is inside.
            for i in real.indices.len()..parts[part].indices.len() {
                let v = corner(&parts[part], i);
                assert_eq!(v.layer, L);
                let p = back.transform_point3(Vec3::from(v.position));
                assert!(inside(p), "part {part}: {p}");
            }
        }
        for mesh in &parts[2..] {
            assert!(mesh.vertices.iter().all(|v| v.layer == L));
        }
    }

    #[test]
    fn it_counts_its_triangles_and_all_the_teeth_are_there() {
        let (plain, elite) = (triangles(false), triangles(true));
        assert!((1200..=1600).contains(&plain), "{plain}");
        assert!((60..=160).contains(&(elite - plain)), "{}", elite - plain);
    }

    #[test]
    fn it_gapes_and_hangs_its_tongue_out() {
        let parts = MIMIC_RIG.parts(false);
        let top = |part: usize| points(&parts[part]).map(|p| p.y).fold(f32::MIN, f32::max);
        let front = |part: usize| points(&parts[part]).map(|p| p.z).fold(f32::MAX, f32::min);
        assert!(
            (0.6..0.78).contains(&top(part::HEAD)),
            "{}",
            top(part::HEAD)
        );
        // Its lid is its upper jaw, as far over the rim as the box is high.
        assert!(top(part::HEAD) > top(part::TORSO) + 0.22);
        let tip = part::middle(0, part::RIGHT) + 1;
        assert!(front(tip) < front(part::TORSO) - 0.09, "{}", front(tip));
        // Up on four hands, all of them flat on the floor.
        for part in [
            part::forearm(0),
            part::forearm(1),
            part::shin(0),
            part::shin(1),
        ] {
            let low = points(&parts[part]).map(|p| p.y).fold(f32::MAX, f32::min);
            assert!((-1e-4..0.004).contains(&low), "part {part}: {low}");
        }
    }
}
