//! The wight, its shield and sword, and what marks its elites.
//!
//! A man-at-arms dead for an age and still on his feet: a dented iron hat
//! over a dried face, a rusted mail shirt to the thigh, and before all of it
//! a tall shield bound in iron, which is what is known of him first. The
//! shield is part of his left forearm and the short broad sword part of his
//! right, as the brute's club is of its: he never puts either down. Round
//! forms are smooth-shaded, iron and edges are not, and everything wears a
//! patch of his painted skin ([`crate::textures::wight`]).

use std::ops::Range;

use super::*;
use crate::textures::wight as skin;

/// The wight's skin, untinted: its colour is all painted.
const SKIN: Mat = Mat::new(layer::SKIN_WIGHT, 1.0, 1.0, 1.0);
/// The inside of the mail and under the hat's brim, out of the light.
const UNDER: Mat = Mat::new(layer::SKIN_WIGHT, 0.36, 0.35, 0.34);
/// Where faces meet at less than this, flesh and mail are rounded off.
const ROUND: f32 = 75.0;

/// A wight standing with its arms hanging: the shield at its left side,
/// the sword pointing at the floor ahead of its right.
pub(super) fn wight(art: &mut Art) {
    trunk(art);
    art.part(part::HEAD, |art| {
        head(art);
        hat(art);
    });
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
    }
}

/// The wight's joints, as modelled: upright, arms hanging.
pub(super) const WIGHT: Joints = Joints {
    neck: Vec3::new(0.0, 0.8, -0.012),
    waist: Vec3::new(0.0, 0.485, 0.0),
    arms: [
        [
            Vec3::new(0.14, 0.748, 0.0),
            Vec3::new(0.147, 0.568, 0.008),
            Vec3::new(0.15, 0.436, -0.004),
        ],
        [
            Vec3::new(-0.14, 0.748, 0.0),
            Vec3::new(-0.147, 0.568, 0.008),
            Vec3::new(-0.15, 0.436, -0.004),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.064, 0.485, 0.0),
            Vec3::new(0.068, 0.265, -0.006),
            Vec3::new(0.071, 0.055, 0.006),
        ],
        [
            Vec3::new(-0.064, 0.485, 0.0),
            Vec3::new(-0.068, 0.265, -0.006),
            Vec3::new(-0.071, 0.055, 0.006),
        ],
    ]),
};

/// Runs `f` with what it builds wrapped all the way round in `rect`, from
/// `a` (its foot) to `b`, its middle facing `front`.
fn round(art: &mut Art, rect: Rect, a: Vec3, b: Vec3, front: Vec3, f: impl FnOnce(&mut Art)) {
    art.wrapped(layer::SKIN_WIGHT, rect, a, b, front, TAU, f);
}

// ---------------------------------------------------------------------------
// The trunk.

/// Columns round the trunk, from the breast towards its right.
const TRUNK_COLUMNS: usize = 12;

/// The mail shirt's rings, hem to neck: height, half its width, and how far
/// its front and its back stand from the middle.
const SHIRT: [(f32, f32, f32, f32); 9] = [
    (0.36, 0.132, 0.108, 0.108),
    (0.45, 0.121, 0.096, 0.1),
    (0.52, 0.105, 0.08, 0.086),
    // Drawn in by the belt.
    (0.55, 0.104, 0.077, 0.084),
    (0.62, 0.118, 0.084, 0.09),
    (0.69, 0.136, 0.088, 0.094),
    (0.745, 0.14, 0.078, 0.088),
    (0.78, 0.098, 0.052, 0.07),
    (0.8, 0.046, 0.036, 0.046),
];
/// How far the hem is eaten away, column by column.
const HEM: [f32; TRUNK_COLUMNS] = [
    0.0, 0.03, 0.006, 0.0, 0.022, 0.05, 0.012, 0.0, 0.034, 0.008, 0.044, 0.012,
];

/// The mail shirt, belted and hanging in rags to the thigh, and the neck
/// coming up out of it.
fn trunk(art: &mut Art) {
    let ring = |(y, rx, front, back): (f32, f32, f32, f32), hem: bool, within: f32| {
        (0..TRUNK_COLUMNS)
            .map(|k| {
                let (s, c) = (TAU * k as f32 / TRUNK_COLUMNS as f32).sin_cos();
                let depth = if c >= 0.0 { front } else { back };
                let lift = if hem { HEM[k] } else { 0.0 };
                Vec3::new((rx - within) * s, y + lift, -(depth - within) * c)
            })
            .collect::<Vec<Vec3>>()
    };
    let outside: Vec<Vec<Vec3>> = SHIRT
        .iter()
        .enumerate()
        .map(|(i, &r)| ring(r, i == 0, 0.0))
        .collect();
    // Up inside the hem as far as can be seen.
    let inside = [ring(SHIRT[2], false, 0.01), ring(SHIRT[0], true, 0.002)];
    let [foot, top] = skin::MAIL_SPAN;
    let (foot, top) = (Vec3::Y * foot, Vec3::Y * top);
    art.smooth(ROUND, |art| {
        round(art, skin::MAIL, foot, top, Vec3::NEG_Z, |art| {
            shell(art, &outside, 0..TRUNK_COLUMNS, SKIN);
            shell(art, &inside, 0..TRUNK_COLUMNS, UNDER);
        });
        let neck = [
            (Vec3::new(0.0, 0.775, 0.008), 0.036, 0.036),
            (Vec3::new(0.0, 0.812, -0.002), 0.029, 0.031),
            (Vec3::new(0.0, 0.852, -0.004), 0.029, 0.032),
        ];
        let (a, b) = (neck[0].0, Vec3::new(0.0, 0.89, 0.0));
        round(art, skin::SCALP, a, b, Vec3::NEG_Z, |art| {
            art.sweep(&neck, 6, 0.0, Vec3::Z, false, SKIN);
        });
    });
}

// ---------------------------------------------------------------------------
// The head.

/// Columns round the head, in degrees from the front towards its right:
/// close together over the face, wide apart behind.
const HEAD_COLUMNS: [f32; 13] = [
    0.0, 17.0, 36.0, 58.0, 82.0, 115.0, 155.0, 205.0, 245.0, 278.0, 302.0, 324.0, 343.0,
];
const FACE_COLUMNS: Range<usize> = 9..17;
const BACK_COLUMNS: Range<usize> = 4..9;

/// The head's rings, chin to where the hat covers it: height, half width,
/// front and back (z), and how flat the front is (1 round, less flatter).
const HEAD_RINGS: [(f32, f32, f32, f32, f32); 7] = [
    (0.819, 0.025, -0.083, -0.03, 1.0),
    (0.834, 0.037, -0.088, -0.004, 0.8),
    // The cheeks, fallen in over the teeth.
    (0.846, 0.041, -0.086, 0.026, 0.8),
    // Cheekbones, sockets, brow.
    (0.861, 0.052, -0.087, 0.04, 0.6),
    (0.876, 0.05, -0.086, 0.046, 0.55),
    (0.892, 0.053, -0.091, 0.049, 0.6),
    (0.914, 0.053, -0.083, 0.05, 0.8),
];

/// The head as far up as the hat: skin on a skull, the sockets, the cheeks
/// and what was the nose sunk into it.
fn head(art: &mut Art) {
    let point = |deg: f32, (y, rx, front, back, flat): (f32, f32, f32, f32, f32)| {
        let (s, c) = deg.to_radians().sin_cos();
        let middle = (front + back) / 2.0;
        let mut z = if c >= 0.0 {
            middle + (front - middle) * c.powf(flat)
        } else {
            middle - (back - middle) * c
        };
        let x = rx * s;
        if c > 0.3 {
            let [ex, ey, ew, eh] = skin::EYE;
            let d = ((x.abs() - ex) / ew).powi(2) + ((y - ey) / eh).powi(2);
            z += 0.013 * (1.0 - d).max(0.0);
            // The bridge of the nose, broken off short.
            z -= 0.009 * (1.0 - (x / 0.012).powi(2) - ((y - 0.866) / 0.014).powi(2)).max(0.0);
        }
        Vec3::new(x, y, z)
    };
    let n = HEAD_COLUMNS.len();
    let mut rings = vec![vec![Vec3::new(0.0, 0.811, -0.06); n]];
    for ring in HEAD_RINGS {
        rings.push(HEAD_COLUMNS.iter().map(|&d| point(d, ring)).collect());
    }
    let [half, top, bottom] = skin::FACE_SPAN;
    art.smooth(ROUND, |art| {
        art.projected(
            layer::SKIN_WIGHT,
            skin::FACE,
            Vec3::new(half, top, 0.0),
            Vec3::new(-2.0 * half, 0.0, 0.0),
            Vec3::new(0.0, bottom - top, 0.0),
            |art| shell(art, &rings, FACE_COLUMNS, SKIN),
        );
        let (a, b) = (Vec3::new(0.0, 0.815, -0.02), Vec3::new(0.0, 0.93, -0.02));
        art.wrapped(layer::SKIN_WIGHT, skin::SCALP, a, b, Vec3::Z, 3.6, |art| {
            shell(art, &rings, BACK_COLUMNS, SKIN);
        });
    });
}

/// Sides to the hat.
const HAT_SIDES: usize = 12;
/// How much deeper the hat is than wide, and where its middle is.
const HAT_DEEP: f32 = 1.16;
const HAT_Z: f32 = -0.018;

/// The kettle hat: a round bowl pulled down to the brow, a dent beaten in
/// over one ear, and a wide sloping brim, bent where it was dropped.
fn hat(art: &mut Art) {
    // A ring of it, `dent` deep where the dent is.
    let ring = |y: f32, r: f32, dent: f32, edge: bool| {
        (0..HAT_SIDES)
            .map(|k| {
                let a = TAU * k as f32 / HAT_SIDES as f32;
                let (s, c) = a.sin_cos();
                // Its left (the viewer's right), as it is painted.
                let hit = (1.0 - ((k as f32 - 10.0) / 1.6).powi(2)).max(0.0);
                let r = r - dent * hit;
                let bent = match k {
                    _ if !edge => 0.0,
                    4 => -0.016,
                    5 => -0.007,
                    0 => 0.004,
                    _ => 0.0,
                };
                Vec3::new(r * s, y + bent, HAT_Z - r * HAT_DEEP * c)
            })
            .collect::<Vec<Vec3>>()
    };
    let edge = ring(0.893, 0.106, 0.0, true);
    let brow = ring(0.913, 0.068, 0.0, false);
    let bowl = [
        brow.clone(),
        ring(0.936, 0.0665, 0.012, false),
        ring(0.96, 0.053, 0.014, false),
        ring(0.977, 0.03, 0.003, false),
        vec![Vec3::new(0.0, 0.985, HAT_Z); HAT_SIDES],
    ];
    let at = |y: f32| Vec3::new(0.0, y, HAT_Z);
    let all = 0..HAT_SIDES;
    art.smooth(50.0, |art| {
        round(art, skin::HELM, at(0.913), at(0.985), Vec3::NEG_Z, |art| {
            shell(art, &bowl, all.clone(), SKIN);
        });
    });
    // The brim is laid by how far out it goes, its edge at the patch's foot.
    art.smooth(30.0, |art| {
        round(art, skin::BRIM, at(0.893), at(0.913), Vec3::NEG_Z, |art| {
            shell(art, &[edge.clone(), brow], all.clone(), SKIN);
            let under = ring(0.905, 0.05, 0.0, false);
            shell(art, &[under, edge], all, UNDER);
        });
    });
}

// ---------------------------------------------------------------------------
// The limbs.

/// The arm on `side`: a wide rotted sleeve of mail with next to nothing in
/// it, a bare forearm of bone and sinew, a closed hand; and in or on that,
/// the sword or the shield.
fn arm(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = WIGHT.arms[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = Vec3::new(sx, 0.0, 0.0);
    let upper = (elbow - shoulder).normalize();
    let lower = (wrist - elbow).normalize();
    art.part(part::arm(side), |art| {
        let at = |f: f32, r: f32| (shoulder.lerp(elbow, f), r, r);
        let path = [
            (shoulder - upper * 0.026 - out * 0.012, 0.0, 0.0),
            (shoulder - upper * 0.016 - out * 0.006, 0.032, 0.034),
            at(0.12, 0.045),
            at(0.68, 0.043),
            // The cuff, and the arm inside it.
            at(0.7, 0.023),
            at(1.0, 0.0215),
        ];
        art.smooth(ROUND, |art| {
            let top = shoulder - upper * 0.026;
            round(art, skin::SLEEVE, elbow, top, out, |art| {
                art.sweep(&path, 7, PI / 7.0, Vec3::X, false, SKIN);
            });
        });
    });
    art.part(part::forearm(side), |art| {
        let at = |f: f32, x: f32, z: f32| (elbow.lerp(wrist, f), x, z);
        let path = [
            (elbow - lower * 0.022, 0.0, 0.0),
            at(-0.04, 0.022, 0.024),
            at(0.22, 0.02, 0.025),
            at(0.62, 0.0145, 0.02),
            at(1.0, 0.012, 0.0165),
        ];
        art.smooth(ROUND, |art| {
            round(art, skin::FOREARM, wrist, elbow, out, |art| {
                art.sweep(&path, 6, 0.0, Vec3::Z, false, SKIN);
            });
            fist(art, wrist, sx);
        });
        if side == part::RIGHT {
            sword(art, palm(side));
        } else {
            shield(art);
        }
    });
}

/// The middle of what the hand on `side` is closed on.
fn palm(side: usize) -> Vec3 {
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    WIGHT.arms[side][2] + Vec3::new(-0.004 * sx, -0.034, -0.004)
}

/// A bony hand closed below `wrist`: the back of it outwards, four fingers
/// folded in, the thumb over them.
fn fist(art: &mut Art, wrist: Vec3, sx: f32) {
    let out = Vec3::new(sx, 0.0, 0.0);
    let at = |x: f32, y: f32, z: f32| wrist + Vec3::new(x * sx, y, z);
    let pad = [
        (at(0.0, 0.004, 0.0), 0.012, 0.0165),
        (at(0.003, -0.02, -0.002), 0.017, 0.024),
        (at(-0.001, -0.046, -0.004), 0.021, 0.026),
        (at(-0.005, -0.06, -0.004), 0.0, 0.0),
    ];
    let foot = at(0.0, -0.06, 0.0);
    // The patch is painted from the knuckles down to the wrist.
    round(art, skin::HAND, wrist, foot, out, |art| {
        art.sweep(&pad, 6, PI / 6.0, Vec3::Z, false, SKIN);
        art.limb(
            at(-0.008, -0.012, -0.02),
            at(-0.02, -0.043, -0.022),
            0.008,
            0.0065,
            4,
            SKIN,
        );
    });
}

/// The leg on `side`: a thigh in rotten hose, lost up in the mail; a shin
/// wound in rags; a split shoe.
fn leg(art: &mut Art, side: usize) {
    let [hip, knee, ankle] = WIGHT.legs.expect("the wight has legs")[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = Vec3::new(sx, 0.0, 0.0);
    let upper = (knee - hip).normalize();
    let lower = (ankle - knee).normalize();
    art.part(part::thigh(side), |art| {
        let at = |f: f32, r: f32| (hip.lerp(knee, f), r, r);
        let path = [
            at(0.0, 0.045),
            at(0.45, 0.043),
            at(0.85, 0.031),
            (knee + upper * 0.022, 0.0, 0.0),
        ];
        art.smooth(ROUND, |art| {
            round(art, skin::THIGH, knee, hip, out, |art| {
                art.sweep(&path, 6, 0.0, Vec3::Z, false, SKIN);
            });
        });
    });
    art.part(part::shin(side), |art| {
        let at = |f: f32, r: f32| (knee.lerp(ankle, f), r, r);
        let path = [
            (knee - lower * 0.026, 0.0, 0.0),
            (knee + Vec3::new(0.0, 0.006, -0.006), 0.031, 0.031),
            at(0.18, 0.028),
            at(0.36, 0.033),
            at(1.0, 0.021),
        ];
        art.smooth(ROUND, |art| {
            round(art, skin::SHIN, ankle, knee, Vec3::NEG_Z, |art| {
                art.sweep(&path, 7, PI / 7.0, Vec3::Z, false, SKIN);
            });
        });
        // The foot, turned out a little, flat on the floor.
        let on = |x: f32, y: f32, z: f32| Vec3::new(ankle.x + x * sx, y, ankle.z + z);
        let path = [
            (on(-0.002, 0.03, 0.036), 0.0, 0.0),
            (on(-0.002, 0.032, 0.028), 0.023, 0.032),
            (on(0.0, 0.036, -0.004), 0.027, 0.036),
            (on(0.007, 0.019, -0.062), 0.031, 0.019),
            (on(0.011, 0.012, -0.098), 0.019, 0.012),
            (on(0.012, 0.01, -0.106), 0.0, 0.0),
        ];
        let (toe, heel) = (path[5].0, path[0].0);
        art.smooth(ROUND, |art| {
            round(art, skin::FOOT, heel, toe, Vec3::Y, |art| {
                art.sweep(&path, 6, PI / 6.0, Vec3::Y, false, SKIN);
            });
        });
    });
}

// ---------------------------------------------------------------------------
// What it carries.

/// Which way the sword runs from the hand, as the arm hangs: ahead and
/// down, so that it is more in line with the forearm than across it.
pub(super) const SWORD_WAY: Vec3 = Vec3::new(0.0, -0.58, -0.8146);
/// How far along it from the hand its point is.
pub(super) const SWORD_REACH: f32 = 0.35;

/// The short broad sword, held at `grip`: a leaf of dull iron a hand wide
/// at the hilt, a stub of a cross, a lump of a pommel.
fn sword(art: &mut Art, grip: Vec3) {
    let along_it = |f: f32| grip + SWORD_WAY * f;
    // Edge on to the arm's swing: flat to either side.
    let flat = Vec3::X;
    let across = flat.cross(SWORD_WAY).normalize();
    let (base, point) = (along_it(0.036), along_it(SWORD_REACH));
    let half = 0.028;
    art.projected(
        layer::SKIN_WIGHT,
        skin::BLADE,
        point - across * half,
        across * (2.0 * half),
        base - point,
        |art| {
            // Four-sided and flat: a ridge down each face, an edge each way.
            let frame = Affine3A::from_mat3_translation(
                Mat3::from_cols(across.cross(SWORD_WAY).normalize(), SWORD_WAY, across),
                Vec3::ZERO,
            );
            let row = |f: f32, w: f32, thick: f32| {
                [
                    along_it(f) - across * w,
                    along_it(f) + frame.transform_vector3(Vec3::X) * thick,
                    along_it(f) + across * w,
                    along_it(f) - frame.transform_vector3(Vec3::X) * thick,
                ]
                .to_vec()
            };
            let rows = [
                row(0.036, 0.026, 0.0065),
                row(0.17, 0.0235, 0.0055),
                row(0.285, 0.0225, 0.0045),
                vec![point; 4],
            ];
            shell(art, &rows, 0..4, SKIN);
        },
    );
    let (butt, neck) = (along_it(-0.04), along_it(0.034));
    round(art, skin::HILT, butt, neck, flat, |art| {
        art.tube(butt, neck, 0.0095, 0.0105, 5, SKIN);
    });
    round(art, skin::IRON, butt, neck, flat, |art| {
        art.beam(
            along_it(0.036) - across * 0.046,
            along_it(0.036) + across * 0.046,
            Vec2::new(0.009, 0.007),
            Vec2::new(0.009, 0.007),
            SKIN,
        );
        art.lathe(
            along(along_it(-0.06), along_it(-0.032), 1.0, 1.0),
            &[(0.0, 0.0), (0.3, 0.017), (0.75, 0.017), (1.0, 0.0)],
            6,
            0.0,
            SKIN,
        );
    });
}

/// The middle of the shield's face, with the arm hanging: outside the
/// forearm, and as far behind it as puts it before the breastbone when the
/// arm is brought up in front (see `anim`).
pub(super) const SHIELD_AT: Vec3 = Vec3::new(-0.218, 0.546, 0.05);
/// Half the shield's width and half its height.
pub(super) const SHIELD_HALF: [f32; 2] = [0.16, 0.245];
/// How far its edges curve back from its middle, and how thick it is.
const SHIELD_BOW: f32 = 0.03;
const SHIELD_THICK: f32 = 0.013;

/// The shield: a tall board of planks with its corners rounded off, bowed
/// about the arm, an iron boss in the middle, and a piece hewn out of what
/// is its top edge when it is up. It hangs from the forearm, so that lifting
/// the forearm upright turns it end over end: it is painted as it is then.
fn shield(art: &mut Art) {
    let [half_wide, half_high] = SHIELD_HALF;
    // Down it (as it hangs), how wide it is and how far round the bow.
    const ROWS: [(f32, f32); 6] = [
        (-1.0, 0.74),
        (-0.87, 0.96),
        (-0.4, 1.0),
        (0.4, 1.0),
        (0.87, 0.96),
        (1.0, 0.74),
    ];
    const ACROSS: [f32; 5] = [-1.0, -0.52, 0.0, 0.52, 1.0];
    let point = |i: usize, j: usize, back: f32| {
        let ((v, wide), u) = (ROWS[i], ACROSS[j]);
        let u = u * wide;
        // The hewn piece.
        let bite = if (i, j) == (0, 1) { 0.032 } else { 0.0 };
        SHIELD_AT
            + Vec3::new(
                SHIELD_BOW * u * u + back,
                v * half_high + bite,
                u * half_wide,
            )
    };
    let (rows, cols) = (ROWS.len(), ACROSS.len());
    // Seen from in front as it is held up: its top is what hangs lowest.
    let corner = SHIELD_AT + Vec3::new(0.0, -half_high, half_wide);
    let right = Vec3::new(0.0, 0.0, -2.0 * half_wide);
    let down = Vec3::new(0.0, 2.0 * half_high, 0.0);
    let grid = |art: &mut Art, back: f32| {
        for i in 0..rows - 1 {
            for j in 0..cols - 1 {
                let mut face = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
                    .map(|(i, j)| point(i, j, back));
                if back > 0.0 {
                    face.reverse();
                }
                art.quad(face, SKIN);
            }
        }
    };
    art.projected(
        layer::SKIN_WIGHT,
        skin::SHIELD,
        corner,
        right,
        down,
        |art| art.smooth(40.0, |art| grid(art, 0.0)),
    );
    art.projected(
        layer::SKIN_WIGHT,
        skin::SHIELD_BACK,
        corner + right,
        -right,
        down,
        |art| grid(art, SHIELD_THICK),
    );
    // Its edge, all the way round.
    let mut outline: Vec<(usize, usize)> = (0..cols).map(|j| (0, j)).collect();
    outline.extend((1..rows).map(|i| (i, cols - 1)));
    outline.extend((0..cols - 1).rev().map(|j| (rows - 1, j)));
    outline.extend((1..rows - 1).rev().map(|i| (i, 0)));
    let (inner, outer) = (SHIELD_AT, SHIELD_AT + Vec3::Y * 0.2);
    round(art, skin::IRON, inner, outer, Vec3::NEG_X, |art| {
        for (k, &(i, j)) in outline.iter().enumerate() {
            let (i1, j1) = outline[(k + 1) % outline.len()];
            art.quad(
                [
                    point(i, j, SHIELD_THICK),
                    point(i1, j1, SHIELD_THICK),
                    point(i1, j1, 0.0),
                    point(i, j, 0.0),
                ],
                SKIN,
            );
        }
    });
    let front = SHIELD_AT + Vec3::X * 0.002;
    let boss = front - Vec3::X * 0.036;
    round(art, skin::IRON, front, boss, Vec3::Y, |art| {
        art.smooth(40.0, |art| {
            art.revolve(
                along(front, boss, 1.0, 1.0),
                &[(0.0, 0.047), (0.55, 0.037), (1.0, 0.0)],
                8,
                0.0,
                false,
                SKIN,
            );
        });
    });
    // The strap round the forearm, and the bar in the hand.
    let [_, elbow, wrist] = WIGHT.arms[part::LEFT];
    let arm = elbow.lerp(wrist, 0.3);
    let board = SHIELD_AT.x + SHIELD_THICK + 0.004;
    round(art, skin::HILT, arm, arm + Vec3::Y * 0.03, Vec3::X, |art| {
        art.block(
            Vec3::new(board, arm.y - 0.011, arm.z - 0.03),
            Vec3::new(arm.x + 0.028, arm.y + 0.011, arm.z + 0.03),
            SKIN,
        );
        let hand = palm(part::LEFT);
        art.block(
            Vec3::new(board, hand.y - 0.008, hand.z - 0.036),
            Vec3::new(hand.x + 0.008, hand.y + 0.008, hand.z + 0.036),
            SKIN,
        );
    });
}

// ---------------------------------------------------------------------------
// The elite's marks.

/// What marks an elite wight: a stiff crest in the red of rank along its
/// hat, plates on its sword shoulder, and spikes on its shield.
pub(super) fn wight_elite_gear(art: &mut Art) {
    art.part(part::HEAD, crest);
    let shoulder = WIGHT.arms[part::RIGHT][0];
    let (foot, top) = (shoulder - Vec3::Y * 0.05, shoulder + Vec3::Y * 0.09);
    round(art, skin::IRON, foot, top, Vec3::X, |art| {
        art.smooth(40.0, |art| {
            // Three plates lapped down over the shoulder, the top one
            // turned up into a guard for the neck.
            for (out, up, wide) in [
                (-0.012, 0.05, 0.03),
                (0.018, 0.034, 0.025),
                (0.04, 0.01, 0.022),
            ] {
                let at = |z: f32, lift: f32| shoulder + Vec3::new(out - lift * 0.4, up + lift, z);
                let plate = [
                    (at(-0.062, -0.006), 0.004, wide * 0.8),
                    (at(0.0, 0.02), 0.004, wide),
                    (at(0.062, -0.006), 0.004, wide * 0.8),
                ];
                let slope = Vec3::new(1.0, -0.7, 0.0).normalize();
                art.sweep(&plate, 4, 0.0, slope, true, SKIN);
            }
        });
        let foot = shoulder + Vec3::new(-0.034, 0.066, 0.0);
        art.beam(
            foot - Vec3::Z * 0.045,
            foot + Vec3::Z * 0.045,
            Vec2::new(0.004, 0.024),
            Vec2::new(0.004, 0.024),
            SKIN,
        );
    });
    art.part(part::forearm(part::LEFT), |art| {
        let [half_wide, half_high] = SHIELD_HALF;
        let spike = |art: &mut Art, base: Vec3, long: f32, r: f32| {
            let tip = base - Vec3::X * long;
            round(art, skin::IRON, base, tip, Vec3::Y, |art| {
                art.cone(base, tip, r, 5, SKIN);
            });
        };
        spike(art, SHIELD_AT - Vec3::X * 0.028, 0.085, 0.021);
        for (u, v) in [(-0.6, -0.6), (0.6, -0.6), (-0.6, 0.6), (0.6, 0.6)] {
            let off = Vec3::new(SHIELD_BOW * u * u, v * half_high, u * half_wide);
            spike(art, SHIELD_AT + off, 0.04, 0.013);
        }
    });
}

/// The crest: a brush of stiff hair standing along the top of the hat from
/// brow to nape, in a rusted holder.
fn crest(art: &mut Art) {
    // (z, foot, top, half as thick) from front to back.
    const HAIR: [(f32, f32, f32, f32); 6] = [
        (-0.082, 0.946, 0.972, 0.005),
        (-0.058, 0.962, 1.018, 0.009),
        (-0.018, 0.978, 1.046, 0.011),
        (0.026, 0.966, 1.04, 0.011),
        (0.062, 0.938, 1.008, 0.009),
        (0.084, 0.912, 0.95, 0.004),
    ];
    let (front, back) = (HAIR[0].0, HAIR[5].0);
    art.projected(
        layer::SKIN_WIGHT,
        skin::CREST,
        Vec3::new(0.0, 1.046, front),
        Vec3::new(0.0, 0.0, back - front),
        Vec3::new(0.0, 0.92 - 1.046, 0.0),
        |art| {
            for w in HAIR.windows(2) {
                // Bottom, then top; front, then back.
                let at = |(z, foot, top, thick): (f32, f32, f32, f32), i: usize| {
                    let (y, x) = if i & 2 != 0 {
                        (top, thick * 0.6)
                    } else {
                        (foot, thick)
                    };
                    Vec3::new(sign(i, 0) * x, y, z)
                };
                let c: [Vec3; 8] =
                    std::array::from_fn(|i| at(if i & 4 != 0 { w[1] } else { w[0] }, i));
                // The sides and the top: the rest is inside it.
                for face in [HEXA_FACES[0], HEXA_FACES[1], HEXA_FACES[4]] {
                    art.quad(face.map(|i| c[i]), SKIN);
                }
            }
            let ends = [(HAIR[0], true), (HAIR[5], false)];
            for ((z, foot, top, thick), ahead) in ends {
                let mut face = [
                    Vec3::new(thick, foot, z),
                    Vec3::new(-thick, foot, z),
                    Vec3::new(-thick * 0.6, top, z),
                    Vec3::new(thick * 0.6, top, z),
                ];
                if !ahead {
                    face.reverse();
                }
                art.quad(face, SKIN);
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(mesh: &MeshData) -> (Vec3, Vec3) {
        mesh.vertices.iter().map(|v| Vec3::from(v.position)).fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), p| (lo.min(p), hi.max(p)),
        )
    }

    #[test]
    fn the_wight_wears_its_painted_skin_and_counts_its_triangles() {
        let plain = build(Model::Wight);
        let mut elite = Art::new(DENSITY);
        wight(&mut elite);
        wight_elite_gear(&mut elite);
        for mesh in [&plain, &elite.mesh] {
            assert!(mesh.vertices.iter().all(|v| v.layer == layer::SKIN_WIGHT));
        }
        let p = plain.indices.len() / 3;
        assert!((1000..=1600).contains(&p), "{p}");
        let extra = elite.mesh.indices.len() / 3 - p;
        assert!((60..=160).contains(&extra), "{extra}");
    }

    #[test]
    fn the_wight_is_a_man_behind_a_tall_shield() {
        let parts = WIGHT_RIG.parts(false);
        // Its feet are on the floor and it is as tall as a skeleton.
        let (lo, hi) = span(&build(Model::Wight));
        assert!(lo.y.abs() < 0.01 && (0.95..1.02).contains(&hi.y), "{hi}");
        // The shield is half as tall as it is, wider than its trunk,
        // and hangs outside its left arm clear of its side and of the floor.
        let (lo, hi) = span(&parts[part::forearm(part::LEFT)]);
        assert!(hi.y - lo.y > 0.48 && lo.y > 0.2, "{lo} {hi}");
        let (trunk_lo, trunk_hi) = span(&parts[part::TORSO]);
        assert!(hi.z - lo.z > trunk_hi.x - trunk_lo.x);
        let board = SHIELD_AT.x + SHIELD_THICK + SHIELD_BOW;
        assert!(board < trunk_lo.x, "{board} against {trunk_lo}");
        // The hat's brim stands out past the face, over the eyes.
        let (_, crown) = span(&parts[part::HEAD]);
        let brim = parts[part::HEAD]
            .vertices
            .iter()
            .map(|v| v.position[0])
            .fold(0.0, f32::max);
        assert!(brim > 1.7 * 0.053 && crown.y > skin::EYE[1] + 0.09);
        // The sword is short, and points ahead of the hand.
        let (lo, _) = span(&parts[part::forearm(part::RIGHT)]);
        assert!(lo.z < -0.25 && lo.y > 0.1, "{lo}");
    }

    #[test]
    fn an_elite_wight_is_crested_and_spiked() {
        let (plain, elite) = (WIGHT_RIG.parts(false), WIGHT_RIG.parts(true));
        let head = |p: &[MeshData; part::COUNT]| span(&p[part::HEAD]).1.y;
        assert!(head(&elite) > head(&plain) + 0.05);
        let boss = |p: &[MeshData; part::COUNT]| span(&p[part::forearm(part::LEFT)]).0.x;
        assert!(boss(&elite) < boss(&plain) - 0.05);
        assert!(elite[part::TORSO].indices.len() > plain[part::TORSO].indices.len());
    }
}
