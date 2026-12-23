//! The gaoler, what marks his elites, and the hook and chain he throws.
//!
//! The turnkey of the Cellars: a living man, thick in the arm and the gut,
//! a little over a man's height. A close hood with a limp point to it and a
//! mantle over the shoulders, an iron half-mask, a padded coat under a long
//! stained apron, his keys at one hip and loops of chain at the other. The
//! cleaver is built into his right fist, as the brute's club is. What hangs
//! from the left is not: the hook ([`Model::GaolerHook`]) and the chain
//! ([`Model::GaolerChain`]) are drawn by themselves, a run at a time, since
//! they leave his hand (see [`crate::hook`]). Everything wears a patch of his
//! painted skin ([`crate::textures::gaoler`]), and each limb is built in its
//! own frame (see [`hung`]), so that he is posed just as he was built.

use super::*;
use crate::textures::gaoler as skin;

/// The gaoler's skin, untinted: the picture carries the colour.
const SKIN: Mat = Mat::new(layer::SKIN_GAOLER, 1.0, 1.0, 1.0);
/// The inside of his skirts, in shadow.
const INSIDE: Mat = Mat::new(layer::SKIN_GAOLER, 0.4, 0.4, 0.4);
const L: u32 = layer::SKIN_GAOLER;
const ROUND: (f32, f32) = (-PI, PI);
/// How many sides a limb has.
const SIDES: usize = 7;

/// The gaoler standing square and heavy, his cleaver low before him.
pub(super) fn gaoler(art: &mut Art) {
    trunk(art);
    keys(art);
    loops(art);
    art.part(part::HEAD, head);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
    }
}

/// How far his legs are held out to the side, and his shins tipped forward,
/// as he stands (from `anim`'s standing pose).
const LEG_OUT: f32 = 0.13;
const SHIN: f32 = -0.08;

/// The gaoler's joints, as modelled: his standing pose.
pub(super) const GAOLER: Joints = Joints {
    neck: Vec3::new(0.0, 0.84, -0.01),
    waist: Vec3::new(0.0, 0.52, 0.0),
    arms: [
        [
            Vec3::new(0.2, 0.785, 0.005),
            Vec3::new(0.2557, 0.6048, -0.0177),
            Vec3::new(0.2968, 0.4719, -0.1397),
        ],
        [
            Vec3::new(-0.2, 0.785, 0.005),
            Vec3::new(-0.263, 0.6068, -0.014),
            Vec3::new(-0.3172, 0.4537, -0.1027),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.095, 0.47, 0.01),
            Vec3::new(0.1209, 0.272, -0.002),
            Vec3::new(0.1467, 0.0744, 0.014),
        ],
        [
            Vec3::new(-0.095, 0.47, 0.01),
            Vec3::new(-0.1209, 0.272, -0.002),
            Vec3::new(-0.1467, 0.0744, 0.014),
        ],
    ]),
};

/// Below the wrist, how far down the forearm's line the middle of a fist is.
const PALM: f32 = 0.05;

/// Where his left fist holds the chain, as he is modelled: it goes with
/// that forearm.
pub fn gaoler_grip() -> Vec3 {
    let [_, elbow, wrist] = GAOLER.arms[part::LEFT];
    wrist + (wrist - elbow).normalize() * PALM
}

/// Where the rest of the chain is made fast at his left hip, as he is
/// modelled: it goes with his trunk.
pub const GAOLER_HIP: Vec3 = Vec3::new(-0.205, 0.49, -0.09);

// ---------------------------------------------------------------------------
// The trunk.

/// The coat's body, the mantle over it, the skirt, the apron and the belt.
fn trunk(art: &mut Art) {
    // Narrow hips, a gut that starts under the ribs, sloping shoulders.
    let rings = [
        (Vec3::new(0.0, 0.44, 0.005), 0.16, 0.13),
        (Vec3::new(0.0, 0.52, 0.0), 0.188, 0.158),
        (Vec3::new(0.0, 0.6, -0.01), 0.2, 0.178),
        (Vec3::new(0.0, 0.68, -0.008), 0.2, 0.17),
        (Vec3::new(0.0, 0.76, 0.0), 0.205, 0.148),
        (Vec3::new(0.0, 0.82, 0.005), 0.165, 0.12),
        (Vec3::new(0.0, 0.87, 0.0), 0.08, 0.078),
    ];
    art.smooth(75.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::COAT, (0.44, 0.87), 0.0, (0.0, PI), |a| {
                hull(a, &rings, (0.0, PI), 6, 0.9, &[], SKIN);
            });
        });
    });

    // The mantle, cut in rough points at its edge.
    let mantle = [
        (Vec3::new(0.0, 0.725, 0.008), 0.252, 0.178),
        (Vec3::new(0.0, 0.795, 0.005), 0.236, 0.166),
        (Vec3::new(0.0, 0.855, 0.0), 0.142, 0.118),
        (Vec3::new(0.0, 0.905, -0.008), 0.092, 0.096),
    ];
    let hem = [0.02, -0.022, 0.012, -0.028, 0.008, -0.024, 0.0];
    art.smooth(70.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::MANTLE, (0.7, 0.905), 0.0, (0.0, PI), |a| {
                hull(a, &mantle, (0.0, PI), 6, 0.95, &hem, SKIN);
            });
        });
    });

    // The coat's skirt, to the middle of the thigh.
    let skirt = [
        (Vec3::new(0.0, 0.29, 0.005), 0.226, 0.192),
        (Vec3::new(0.0, 0.41, 0.0), 0.206, 0.174),
        (Vec3::new(0.0, 0.53, 0.0), 0.186, 0.156),
    ];
    let hem = [0.0, 0.012, 0.0, 0.022, 0.004, 0.018, 0.0];
    art.smooth(70.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::SKIRT, (0.29, 0.53), 0.0, (0.0, PI), |a| {
                hull(a, &skirt, (0.0, PI), 6, 1.0, &hem, SKIN);
                let back: Vec<f32> = hem.iter().rev().copied().collect();
                hull(a, &skirt[..2], (PI, 0.0), 6, 1.0, &back, INSIDE);
            });
        });
    });

    art.smooth(60.0, apron);

    // The belt round the lot, its buckle in front.
    let belt = [
        (Vec3::new(0.0, 0.5, -0.002), 0.211, 0.189),
        (Vec3::new(0.0, 0.552, -0.003), 0.213, 0.192),
    ];
    art.smooth(75.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::BELT, (0.5, 0.552), 0.0, (0.0, PI), |a| {
                hull(a, &belt, (0.0, PI), 6, 1.0, &[], SKIN);
            });
        });
    });
}

/// The apron: a narrow bib over the breast and the gut, then broad and
/// hanging clear of his legs to below the knee. Seen from behind too, below
/// the belt.
fn apron(art: &mut Art) {
    const ACROSS: usize = 4;
    // Height, how far to the side and to the front it stands, how far round
    // it goes, bottom to top.
    let rows = [
        (0.2, 0.232, 0.222, 0.95),
        (0.3, 0.228, 0.212, 1.02),
        (0.42, 0.218, 0.196, 1.08),
        (0.53, 0.206, 0.184, 1.05),
        (0.61, 0.209, 0.194, 0.78),
        (0.69, 0.21, 0.186, 0.6),
        (0.772, 0.21, 0.162, 0.5),
    ];
    let hem = [0.02, 0.0, 0.012, -0.004, 0.018];
    let grid: Vec<Vec<Vec3>> = rows
        .iter()
        .enumerate()
        .map(|(i, &(y, rx, rz, arc))| {
            (0..=ACROSS)
                .map(|k| {
                    let a = arc * (2.0 * k as f32 / ACROSS as f32 - 1.0);
                    let lift = if i == 0 { hem[k] } else { 0.0 };
                    ring_point(Vec3::new(0.0, y + lift, -0.006), rx, rz, a, 1.0)
                })
                .collect()
        })
        .collect();
    let [half, top, bottom] = skin::APRON_SPAN;
    art.projected(
        L,
        skin::APRON,
        Vec3::new(half, top, 0.0),
        Vec3::new(-2.0 * half, 0.0, 0.0),
        Vec3::new(0.0, bottom - top, 0.0),
        |a| {
            for (i, pair) in grid.windows(2).enumerate() {
                let (lo, hi) = (&pair[0], &pair[1]);
                for k in 0..ACROSS {
                    a.quad([lo[k + 1], lo[k], hi[k], hi[k + 1]], SKIN);
                    if i < 2 {
                        a.quad([hi[k + 1], hi[k], lo[k], lo[k + 1]], INSIDE);
                    }
                }
            }
        },
    );
}

/// His keys, on a ring at the front of his right hip: his one accent.
fn keys(art: &mut Art) {
    const ROUND_HIM: f32 = 0.68;
    let out = Vec3::new(ROUND_HIM.sin(), 0.0, -ROUND_HIM.cos());
    let at = Vec3::new(out.x * 0.236, 0.462, out.z * 0.218);
    let set = Affine3A::from_rotation_translation(Quat::from_rotation_y(-ROUND_HIM), at);
    const RING: f32 = 0.036;
    art.transformed(set, |a| {
        fill(a, L, skin::BRASS, Vec3::new(0.0, -0.04, 0.0), 0.16, |a| {
            a.transformed(
                Affine3A::from_rotation_x(std::f32::consts::FRAC_PI_2),
                |a| {
                    a.hoop(Vec3::ZERO, Vec2::splat(RING), 0.0055, 7, 3, SKIN);
                },
            );
            for (swing, length, z) in [
                (-0.42f32, 0.082, -0.006),
                (0.05, 0.1, -0.012),
                (0.46, 0.076, -0.002),
            ] {
                let down = Vec3::new(swing.sin(), -swing.cos(), 0.0);
                let across = Vec3::new(-down.y, down.x, 0.0);
                let top = down * (RING - 0.004) + Vec3::Z * z;
                let turn =
                    Affine3A::from_mat3_translation(Mat3::from_cols(across, -down, Vec3::Z), top);
                a.transformed(turn, |a| {
                    // The bow it is turned by, the stem, and the bit.
                    a.taper(
                        Affine3A::IDENTITY,
                        -0.026,
                        Vec2::new(0.007, 0.004),
                        0.0,
                        Vec2::new(0.016, 0.004),
                        SKIN,
                    );
                    a.tube(
                        Vec3::new(0.0, -length, 0.0),
                        Vec3::new(0.0, -0.024, 0.0),
                        0.0055,
                        0.0055,
                        3,
                        SKIN,
                    );
                    a.cuboid(
                        Vec3::new(0.012, -length + 0.013, 0.0),
                        Vec3::new(0.013, 0.011, 0.0035),
                        SKIN,
                    );
                });
            }
        });
    });
}

/// The rest of his chain, hung from the belt over his left hip in loops.
fn loops(art: &mut Art) {
    const STEPS: usize = 7;
    for (z, wide, deep, out) in [
        (-0.045f32, 0.05f32, 0.2f32, 0.012f32),
        (0.02, 0.058, 0.155, 0.0),
    ] {
        let path: Vec<Vec3> = (0..=STEPS)
            .map(|i| {
                let (s, c) = (PI * i as f32 / STEPS as f32).sin_cos();
                Vec3::new(-0.212 - out - 0.022 * s, 0.515 - deep * s, z - wide * c)
            })
            .collect();
        let swept: Vec<(Vec3, f32, f32)> = path.iter().map(|&p| (p, 0.0125, 0.0125)).collect();
        art.smooth(80.0, |a| {
            along_path(a, L, skin::CHAIN, &path, Vec3::NEG_X, |a| {
                a.sweep(&swept, 3, 0.0, Vec3::NEG_X, false, SKIN);
            });
        });
    }
}

// ---------------------------------------------------------------------------
// The head.

/// The hood with its limp point, and the half-mask strapped over it.
fn head(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, 0.835, -0.01), 0.064, 0.068),
        (Vec3::new(0.0, 0.875, -0.024), 0.078, 0.086),
        (Vec3::new(0.0, 0.915, -0.03), 0.085, 0.096),
        (Vec3::new(0.0, 0.936, -0.03), 0.085, 0.096),
        (Vec3::new(0.0, 0.97, -0.03), 0.084, 0.1),
        (Vec3::new(0.0, 1.005, -0.018), 0.07, 0.084),
        (Vec3::new(0.0, 1.03, -0.002), 0.042, 0.052),
    ];
    let [foot, crown] = skin::HOOD_SPAN;
    art.smooth(70.0, |a| {
        a.wrapped(
            L,
            skin::HOOD,
            Vec3::new(0.0, foot, -0.022),
            Vec3::new(0.0, crown, -0.022),
            Vec3::NEG_Z,
            TAU,
            |a| {
                hull(a, &rings, ROUND, 10, 0.95, &[], SKIN);
                lid(
                    a,
                    rings[6],
                    ROUND,
                    10,
                    0.95,
                    Vec3::new(0.0, 1.042, 0.012),
                    true,
                    SKIN,
                );
            },
        );
    });
    // The point, flopped over behind and to one side.
    let point = [
        (Vec3::new(0.0, 1.022, 0.0), 0.036, 0.032),
        (Vec3::new(0.008, 1.034, 0.052), 0.029, 0.024),
        (Vec3::new(0.024, 1.004, 0.1), 0.021, 0.017),
        (Vec3::new(0.034, 0.945, 0.12), 0.0, 0.0),
    ];
    let line = point.map(|p| p.0);
    art.smooth(80.0, |a| {
        along_path(a, L, skin::POINT, &line, Vec3::X, |a| {
            a.sweep(&point, 5, 0.0, Vec3::X, false, SKIN);
        });
    });
    // The mask: a plate with a ridge down it for the nose, over nose, mouth
    // and chin.
    const SEGMENTS: usize = 3;
    const ARC: f32 = 1.15;
    let plate = [
        (Vec3::new(0.0, 0.852, -0.024), 0.076, 0.088, 0.004),
        (Vec3::new(0.0, 0.89, -0.028), 0.09, 0.103, 0.012),
        (Vec3::new(0.0, 0.937, -0.03), 0.093, 0.105, 0.017),
    ];
    let grid: Vec<Vec<Vec3>> = plate
        .iter()
        .enumerate()
        .map(|(i, &(c, rx, rz, ridge))| {
            (0..=SEGMENTS)
                .map(|k| {
                    let a = ARC * k as f32 / SEGMENTS as f32;
                    // Cut away under the eyes, and up at the jaw.
                    let trim = [0.02, 0.0, -0.012][i] * (a / ARC).powi(2);
                    let keel = if k == 0 { ridge } else { 0.0 };
                    ring_point(c, rx, rz, a, 0.95) + Vec3::new(0.0, trim, -keel)
                })
                .collect()
        })
        .collect();
    art.smooth(32.0, |a| {
        a.wrapped(
            L,
            skin::MASK,
            Vec3::new(0.0, 0.852, -0.028),
            Vec3::new(0.0, 0.937, -0.028),
            Vec3::NEG_Z,
            2.0 * ARC + 0.1,
            |a| {
                a.mirrored(|a| {
                    for pair in grid.windows(2) {
                        for k in 0..SEGMENTS {
                            a.quad(
                                [pair[0][k + 1], pair[0][k], pair[1][k], pair[1][k + 1]],
                                SKIN,
                            );
                        }
                    }
                });
            },
        );
    });
}

// ---------------------------------------------------------------------------
// The limbs.

/// A length of limb in its own frame: `rings` listed foot to top, wearing
/// `rect` from `y0` to `y1`, closed above at `apex`.
fn length(
    art: &mut Art,
    rect: Rect,
    (y0, y1): (f32, f32),
    sx: f32,
    rings: &[(Vec3, f32, f32)],
    apex: f32,
) {
    let last = rings[rings.len() - 1];
    art.smooth(75.0, |a| {
        a.wrapped(
            L,
            rect,
            Vec3::new(0.0, y0, 0.0),
            Vec3::new(0.0, y1, 0.0),
            Vec3::NEG_Z,
            sx * TAU,
            |a| {
                hull(a, rings, ROUND, SIDES, 1.0, &[], SKIN);
                lid(
                    a,
                    last,
                    ROUND,
                    SIDES,
                    1.0,
                    Vec3::new(0.0, apex, 0.0),
                    true,
                    SKIN,
                );
            },
        );
    });
}

/// An arm: a thick padded sleeve, rolled at the elbow; a bare forearm in a
/// bracer; a fist; and in the right one, the cleaver.
fn arm(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [shoulder, elbow, wrist] = GAOLER.arms[side];
    let ring = |y: f32, rx: f32, rz: f32| (Vec3::new(0.0, y, 0.0), rx, rz);
    art.part(part::arm(side), |a| {
        hung(a, shoulder, elbow - shoulder, |a| {
            let rings = [
                ring(-0.205, 0.05, 0.053),
                ring(-0.12, 0.066, 0.07),
                ring(-0.03, 0.074, 0.076),
                ring(0.03, 0.058, 0.06),
            ];
            length(a, skin::SLEEVE, (-0.205, 0.05), sx, &rings, 0.05);
        });
    });
    art.part(part::forearm(side), |a| {
        hung(a, elbow, wrist - elbow, |a| {
            let l = wrist.distance(elbow);
            let rings = [
                ring(-l - 0.008, 0.036, 0.04),
                ring(-l + 0.035, 0.043, 0.047),
                ring(-0.075, 0.055, 0.058),
                ring(-0.02, 0.063, 0.065),
                ring(0.028, 0.048, 0.05),
            ];
            length(a, skin::FOREARM, (-l - 0.008, 0.045), sx, &rings, 0.045);
            fist(a, sx, -l);
            if side == part::RIGHT {
                cleaver(a, -l - PALM);
            }
        });
    });
}

/// A clenched fist below the wrist at height `y` in the forearm's frame.
fn fist(art: &mut Art, sx: f32, y: f32) {
    let ring = |down: f32, rx: f32, rz: f32| (Vec3::new(0.0, y - down, -0.005), rx, rz);
    let rings = [
        ring(0.098, 0.026, 0.034),
        ring(0.08, 0.037, 0.048),
        ring(0.036, 0.039, 0.05),
        ring(0.002, 0.033, 0.041),
    ];
    art.smooth(70.0, |a| {
        a.wrapped(
            L,
            skin::FIST,
            Vec3::new(0.0, y - 0.1, 0.0),
            Vec3::new(0.0, y, 0.0),
            Vec3::NEG_Z,
            sx * TAU,
            |a| {
                hull(a, &rings, ROUND, 6, 0.75, &[], SKIN);
                let palm = Vec3::new(0.0, y - 0.102, -0.005);
                lid(a, rings[0], ROUND, 6, 0.75, palm, false, SKIN);
                // The thumb, folded over the front of the fingers.
                a.limb(
                    Vec3::new(-sx * 0.024, y - 0.022, -0.036),
                    Vec3::new(-sx * 0.008, y - 0.062, -0.054),
                    0.015,
                    0.011,
                    4,
                    SKIN,
                );
            },
        );
    });
}

/// How far the cleaver is cocked down from square to the forearm, so that
/// it lies level before him as he stands and strikes edge first at the end
/// of his cut.
const COCKED: f32 = 0.56;

/// The cleaver in the right fist, in the forearm's frame, its grip at
/// height `y`: a wooden handle and a great square blade, its edge away from
/// the arm.
fn cleaver(art: &mut Art, y: f32) {
    let (s, c) = COCKED.sin_cos();
    let along = Vec3::new(0.0, -s, -c);
    let edge = Vec3::new(0.0, -c, s);
    let set = Affine3A::from_mat3_translation(
        Mat3::from_cols(along.cross(edge), along, edge),
        Vec3::new(0.0, y, -0.004),
    );
    art.transformed(set, |a| {
        a.smooth(70.0, |a| {
            let (butt, neck) = (Vec3::new(0.0, -0.085, 0.0), Vec3::new(0.0, 0.075, 0.0));
            a.wrapped(L, skin::HAFT, butt, neck, Vec3::NEG_X, TAU, |a| {
                a.lathe(
                    super::along(butt, neck, 1.0, 1.25),
                    &[(0.0, 0.013), (0.08, 0.017), (0.2, 0.013), (1.0, 0.0125)],
                    5,
                    0.0,
                    SKIN,
                );
            });
        });
        const BACK: f32 = -0.03;
        const EDGE: f32 = 0.108;
        const FROM: f32 = 0.066;
        const TO: f32 = 0.31;
        a.projected(
            L,
            skin::CLEAVER,
            Vec3::new(0.0, FROM, BACK),
            Vec3::new(0.0, TO - FROM, 0.0),
            Vec3::new(0.0, 0.0, EDGE - BACK),
            |a| {
                let bevel = BACK + 0.74 * (EDGE - BACK);
                a.plate(
                    Affine3A::IDENTITY,
                    &[
                        [
                            (BACK + 0.006, TO - 0.006, 0.0065),
                            (bevel, TO, 0.005),
                            (EDGE - 0.004, TO - 0.008, 0.0),
                        ],
                        [
                            (BACK, FROM + 0.02, 0.008),
                            (bevel, FROM + 0.004, 0.006),
                            (EDGE - 0.012, FROM + 0.012, 0.0),
                        ],
                        [
                            (BACK + 0.012, FROM, 0.008),
                            (0.01, FROM - 0.006, 0.007),
                            (0.014, FROM - 0.004, 0.006),
                        ],
                    ],
                    &[SKIN, SKIN],
                    false,
                );
            },
        );
    });
}

/// A leg: baggy breeches into a heavy boot.
fn leg(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [hip, knee, ankle] = GAOLER.legs.expect("the gaoler has legs")[side];
    let ring = |y: f32, z: f32, rx: f32, rz: f32| (Vec3::new(0.0, y, z), rx, rz);
    art.part(part::thigh(side), |a| {
        hung(a, hip, knee - hip, |a| {
            let rings = [
                ring(-0.215, 0.0, 0.056, 0.06),
                ring(-0.11, -0.004, 0.073, 0.078),
                ring(-0.02, 0.0, 0.08, 0.083),
                ring(0.035, 0.005, 0.066, 0.07),
            ];
            length(a, skin::THIGH, (-0.215, 0.055), sx, &rings, 0.055);
        });
    });
    art.part(part::shin(side), |a| {
        hung(a, knee, ankle - knee, |a| {
            let l = ankle.distance(knee);
            let rings = [
                ring(-l - 0.005, 0.004, 0.048, 0.052),
                ring(-0.12, 0.01, 0.058, 0.066),
                ring(-0.036, 0.006, 0.063, 0.069),
                ring(-0.032, 0.004, 0.073, 0.077),
                ring(0.022, 0.0, 0.069, 0.072),
            ];
            length(a, skin::BOOT, (-l - 0.005, 0.04), sx, &rings, 0.04);
            // The foot, built level as he stands, so its sole lies flat.
            let ankle_at = Vec3::new(0.0, -l, 0.0);
            let level = stance(side, LEG_OUT, SHIN).inverse();
            let set = Affine3A::from_translation(ankle_at)
                * Affine3A::from_quat(level)
                * Affine3A::from_translation(-ankle_at);
            a.transformed(set, |a| foot(a, sx, -l - ankle.y));
        });
    });
}

/// A broad foot whose sole is at height `ground` in the shin's frame.
fn foot(art: &mut Art, sx: f32, ground: f32) {
    let at = |up: f32, z: f32| Vec3::new(0.0, ground + up, z);
    let path = [
        (at(0.031, 0.056), 0.041, 0.034),
        (at(0.043, 0.0), 0.053, 0.048),
        (at(0.028, -0.07), 0.055, 0.031),
        (at(0.02, -0.132), 0.043, 0.021),
    ];
    art.smooth(70.0, |a| {
        a.wrapped(
            L,
            skin::FOOT,
            path[0].0,
            path[3].0 - Vec3::Z * 0.02,
            Vec3::Y,
            sx * TAU,
            |a| a.sweep(&path, 6, PI / 6.0, Vec3::Y, true, SKIN),
        );
    });
}

// ---------------------------------------------------------------------------
// The elite's marks.

/// What marks an elite gaoler: a cage. The iron one he has locked on over
/// his own hood, a hoop at the brow and four bars bowed up to a brass spike
/// over the crown, and iron spikes standing off his shoulders.
pub(super) fn gaoler_elite_gear(art: &mut Art) {
    for (x, lean) in [(0.17, 0.35), (-0.15, -0.3), (-0.2, -0.75)] {
        let base = Vec3::new(x, 0.8 - 0.18 * (f32::abs(x) - 0.15), 0.02);
        let tip = base + Vec3::new(lean, 1.0, 0.15).normalize() * 0.115;
        fill(art, L, skin::IRON, base, 0.2, |a| {
            a.cone(base, tip, 0.019, 4, SKIN);
        });
    }
    art.part(part::HEAD, cage);
}

/// The cage round an elite's head.
fn cage(art: &mut Art) {
    let middle = Vec3::new(0.0, 0.982, -0.024);
    fill(art, L, skin::IRON, middle, 0.3, |a| {
        a.smooth(60.0, |a| {
            a.hoop(middle, Vec2::new(0.115, 0.128), 0.0085, 8, 3, SKIN);
            for turn in [0.7f32, -0.7, 2.45, -2.45] {
                let (s, c) = turn.sin_cos();
                let at = |r: f32, y: f32| Vec3::new(r * s, y, -0.024 - 1.1 * r * c);
                let bar = [
                    (at(0.103, 0.86), 0.007, 0.007),
                    (at(0.118, 0.955), 0.008, 0.008),
                    (at(0.092, 1.055), 0.0075, 0.0075),
                    (at(0.004, 1.106), 0.007, 0.007),
                ];
                a.sweep(&bar, 3, 0.0, Vec3::new(c, 0.0, s), false, SKIN);
            }
        });
    });
    let (foot, tip) = (Vec3::new(0.0, 1.094, -0.024), Vec3::new(0.0, 1.19, -0.024));
    fill(art, L, skin::BRASS, foot, 0.2, |a| {
        a.cone(foot, tip, 0.019, 4, SKIN);
    });
}

// ---------------------------------------------------------------------------
// What he throws.

/// The hook, hung by its eye: where the chain is made fast to it, in its
/// own model space.
pub const HOOK_EYE: Vec3 = Vec3::new(0.0, 0.182, 0.0);

/// A butcher's hook as thick as a thumb, hanging: its eye uppermost, a
/// straight shank, and a deep bend round to a point in front (-Z).
pub(super) fn gaoler_hook(art: &mut Art) {
    let path = [
        (0.172f32, 0.0f32, 0.0095f32),
        (0.13, 0.0, 0.0115),
        (0.068, 0.002, 0.0125),
        (0.029, -0.013, 0.0135),
        (0.0135, -0.05, 0.0135),
        (0.03, -0.088, 0.0115),
        (0.068, -0.101, 0.0075),
        (0.102, -0.093, 0.0),
    ]
    .map(|(y, z, r)| (Vec3::new(0.0, y, z), r, r));
    let line = path.map(|p| p.0);
    art.smooth(75.0, |a| {
        along_path(a, L, skin::HOOK, &line, Vec3::X, |a| {
            a.sweep(&path, 6, 0.0, Vec3::X, true, SKIN);
        });
    });
    fill(art, L, skin::IRON, HOOK_EYE, 0.08, |a| {
        a.smooth(75.0, |a| {
            let turn = Affine3A::from_rotation_translation(
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                HOOK_EYE,
            );
            a.transformed(turn, |a| {
                a.hoop(Vec3::ZERO, Vec2::new(0.017, 0.015), 0.006, 7, 4, SKIN);
            });
        });
    });
}

/// How long one run of the chain is, as modelled: a chain is as many of
/// them end to end as it takes, each stretched a little to fit.
pub const CHAIN_RUN: f32 = 0.16;
/// How many links a run has: an even number, so that the runs go on from
/// one another.
const RUN_LINKS: usize = 4;

/// One run of the chain, from the origin up +Y: links face on and edge on
/// by turns.
pub(super) fn gaoler_chain(art: &mut Art) {
    let pitch = CHAIN_RUN / RUN_LINKS as f32;
    for i in 0..RUN_LINKS {
        let middle = Vec3::Y * (pitch * (i as f32 + 0.5));
        // Stood on end, and every other one turned a quarter about it.
        let turn = Quat::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_2)
            * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        fill(art, L, skin::IRON, middle, 0.06, |a| {
            a.smooth(80.0, |a| {
                a.transformed(Affine3A::from_rotation_translation(turn, middle), |a| {
                    let half = 0.5 * pitch;
                    a.hoop(Vec3::ZERO, Vec2::new(0.0105, half), 0.0045, 6, 3, SKIN);
                });
            });
        });
    }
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

    /// The body cut into parts, whether or not any enemy wears it yet.
    fn parts(elite: bool) -> [MeshData; part::COUNT] {
        GAOLER_RIG.parts(elite)
    }

    #[test]
    fn he_wears_his_painted_skin_and_counts_his_triangles() {
        for (mesh, most) in [
            (build(Model::Gaoler), 1600),
            (build(Model::GaolerHook), 160),
            (build(Model::GaolerChain), 160),
        ] {
            assert!(mesh.vertices.iter().all(|v| v.layer == layer::SKIN_GAOLER));
            let n = mesh.indices.len() / 3;
            assert!((60..=most).contains(&n), "{n}");
        }
        // A whole chain across a room, with his body, is still less than
        // two of him.
        let runs = (6.0 / CHAIN_RUN).ceil() as usize;
        assert!(runs * build(Model::GaolerChain).indices.len() / 3 < 6000);
    }

    #[test]
    fn he_is_a_heavy_man_and_a_little_over_a_man_s_height() {
        let whole = span(&build(Model::Gaoler));
        assert!((1.0..1.1).contains(&whole.1.y), "{}", whole.1.y);
        assert!(whole.0.y > -1e-3 && whole.0.y < 0.01, "{}", whole.0.y);
        let (lo, hi) = span(&parts(false)[part::TORSO]);
        // As broad as the fight takes him to be, and no broader.
        assert!(hi.x > 0.22 && hi.x < 0.3 && -lo.z < 0.3, "{lo} {hi}");
        // The apron hangs to below his knees.
        let knee = GAOLER.legs.unwrap()[0][1].y;
        assert!(lo.y < knee - 0.05);
    }

    #[test]
    fn his_soles_lie_flat_on_the_floor() {
        let parts = parts(false);
        for side in [part::RIGHT, part::LEFT] {
            let on_floor = parts[part::shin(side)]
                .vertices
                .iter()
                .filter(|v| v.position[1] < 0.012)
                .count();
            assert!(on_floor >= 6, "{on_floor}");
        }
    }

    #[test]
    fn the_cleaver_goes_with_his_right_hand_and_the_left_is_empty() {
        let parts = parts(false);
        let reach = |side: usize| {
            let wrist = GAOLER.arms[side][2];
            let (lo, hi) = span(&parts[part::forearm(side)]);
            (lo - wrist).abs().max((hi - wrist).abs()).max_element()
        };
        assert!(reach(part::RIGHT) > 0.25, "{}", reach(part::RIGHT));
        assert!(reach(part::LEFT) < 0.22, "{}", reach(part::LEFT));
        // What he holds in the left passes through that fist.
        let grip = gaoler_grip();
        let (lo, hi) = span(&parts[part::forearm(part::LEFT)]);
        assert!(grip.cmpgt(lo).all() && grip.cmplt(hi).all());
    }

    #[test]
    fn an_elite_wears_a_cage_over_his_hood() {
        let (plain, elite) = (parts(false), parts(true));
        let (_, crown) = span(&plain[part::HEAD]);
        let (_, spike) = span(&elite[part::HEAD]);
        assert!(spike.y > crown.y + 0.08 && spike.x > crown.x + 0.02);
        let more: usize = (0..part::COUNT)
            .map(|p| (elite[p].indices.len() - plain[p].indices.len()) / 3)
            .sum();
        assert!((20..=160).contains(&more), "{more}");
    }

    #[test]
    fn the_hook_hangs_by_its_eye_and_a_run_of_chain_ends_where_it_says() {
        let (lo, hi) = span(&build(Model::GaolerHook));
        assert!(HOOK_EYE.y < hi.y && HOOK_EYE.y > hi.y - 0.05);
        // Its bend is out in front, deep enough to take hold of a man.
        assert!(lo.z < -0.09 && lo.y.abs() < 0.01, "{lo}");
        let (lo, hi) = span(&build(Model::GaolerChain));
        assert!((lo.y..0.01).contains(&0.0) && lo.y > -0.01);
        assert!((hi.y - CHAIN_RUN).abs() < 0.01);
        assert!(hi.x < 0.02 && hi.z < 0.02);
    }
}
