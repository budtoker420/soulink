//! The cave troll: the Caves' boss.
//!
//! As much of the cave as in it: a hunched hill of hide with the rock grown
//! into it, broken slabs standing in rows down its back and over boulders
//! of shoulders, moss hanging off whatever faces up. Its arms are as long
//! as it is tall and end in fists that all but rest on the floor; its legs
//! are short and bowed; its head is a small thing sunk between the
//! shoulders and carried out in front of them, all jaw and tusks. It wears
//! its own skin ([`crate::textures::cave_troll`]) on every part, and
//! nothing else: no plate, no weapon.

use super::*;
use crate::textures::cave_troll as skin;

/// The troll's skin, untinted: the picture carries the colour.
const SKIN: Mat = Mat::new(layer::SKIN_CAVE_TROLL, 1.0, 1.0, 1.0);
/// The inside of its rags, in shadow.
const INSIDE: Mat = Mat::new(layer::SKIN_CAVE_TROLL, 0.4, 0.4, 0.4);
const L: u32 = layer::SKIN_CAVE_TROLL;
const ROUND: (f32, f32) = (-PI, PI);

/// The troll, hunched over its hanging fists.
pub(super) fn cave_troll(art: &mut Art) {
    trunk(art);
    crags(art);
    rags(art);
    art.part(part::HEAD, head);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
    }
}

/// The troll's joints, as modelled.
pub(super) const CAVE_TROLL: Joints = Joints {
    neck: Vec3::new(0.0, 1.07, -0.2),
    waist: Vec3::new(0.0, 0.55, 0.1),
    arms: [
        [
            Vec3::new(0.32, 1.08, -0.06),
            Vec3::new(0.35, 0.7, -0.02),
            Vec3::new(0.34, 0.29, -0.14),
        ],
        [
            Vec3::new(-0.32, 1.08, -0.06),
            Vec3::new(-0.35, 0.7, -0.02),
            Vec3::new(-0.34, 0.29, -0.14),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.17, 0.52, 0.1),
            Vec3::new(0.22, 0.3, -0.02),
            Vec3::new(0.225, 0.1, 0.07),
        ],
        [
            Vec3::new(-0.17, 0.52, 0.1),
            Vec3::new(-0.22, 0.3, -0.02),
            Vec3::new(-0.225, 0.1, 0.07),
        ],
    ]),
};

/// The trunk: narrow hips, a hard paunch, and all the rest of it shoulders,
/// rolled forward into a hump higher than its head.
fn trunk(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, 0.44, 0.1), 0.17, 0.15),
        (Vec3::new(0.0, 0.56, 0.08), 0.23, 0.2),
        (Vec3::new(0.0, 0.7, 0.025), 0.255, 0.235),
        (Vec3::new(0.0, 0.84, -0.01), 0.265, 0.235),
        (Vec3::new(0.0, 0.97, -0.02), 0.3, 0.235),
        (Vec3::new(0.0, 1.1, -0.005), 0.325, 0.235),
        (Vec3::new(0.0, 1.21, 0.03), 0.285, 0.205),
        (Vec3::new(0.0, 1.3, 0.055), 0.2, 0.15),
        (Vec3::new(0.0, 1.35, 0.065), 0.1, 0.08),
    ];
    let half = (0.0, PI);
    art.smooth(75.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::TORSO, (0.44, 1.37), 0.03, half, |a| {
                hull(a, &rings, half, 7, 0.9, &[], SKIN);
                let (foot, top) = (rings[0].0, rings[8].0);
                lid(a, rings[0], half, 7, 0.9, foot, false, SKIN);
                lid(a, rings[8], half, 7, 0.9, top + Vec3::Y * 0.015, true, SKIN);
            });
        });
    });
}

/// The outline of a broken slab, half as wide as 1 and as tall as 1, its
/// foot along the bottom, anticlockwise from its face.
type Outline = [(f32, f32); 6];

/// Three ways for a slab to have broken.
const BROKEN: [Outline; 3] = [
    [
        (-0.9, 0.0),
        (0.95, 0.0),
        (1.0, 0.55),
        (0.45, 1.0),
        (-0.25, 0.82),
        (-0.85, 0.6),
    ],
    [
        (-1.0, 0.0),
        (0.9, 0.0),
        (0.8, 0.62),
        (0.1, 0.9),
        (-0.5, 1.0),
        (-1.05, 0.4),
    ],
    [
        (-0.8, 0.0),
        (0.85, 0.0),
        (1.0, 0.45),
        (0.7, 0.8),
        (-0.05, 1.0),
        (-0.95, 0.4),
    ],
];

/// A slab of rock grown out of the hide at `base`: `size` is half its
/// width, its height and half its thickness, `up` the way it stands and
/// `face` roughly the way its broad side looks. Cut hard, its face smaller
/// than its back, moss along its top.
fn slab(art: &mut Art, base: Vec3, up: Vec3, face: Vec3, size: Vec3, broken: usize) {
    let up = up.normalize();
    let face = (face - up * up.dot(face)).normalize();
    let across = up.cross(face);
    let (w, h, t) = (size.x, size.y, size.z);
    let at = |(x, y): (f32, f32), k: f32, out: f32| {
        let y = 0.45 + (y - 0.45) * k;
        base + across * (x * k * w) + up * (y * h) + face * out
    };
    let outline = BROKEN[broken % BROKEN.len()];
    let front = outline.map(|p| at(p, 0.78, t));
    let back = outline.map(|p| at(p, 1.0, -0.6 * t));
    art.projected(
        L,
        skin::STONE,
        base + up * h - across * w,
        across * (2.0 * w),
        -up * h,
        |a| {
            for k in 1..5 {
                a.tri(front[0], front[k], front[k + 1], SKIN);
                a.tri(back[0], back[k + 1], back[k], SKIN);
            }
            // (The foot is buried, so it is left open.)
            for i in 1..6 {
                let j = (i + 1) % 6;
                a.quad([back[i], back[j], front[j], front[i]], SKIN);
            }
        },
    );
}

/// A hank of moss hanging from `base` along `way`.
fn moss(art: &mut Art, base: Vec3, way: Vec3, r: f32) {
    along_path(art, L, skin::MOSS_HANK, &[base, base + way], Vec3::X, |a| {
        a.cone(base, base + way, r, 3, SKIN);
    });
}

/// The rock on its back: three rows of slabs, the biggest over the hump
/// where they stand up behind its head, laid back one over another down to
/// its loins, with moss hanging from between them.
fn crags(art: &mut Art) {
    let back = Vec3::new(0.0, -0.35, 0.9);
    for (i, (base, up, size)) in [
        ((0.02, 1.27, 0.06), (0.06, 0.95, 0.25), (0.15, 0.215, 0.05)),
        ((0.165, 1.2, 0.05), (0.4, 0.9, 0.2), (0.125, 0.21, 0.046)),
        (
            (-0.155, 1.215, 0.06),
            (-0.32, 0.9, 0.22),
            (0.13, 0.19, 0.046),
        ),
        ((-0.02, 1.14, 0.17), (-0.05, 0.7, 0.7), (0.175, 0.24, 0.055)),
        ((0.17, 1.03, 0.15), (0.35, 0.6, 0.7), (0.14, 0.23, 0.05)),
        ((-0.17, 1.04, 0.15), (-0.4, 0.6, 0.7), (0.14, 0.24, 0.05)),
        ((0.02, 0.93, 0.18), (0.05, 0.5, 0.8), (0.165, 0.22, 0.05)),
        ((0.13, 0.8, 0.16), (0.25, 0.4, 0.8), (0.12, 0.18, 0.042)),
        ((-0.13, 0.8, 0.16), (-0.25, 0.4, 0.8), (0.12, 0.19, 0.042)),
    ]
    .into_iter()
    .enumerate()
    {
        slab(art, base.into(), up.into(), back, size.into(), i);
    }
    for (base, way, r) in [
        ((0.2, 1.17, -0.13), (0.03, -0.17, -0.04), 0.04),
        ((0.13, 1.15, -0.18), (0.0, -0.12, -0.035), 0.035),
        ((-0.17, 1.17, -0.15), (-0.01, -0.2, -0.04), 0.042),
        ((-0.24, 1.14, -0.1), (-0.02, -0.12, -0.05), 0.035),
        ((0.09, 0.8, 0.22), (0.02, -0.2, 0.05), 0.045),
        ((-0.06, 0.82, 0.23), (0.0, -0.24, 0.04), 0.045),
    ] {
        moss(art, base.into(), way.into(), r);
    }
}

/// What hangs round its loins: moss, roots and the skin of something,
/// grown together, ragged at the hem.
fn rags(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, 0.34, 0.075), 0.265, 0.235),
        (Vec3::new(0.0, 0.58, 0.075), 0.24, 0.215),
    ];
    let hem = [0.0, 0.07, 0.015, 0.09, 0.03, 0.08, 0.0];
    let hem_back = [0.0, 0.08, 0.03, 0.09, 0.015, 0.07, 0.0];
    let half = (0.0, PI);
    art.smooth(60.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::RAGS, (0.34, 0.58), 0.075, half, |a| {
                hull(a, &rings, half, 6, 1.0, &hem, SKIN);
                let inner = rings.map(|(c, rx, rz)| (c, rx - 0.006, rz - 0.006));
                hull(a, &inner, (PI, 0.0), 6, 1.0, &hem_back, INSIDE);
            });
        });
    });
}

/// The head: low, broad and small, a shelf of rock for a brow, a blunt lump
/// of a nose, and an underjaw shut over the upper lip with a tusk standing
/// up at each corner; a beard of moss under it.
fn head(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, 0.965, -0.31), 0.07, 0.07),
        (Vec3::new(0.0, 0.99, -0.345), 0.12, 0.115),
        (Vec3::new(0.0, 1.04, -0.355), 0.128, 0.13),
        (Vec3::new(0.0, 1.08, -0.335), 0.118, 0.118),
        (Vec3::new(0.0, 1.125, -0.325), 0.11, 0.108),
        (Vec3::new(0.0, 1.165, -0.325), 0.112, 0.114),
        (Vec3::new(0.0, 1.205, -0.3), 0.092, 0.098),
        (Vec3::new(0.0, 1.235, -0.275), 0.055, 0.06),
    ];
    let (foot, top) = (Vec3::new(0.0, 0.965, -0.32), Vec3::new(0.0, 1.245, -0.32));
    art.smooth(65.0, |a| {
        a.wrapped(L, skin::FACE, foot, top, Vec3::NEG_Z, TAU, |a| {
            hull(a, &rings, ROUND, 10, 0.9, &[], SKIN);
            lid(a, rings[0], ROUND, 10, 0.9, rings[0].0, false, SKIN);
            let crown = Vec3::new(0.0, 1.243, -0.265);
            lid(a, rings[7], ROUND, 10, 0.9, crown, true, SKIN);
            // The nose, broad and flat.
            a.smooth(110.0, |a| {
                a.beam(
                    Vec3::new(0.0, 1.135, -0.42),
                    Vec3::new(0.0, 1.083, -0.49),
                    Vec2::new(0.022, 0.035),
                    Vec2::new(0.036, 0.018),
                    SKIN,
                );
            });
        });
    });
    art.mirrored(|a| {
        // Half the brow, a ledge of rock over the eye.
        fill(
            a,
            L,
            skin::STONE,
            Vec3::new(0.06, 1.165, -0.43),
            0.17,
            |a| {
                a.beam(
                    Vec3::new(-0.002, 1.15, -0.44),
                    Vec3::new(0.122, 1.178, -0.375),
                    Vec2::new(0.022, 0.03),
                    Vec2::new(0.02, 0.022),
                    SKIN,
                );
            },
        );
        // A tusk, out of the corner of the jaw, bent up past the nose.
        let tusk = [
            (Vec3::new(0.07, 1.03, -0.452), 0.024, 0.024),
            (Vec3::new(0.09, 1.075, -0.495), 0.021, 0.021),
            (Vec3::new(0.098, 1.13, -0.5), 0.013, 0.013),
            (Vec3::new(0.092, 1.175, -0.488), 0.0, 0.0),
        ];
        along_path(a, L, skin::TUSK, &tusk.map(|p| p.0), Vec3::NEG_Z, |a| {
            a.smooth(70.0, |a| a.sweep(&tusk, 5, 0.0, Vec3::Z, false, SKIN));
        });
        // A smaller tooth beside it.
        let root = Vec3::new(0.034, 1.045, -0.474);
        let tip = root + Vec3::new(0.004, 0.042, -0.01);
        along_path(a, L, skin::TUSK, &[root, tip], Vec3::NEG_Z, |a| {
            a.cone(root, tip, 0.0105, 3, SKIN);
        });
        // An ear like a torn leaf.
        let ear = [
            (Vec3::new(0.095, 1.115, -0.3), 0.022, 0.012),
            (Vec3::new(0.15, 1.135, -0.29), 0.034, 0.008),
            (Vec3::new(0.215, 1.12, -0.27), 0.0, 0.0),
        ];
        along_path(a, L, skin::EAR, &ear.map(|p| p.0), Vec3::NEG_Z, |a| {
            a.smooth(80.0, |a| a.sweep(&ear, 4, 0.0, Vec3::Z, false, SKIN));
        });
    });
    for (x, z, length) in [
        (-0.07, -0.4, 0.09),
        (-0.025, -0.43, 0.15),
        (0.03, -0.425, 0.125),
        (0.075, -0.395, 0.08),
    ] {
        moss(
            art,
            Vec3::new(x, 0.995, z),
            Vec3::new(0.2 * x, -length, 0.03),
            0.03,
        );
    }
}

/// An arm on `side`: a boulder of a shoulder with a slab standing on it, an
/// upper arm all sinew, a forearm heavier than its thigh, shingled in rock
/// down the outside, and a bare fist.
fn arm(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [shoulder, elbow, wrist] = CAVE_TROLL.arms[side];
    art.part(part::arm(side), |a| {
        hung(a, shoulder, elbow - shoulder, |a| {
            let rings = [
                (Vec3::new(0.0, -0.4, 0.0), 0.078, 0.082),
                (Vec3::new(0.0, -0.26, -0.012), 0.098, 0.106),
                (Vec3::new(0.0, -0.12, 0.0), 0.112, 0.116),
                (Vec3::new(0.0, 0.0, 0.0), 0.1, 0.1),
            ];
            let (foot, top) = (Vec3::NEG_Y * 0.42, Vec3::Y * 0.02);
            a.smooth(75.0, |a| {
                a.wrapped(L, skin::ARM, foot, top, Vec3::NEG_Z, sx * TAU, |a| {
                    hull(a, &rings, ROUND, 8, 1.0, &[], SKIN);
                    lid(a, rings[0], ROUND, 8, 1.0, foot, false, SKIN);
                });
            });
            // The boulder, left rough: only its shallow edges worn round.
            let middle = Vec3::new(sx * 0.012, 0.02, 0.005);
            let r = Vec3::new(0.15, 0.16, 0.17);
            let (foot, top) = (middle - Vec3::Y * r.y, middle + Vec3::Y * r.y);
            a.smooth(36.0, |a| {
                a.wrapped(L, skin::BOULDER, foot, top, Vec3::X * sx, sx * TAU, |a| {
                    a.ball(middle, r, 7, 4, SKIN);
                });
            });
            slab(
                a,
                middle + Vec3::new(sx * 0.02, 0.09, 0.03),
                Vec3::new(sx * 0.3, 1.0, 0.25),
                Vec3::Z,
                Vec3::new(0.075, 0.15, 0.03),
                side + 1,
            );
            for (at, way) in [
                ((0.1, -0.04, -0.1), (0.01, -0.17, 0.0)),
                ((0.12, -0.05, 0.05), (0.01, -0.21, 0.01)),
            ] {
                let (at, way) = (Vec3::from(at), Vec3::from(way));
                let turn = Vec3::new(sx, 1.0, 1.0);
                moss(a, at * turn, way * turn, 0.036);
            }
        });
    });
    art.part(part::forearm(side), |a| {
        hung(a, elbow, wrist - elbow, |a| {
            let l = wrist.distance(elbow);
            let rings = [
                (Vec3::new(0.0, -l - 0.02, 0.0), 0.07, 0.078),
                (Vec3::new(0.0, -l + 0.08, 0.0), 0.095, 0.105),
                (Vec3::new(0.0, -0.2, 0.0), 0.114, 0.12),
                (Vec3::new(0.0, -0.06, 0.012), 0.098, 0.102),
                (Vec3::new(0.0, 0.045, 0.012), 0.066, 0.07),
            ];
            let (foot, top) = (Vec3::NEG_Y * (l + 0.02), Vec3::Y * 0.07);
            a.smooth(75.0, |a| {
                a.wrapped(L, skin::FOREARM, foot, top, Vec3::NEG_Z, sx * TAU, |a| {
                    hull(a, &rings, ROUND, 8, 1.0, &[], SKIN);
                    let apex = Vec3::new(0.0, 0.065, 0.012);
                    lid(a, rings[4], ROUND, 8, 1.0, apex, true, SKIN);
                });
            });
            // Two slabs down the outside, the upper lapping the lower, the
            // broken ends towards the elbow.
            for (i, (y, out, h)) in [(-0.33, 0.078, 0.17), (-0.2, 0.088, 0.2)]
                .into_iter()
                .enumerate()
            {
                slab(
                    a,
                    Vec3::new(sx * out, y, 0.01),
                    Vec3::new(sx * 0.16, 1.0, 0.12),
                    Vec3::new(sx, 0.0, 0.25),
                    Vec3::new(0.095, h + 0.02, 0.028),
                    i + 2 * side,
                );
            }
            for (y, length) in [(-0.1, 0.15), (-0.22, 0.12)] {
                moss(
                    a,
                    Vec3::new(sx * 0.03, y, 0.095),
                    Vec3::new(0.0, -length, 0.045),
                    0.034,
                );
            }
            a.scaled(Vec3::NEG_Y * l, 1.16, |a| fist(a, sx, l));
        });
    });
}

/// A clenched fist below the wrist at `(0, -l, 0)` in the forearm's frame,
/// as big as its owner's head: four fingers rolled in towards the body, so
/// that it rests on their knuckles, and a thumb across the front.
fn fist(art: &mut Art, sx: f32, l: f32) {
    let y = -l;
    let rings = [
        (Vec3::new(0.0, y - 0.13, 0.0), 0.062, 0.088),
        (Vec3::new(0.0, y - 0.085, 0.0), 0.086, 0.108),
        (Vec3::new(0.0, y - 0.01, 0.0), 0.076, 0.088),
    ];
    let (foot, top) = (Vec3::Y * (y - 0.17), Vec3::Y * y);
    art.smooth(70.0, |a| {
        a.wrapped(L, skin::FIST, foot, top, Vec3::NEG_Z, sx * TAU, |a| {
            hull(a, &rings, ROUND, 8, 0.8, &[], SKIN);
            for i in 0..4 {
                let z = -0.075 + 0.05 * i as f32;
                let drop = if i == 1 || i == 2 { 0.14 } else { 0.132 };
                a.limb(
                    Vec3::new(sx * 0.052, y - drop + 0.012, z),
                    Vec3::new(-sx * 0.055, y - drop, z),
                    0.032,
                    0.027,
                    5,
                    SKIN,
                );
            }
            a.limb(
                Vec3::new(sx * 0.045, y - 0.045, -0.085),
                Vec3::new(-sx * 0.045, y - 0.095, -0.115),
                0.031,
                0.025,
                5,
                SKIN,
            );
        });
    });
}

/// A leg on `side`: short and bowed, as thick at the ankle as at the knee,
/// on a broad bare foot.
fn leg(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [hip, knee, ankle] = CAVE_TROLL.legs.expect("the troll has legs")[side];
    art.part(part::thigh(side), |a| {
        hung(a, hip, knee - hip, |a| {
            let rings = [
                (Vec3::new(0.0, -0.265, 0.0), 0.09, 0.095),
                (Vec3::new(0.0, -0.15, -0.012), 0.118, 0.126),
                (Vec3::new(0.0, -0.03, 0.0), 0.125, 0.135),
                (Vec3::new(0.0, 0.05, 0.0), 0.1, 0.11),
            ];
            let (foot, top) = (Vec3::NEG_Y * 0.29, Vec3::Y * 0.05);
            a.smooth(75.0, |a| {
                a.wrapped(L, skin::THIGH, foot, top, Vec3::NEG_Z, sx * TAU, |a| {
                    hull(a, &rings, ROUND, 8, 1.0, &[], SKIN);
                    lid(a, rings[0], ROUND, 8, 1.0, foot, false, SKIN);
                });
            });
        });
    });
    art.part(part::shin(side), |a| {
        hung(a, knee, ankle - knee, |a| {
            let l = ankle.distance(knee);
            let rings = [
                (Vec3::new(0.0, -l - 0.02, 0.0), 0.085, 0.085),
                (Vec3::new(0.0, -0.1, 0.012), 0.1, 0.108),
                (Vec3::new(0.0, 0.0, 0.0), 0.098, 0.1),
                (Vec3::new(0.0, 0.05, 0.005), 0.07, 0.072),
            ];
            let (foot, top) = (Vec3::NEG_Y * (l + 0.02), Vec3::Y * 0.075);
            a.smooth(75.0, |a| {
                a.wrapped(L, skin::SHIN, foot, top, Vec3::NEG_Z, sx * TAU, |a| {
                    hull(a, &rings, ROUND, 8, 1.0, &[], SKIN);
                    lid(a, rings[3], ROUND, 8, 1.0, top, true, SKIN);
                });
            });
        });
        foot(a, ankle);
    });
}

/// A broad foot flat on the floor under `ankle`, with three toes nailed in
/// stone.
fn foot(art: &mut Art, ankle: Vec3) {
    let heel = Vec3::new(ankle.x, 0.05, ankle.z + 0.05);
    let ball = Vec3::new(ankle.x, 0.05, ankle.z - 0.17);
    art.smooth(80.0, |a| {
        a.wrapped(L, skin::FOOT, heel, ball, Vec3::Y, TAU, |a| {
            let path = [
                (ankle + Vec3::new(0.0, 0.0, 0.045), 0.06, 0.05),
                (heel + Vec3::new(0.0, 0.004, 0.0), 0.082, 0.052),
                (heel.lerp(ball, 0.55), 0.096, 0.05),
                (ball, 0.1, 0.038),
            ];
            a.sweep(&path, 8, 0.0, Vec3::new(0.0, 1.0, -0.3), true, SKIN);
        });
    });
    for spread in [-1.0f32, 0.0, 1.0] {
        let base = ball + Vec3::new(spread * 0.066, 0.002, 0.02);
        let tip = base + Vec3::new(spread * 0.02, -0.004, -0.095 + 0.02 * spread.abs());
        along_path(art, L, skin::TOE, &[base, tip], Vec3::Y, |a| {
            a.smooth(70.0, |a| a.limb(base, tip, 0.036, 0.024, 5, SKIN));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{anim, bestiary::EnemyKind};

    fn bounds(mesh: &MeshData) -> (Vec3, Vec3) {
        mesh.vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
        )
    }

    #[test]
    fn it_wears_its_painted_skin_and_counts_its_triangles() {
        let mesh = build(Model::CaveTroll);
        assert!(mesh.vertices.iter().all(|v| v.layer == L));
        let triangles = mesh.indices.len() / 3;
        assert!((1200..=2000).contains(&triangles), "{triangles}");
    }

    #[test]
    fn it_is_all_back_and_arms_with_a_small_head_sunk_in_front() {
        let parts = build_parts(Model::CaveTroll, false).unwrap();
        let (head_lo, head_hi) = bounds(&parts[part::HEAD]);
        let (trunk_lo, trunk_hi) = bounds(&parts[part::TORSO]);
        // The rock on its back stands well over its head, which is out in
        // front of its chest and a third as wide as its shoulders or so.
        assert!(trunk_hi.y > head_hi.y + 0.15, "{trunk_hi} {head_hi}");
        assert!(head_lo.z < trunk_lo.z - 0.1, "{head_lo} {trunk_lo}");
        let right = bounds(&parts[part::arm(part::RIGHT)]).1.x;
        let left = bounds(&parts[part::arm(part::LEFT)]).0.x;
        assert!(right - left > 2.0 * (head_hi.x - head_lo.x));
        // Its fists hang to its ankles, which no brute's do.
        for side in [part::RIGHT, part::LEFT] {
            let fist = bounds(&parts[part::forearm(side)]).0.y;
            assert!((0.0..0.2).contains(&fist), "{fist}");
        }
    }

    #[test]
    fn its_fists_stay_out_of_the_floor_and_its_back_under_the_roof() {
        let parts = build_parts(Model::CaveTroll, false).unwrap();
        let mut poses: Vec<(String, anim::Pose)> = anim::POSE_NAMES
            .into_iter()
            .filter(|n| !["dying", "dead", "swell", "spell", "spell-up"].contains(n))
            .filter(|n| !n.starts_with("summons"))
            .filter(|n| !n.starts_with("lob"))
            .filter(|n| !["hook-up", "hook", "haul", "drag"].contains(n))
            .map(|n| (n.into(), anim::named(EnemyKind::CaveTroll, n).unwrap()))
            .collect();
        for (from, to) in [
            ("stand", "slam-up"),
            ("slam-up", "slam"),
            ("stand", "brace"),
        ] {
            let [from, to_pose] = [from, to].map(|n| anim::named(EnemyKind::CaveTroll, n).unwrap());
            poses.push((format!("half way to {to}"), from.mix(to_pose, 0.5)));
        }
        for (name, pose) in poses {
            let at = anim::part_transforms(&CAVE_TROLL, &pose);
            for (i, (mesh, at)) in parts.iter().zip(at).enumerate() {
                for v in &mesh.vertices {
                    let p = at.transform_point3(v.position.into());
                    // (A toe may dig in as a foot comes off the floor.)
                    let foot = i >= part::thigh(part::RIGHT);
                    let low = if foot { -0.09 } else { -0.03 };
                    assert!(p.y > low, "{name}, part {i}: {p}");
                    assert!(p.y < 1.6, "{name}, part {i}: {p}");
                }
            }
        }
    }
}
