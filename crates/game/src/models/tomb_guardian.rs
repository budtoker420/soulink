//! The tomb guardian: the Crypt's sub-boss.
//!
//! Built with the brute's tools (see `brute.rs`): the big shapes modelled
//! and rounded off, the carving, the cracks and the dust painted on its
//! skin (`textures::tomb_guardian`).

use super::bone_abbot::pleated;
use super::brute::{fill, half_wrapped, hull, hung, lid, side_sign, stance};
use super::*;
use crate::textures::tomb_guardian as skin;

/// The guardian's skin, untinted: the picture carries the colour.
const SKIN: Mat = Mat::new(layer::SKIN_TOMB_GUARDIAN, 1.0, 1.0, 1.0);
const L: u32 = layer::SKIN_TOMB_GUARDIAN;
/// The whole way round.
const ROUND: (f32, f32) = (-PI, PI);

/// The knight carved on a tomb's lid, got up off it: a great effigy in
/// pale stone plate, a flat-topped helm with a cross cut in it, a carved
/// skirt, a broken piece of the lid still fast to its back, and a stone
/// maul in both hands, its head hung low before its feet.
pub(super) fn tomb_guardian(art: &mut Art) {
    trunk(art);
    slab(art);
    head(art);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
    }
}

/// The breastplate, the belt and the skirt under it, and the pauldrons.
fn trunk(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, 0.66, 0.01), 0.188, 0.155),
        (Vec3::new(0.0, 0.76, 0.005), 0.192, 0.158),
        (Vec3::new(0.0, 0.86, -0.005), 0.215, 0.178),
        (Vec3::new(0.0, 0.94, 0.0), 0.232, 0.184),
        (Vec3::new(0.0, 1.01, 0.005), 0.222, 0.165),
        (Vec3::new(0.0, 1.055, 0.005), 0.145, 0.12),
        (Vec3::new(0.0, 1.09, 0.0), 0.095, 0.09),
    ];
    art.smooth(55.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::CUIRASS, (0.66, 1.09), 0.0, (0.0, PI), |a| {
                hull(a, &rings, (0.0, PI), 6, 0.85, &[], SKIN);
            })
        })
    });
    // The skirt of its surcoat, carved in deep folds and broken along the
    // hem; hollow, and dark inside.
    let skirt = [
        (Vec3::new(0.0, 0.41, 0.01), 0.248, 0.218),
        (Vec3::new(0.0, 0.54, 0.01), 0.222, 0.192),
        (Vec3::new(0.0, 0.69, 0.01), 0.194, 0.163),
    ];
    let depth = [0.085, 0.05, 0.0];
    let hem = [0.0, 0.0, 0.03, 0.0, 0.0, 0.055, 0.045, 0.0, 0.015, 0.0];
    art.smooth(35.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::SKIRT, (0.41, 0.69), 0.01, (0.0, PI), |a| {
                pleated(a, &skirt, &depth, &hem, false, SKIN);
            });
        });
        fill(a, L, skin::DARK, Vec3::new(0.0, 0.5, 0.0), 0.5, |a| {
            a.mirrored(|a| pleated(a, &skirt[..2], &depth, &hem, true, SKIN));
        });
    });
    let belt = [
        (Vec3::new(0.0, 0.665, 0.008), 0.205, 0.175),
        (Vec3::new(0.0, 0.725, 0.006), 0.207, 0.175),
    ];
    art.smooth(45.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::BELT, (0.665, 0.725), 0.0, (0.0, PI), |a| {
                hull(a, &belt, (0.0, PI), 6, 0.85, &[], SKIN);
            })
        })
    });
    // Pauldrons: a round dome over two lames, the left one split across
    // and its lower lame lost.
    pauldron(art, 1.0, 2);
    pauldron(art, -1.0, 1);
}

/// The pauldron on the side of `sx`, over so many `lames`.
fn pauldron(art: &mut Art, sx: f32, lames: usize) {
    let build = |a: &mut Art| {
        let base = Vec3::new(0.262, 0.985, 0.0);
        let top = base + Vec3::new(0.5, 0.87, 0.0).normalize() * 0.135;
        a.smooth(45.0, |a| {
            a.wrapped(L, skin::PAULDRON, base, top, Vec3::NEG_Z, TAU, |a| {
                a.lathe(
                    along(base, top, 1.0, 1.1),
                    &[(0.0, 0.145), (0.3, 0.145), (0.75, 0.095), (1.0, 0.0)],
                    8,
                    PI / 8.0,
                    SKIN,
                );
            })
        });
        for i in 0..lames {
            let (y, grow) = (0.955 - 0.06 * i as f32, 0.012 * i as f32);
            let lame = [
                (Vec3::new(0.285, y - 0.085, 0.0), 0.135 + grow, 0.15 + grow),
                (Vec3::new(0.27, y, 0.0), 0.122 + grow, 0.137 + grow),
            ];
            let arc = (0.3, PI - 0.3);
            a.smooth(40.0, |a| {
                a.wrapped(
                    L,
                    skin::LAME,
                    lame[0].0,
                    lame[1].0,
                    Vec3::X,
                    arc.1 - arc.0,
                    |a| hull(a, &lame, arc, 4, 1.0, &[], SKIN),
                );
            });
            fill(a, L, skin::DARK, lame[0].0, 0.4, |a| {
                hull(a, &lame, (arc.1, arc.0), 4, 1.0, &[], SKIN);
            });
        }
    };
    if sx > 0.0 {
        build(art);
    } else {
        flipped(art, build);
    }
}

/// Runs `f` and turns what it built over to the model's left side.
fn flipped(art: &mut Art, f: impl FnOnce(&mut Art)) {
    let (v0, i0) = (art.mesh.vertices.len(), art.mesh.indices.len());
    f(art);
    for v in &mut art.mesh.vertices[v0..] {
        v.position[0] = -v.position[0];
        v.normal[0] = -v.normal[0];
    }
    for t in art.mesh.indices[i0..].as_chunks_mut::<3>().0 {
        t.swap(1, 2);
    }
}

/// The piece of the tomb's lid it was carved from, still fast to its
/// back: a thick slab broken off jagged, standing up over both shoulders.
fn slab(art: &mut Art) {
    // Round from the bottom, anticlockwise as drawn with +X to the right.
    const EDGE: [(f32, f32); 13] = [
        (0.02, 0.57),
        (0.2, 0.6),
        (0.29, 0.72),
        (0.31, 0.95),
        (0.35, 1.12),
        (0.29, 1.27),
        (0.2, 1.215),
        (0.1, 1.25),
        (-0.09, 1.2),
        (-0.18, 1.225),
        (-0.24, 1.09),
        (-0.33, 1.02),
        (-0.29, 0.74),
    ];
    const FRONT: f32 = 0.158;
    const BACK: f32 = 0.222;
    let at = |i: usize, z: f32| {
        let (x, y) = EDGE[i % EDGE.len()];
        // The faces do not break along quite the same line.
        let bite = if z == BACK { 0.955 } else { 1.0 };
        Vec3::new(x * bite, 0.9 + (y - 0.9) * bite, z)
    };
    // Laid over it as it is seen from behind.
    let (left, right) = (Vec3::new(-0.36, 1.28, 0.0), Vec3::new(0.72, 0.0, 0.0));
    art.projected(L, skin::SLAB, left, right, Vec3::Y * -0.72, |a| {
        let (front, back) = (Vec3::new(0.0, 0.9, FRONT), Vec3::new(0.0, 0.9, BACK));
        for i in 0..EDGE.len() {
            a.tri(back, at(i, BACK), at(i + 1, BACK), SKIN);
            a.tri(front, at(i + 1, FRONT), at(i, FRONT), SKIN);
        }
    });
    fill(art, L, skin::STONE, Vec3::new(0.0, 0.9, 0.2), 0.75, |a| {
        for i in 0..EDGE.len() {
            a.quad(
                [at(i, BACK), at(i, FRONT), at(i + 1, FRONT), at(i + 1, BACK)],
                SKIN,
            );
        }
    });
}

/// The head: a flat-topped great helm, a cross cut in its face, and a
/// cold light a long way back in the slit.
fn head(art: &mut Art) {
    let glow = Mat::new(layer::PLAIN, 0.4, 0.8, 1.3);
    art.part(part::HEAD, |a| {
        let rings = [
            (Vec3::new(0.0, 1.05, -0.02), 0.088, 0.098),
            (Vec3::new(0.0, 1.1, -0.022), 0.107, 0.121),
            (Vec3::new(0.0, 1.21, -0.018), 0.111, 0.125),
            (Vec3::new(0.0, 1.29, -0.01), 0.105, 0.115),
            (Vec3::new(0.0, 1.318, -0.006), 0.092, 0.1),
        ];
        a.smooth(35.0, |a| {
            a.wrapped(
                L,
                skin::HELM,
                Vec3::new(0.0, 1.05, -0.015),
                Vec3::new(0.0, 1.318, -0.015),
                Vec3::NEG_Z,
                TAU,
                |a| hull(a, &rings, ROUND, 12, 0.95, &[], SKIN),
            );
        });
        fill(a, L, skin::STONE, Vec3::new(0.0, 1.32, 0.0), 0.4, |a| {
            lid(
                a,
                rings[4],
                ROUND,
                12,
                0.95,
                Vec3::new(0.0, 1.33, -0.004),
                true,
                SKIN,
            );
            // The chin of the neck hole, shut.
            lid(
                a,
                rings[0],
                ROUND,
                12,
                0.95,
                Vec3::new(0.0, 1.04, -0.02),
                false,
                SKIN,
            );
            // The ridge down the front of the helm, standing proud of the
            // slit either side.
            a.beam(
                Vec3::new(0.0, 1.075, -0.133),
                Vec3::new(0.0, 1.295, -0.127),
                Vec2::new(0.009, 0.013),
                Vec2::new(0.011, 0.013),
                SKIN,
            );
        });
        a.mirrored(|a| {
            front_poly(
                a,
                -0.1395,
                &[
                    (0.024, 1.2085),
                    (0.042, 1.2095),
                    (0.041, 1.216),
                    (0.025, 1.216),
                ],
                glow,
            );
        });
    });
}

/// An arm in carved plate over carved mail, the gauntlet closed on the
/// maul's haft; and in the right hand, the maul.
fn arm(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [shoulder, elbow, wrist] = TOMB_GUARDIAN.arms[side];
    art.part(part::arm(side), |a| {
        hung(a, shoulder, elbow - shoulder, |a| {
            let rings = [
                (Vec3::new(0.0, -0.25, 0.0), 0.062, 0.064),
                (Vec3::new(0.0, -0.13, 0.0), 0.073, 0.077),
                (Vec3::new(sx * 0.004, -0.03, 0.0), 0.08, 0.078),
                (Vec3::new(0.0, 0.04, 0.0), 0.062, 0.062),
            ];
            a.smooth(60.0, |a| {
                a.wrapped(
                    L,
                    skin::ARM,
                    Vec3::new(0.0, -0.25, 0.0),
                    Vec3::new(0.0, 0.05, 0.0),
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| {
                        hull(a, &rings, ROUND, 8, 1.0, &[], SKIN);
                        let top = Vec3::new(0.0, 0.065, 0.0);
                        lid(a, rings[3], ROUND, 8, 1.0, top, true, SKIN);
                        let foot = Vec3::new(0.0, -0.265, 0.0);
                        lid(a, rings[0], ROUND, 8, 1.0, foot, false, SKIN);
                    },
                )
            });
        });
    });
    art.part(part::forearm(side), |a| {
        hung(a, elbow, wrist - elbow, |a| {
            let l = wrist.distance(elbow);
            let rings = [
                (Vec3::new(0.0, -l - 0.005, 0.0), 0.049, 0.052),
                (Vec3::new(0.0, -0.12, 0.0), 0.062, 0.066),
                (Vec3::new(0.0, -0.01, 0.0), 0.069, 0.07),
                (Vec3::new(0.0, 0.035, 0.0), 0.055, 0.055),
            ];
            a.smooth(55.0, |a| {
                a.wrapped(
                    L,
                    skin::FOREARM,
                    Vec3::new(0.0, -l - 0.005, 0.0),
                    Vec3::new(0.0, 0.05, 0.0),
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| {
                        hull(a, &rings, ROUND, 8, 1.0, &[], SKIN);
                        let top = Vec3::new(0.0, 0.055, 0.0);
                        lid(a, rings[3], ROUND, 8, 1.0, top, true, SKIN);
                    },
                );
                // The couter over the point of the elbow.
                fill(a, L, skin::STONE, Vec3::new(0.0, 0.0, 0.06), 0.3, |a| {
                    let (from, to) = (Vec3::new(0.0, 0.0, 0.035), Vec3::new(0.0, 0.0, 0.1));
                    a.lathe(
                        along(from, to, 1.0, 1.0),
                        &[(0.0, 0.062), (0.45, 0.054), (1.0, 0.0)],
                        6,
                        PI / 6.0,
                        SKIN,
                    );
                });
                // The gauntlet's flared cuff.
                let cuff = [
                    (Vec3::new(0.0, -l - 0.02, 0.0), 0.058, 0.062),
                    (Vec3::new(0.0, -l + 0.055, 0.0), 0.078, 0.082),
                ];
                a.wrapped(
                    L,
                    skin::HAND,
                    cuff[0].0,
                    cuff[1].0,
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| hull(a, &cuff, ROUND, 8, 1.0, &[], SKIN),
                );
            });
            fist(a, sx, l);
            if side == part::RIGHT {
                maul(a, l);
            }
        });
    });
}

/// A gauntlet closed below the wrist at `(0, -l, 0)` in the forearm's
/// frame.
fn fist(art: &mut Art, sx: f32, l: f32) {
    let y = -l;
    let rings = [
        (Vec3::new(0.0, y - 0.108, -0.006), 0.037, 0.045),
        (Vec3::new(0.0, y - 0.09, -0.006), 0.048, 0.06),
        (Vec3::new(0.0, y - 0.035, 0.0), 0.05, 0.062),
        (Vec3::new(0.0, y, 0.0), 0.044, 0.05),
    ];
    art.smooth(45.0, |a| {
        a.wrapped(
            L,
            skin::HAND,
            Vec3::new(0.0, y - 0.115, 0.0),
            Vec3::new(0.0, y, 0.0),
            Vec3::NEG_Z,
            sx * TAU,
            |a| {
                hull(a, &rings, ROUND, 6, 0.75, &[], SKIN);
                let end = Vec3::new(0.0, y - 0.115, -0.006);
                lid(a, rings[0], ROUND, 6, 0.75, end, false, SKIN);
                a.limb(
                    Vec3::new(-sx * 0.032, y - 0.025, -0.048),
                    Vec3::new(-sx * 0.01, y - 0.075, -0.068),
                    0.018,
                    0.014,
                    4,
                    SKIN,
                );
            },
        )
    });
}

/// How far below the wrist the haft passes through a hand.
const PALM: f32 = 0.055;

/// The maul in the right hand, in the forearm's frame: a stone haft, its
/// butt standing back past the hand for the left to hold, and a great
/// double-faced head of stone strapped in iron.
fn maul(art: &mut Art, l: f32) {
    let grip = Vec3::new(0.0, -l - PALM, 0.0);
    let (butt, top) = (grip - MAUL * 0.18, grip + MAUL * MAUL_REACH);
    art.smooth(60.0, |a| {
        a.wrapped(L, skin::HAFT, butt, top, Vec3::NEG_Z, TAU, |a| {
            a.lathe(
                along(butt, top, 1.0, 1.0),
                &[
                    (0.0, 0.022),
                    (0.02, 0.031),
                    (0.05, 0.031),
                    (0.07, 0.021),
                    (0.8, 0.025),
                    (1.0, 0.03),
                ],
                6,
                PI / 6.0,
                SKIN,
            );
        })
    });
    // The head lies across the haft, a face either way it can be swung.
    let frame = along(butt, top, 1.0, 1.0);
    let across = frame.transform_vector3(Vec3::Z).normalize();
    let middle = grip + MAUL * MAUL_HEAD;
    let (from, to) = (middle - across * 0.155, middle + across * 0.155);
    art.smooth(20.0, |a| {
        a.wrapped(L, skin::MAUL, from, to, MAUL, TAU, |a| {
            // Set so its flats face along the haft and across it.
            let side = MAUL.cross(across).normalize();
            let set = Affine3A::from_mat3_translation(
                Mat3::from_cols(side, across * 0.31, MAUL * 1.05),
                from,
            );
            a.lathe(
                set,
                &[
                    (0.0, 0.066),
                    (0.07, 0.085),
                    (0.3, 0.085),
                    (0.35, 0.068),
                    (0.65, 0.068),
                    (0.7, 0.085),
                    (0.93, 0.085),
                    (1.0, 0.066),
                ],
                8,
                PI / 8.0,
                SKIN,
            );
        });
    });
    // Its faces, and an iron collar where the haft comes through.
    fill(art, L, skin::IRON, top, 0.12, |a| {
        let (lo, hi) = (grip + MAUL * (MAUL_HEAD - 0.115), top);
        a.tube(lo, lo + MAUL * 0.045, 0.036, 0.04, 6, SKIN);
        a.cone(hi - MAUL * 0.01, hi + MAUL * 0.025, 0.034, 6, SKIN);
    });
}

/// A leg: a mailed thigh, a greave with a poleyn at the knee, a pointed
/// sabaton.
fn leg(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [hip, knee, ankle] = TOMB_GUARDIAN.legs.expect("the guardian has legs")[side];
    art.part(part::thigh(side), |a| {
        hung(a, hip, knee - hip, |a| {
            let l = knee.distance(hip);
            let rings = [
                (Vec3::new(0.0, -l - 0.02, 0.0), 0.068, 0.07),
                (Vec3::new(0.0, -0.15, 0.0), 0.085, 0.09),
                (Vec3::new(0.0, 0.03, 0.0), 0.088, 0.092),
            ];
            a.smooth(70.0, |a| {
                a.wrapped(
                    L,
                    skin::THIGH,
                    Vec3::new(0.0, -l - 0.02, 0.0),
                    Vec3::new(0.0, 0.04, 0.0),
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| {
                        hull(a, &rings, ROUND, 8, 1.0, &[], SKIN);
                        let top = Vec3::new(0.0, 0.06, 0.0);
                        lid(a, rings[2], ROUND, 8, 1.0, top, true, SKIN);
                    },
                )
            });
        });
    });
    art.part(part::shin(side), |a| {
        hung(a, knee, ankle - knee, |a| {
            let l = ankle.distance(knee);
            let rings = [
                (Vec3::new(0.0, -l - 0.01, 0.0), 0.056, 0.06),
                (Vec3::new(0.0, -0.17, 0.01), 0.068, 0.077),
                (Vec3::new(0.0, -0.07, 0.012), 0.078, 0.085),
                (Vec3::new(0.0, 0.035, 0.0), 0.066, 0.068),
            ];
            a.smooth(55.0, |a| {
                a.wrapped(
                    L,
                    skin::SHIN,
                    Vec3::new(0.0, -l, 0.0),
                    Vec3::new(0.0, 0.05, 0.0),
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| {
                        hull(a, &rings, ROUND, 8, 1.0, &[], SKIN);
                        let top = Vec3::new(0.0, 0.06, 0.0);
                        lid(a, rings[3], ROUND, 8, 1.0, top, true, SKIN);
                    },
                );
                fill(a, L, skin::STONE, Vec3::new(0.0, 0.0, -0.07), 0.3, |a| {
                    let (from, to) = (Vec3::new(0.0, 0.0, -0.045), Vec3::new(0.0, 0.0, -0.11));
                    a.lathe(
                        along(from, to, 1.0, 1.0),
                        &[(0.0, 0.066), (0.5, 0.056), (1.0, 0.0)],
                        6,
                        PI / 6.0,
                        SKIN,
                    );
                });
            });
            // The foot, built level as the guardian stands so that its
            // sole lies flat on the floor.
            let ankle_at = Vec3::new(0.0, -l, 0.0);
            let level = stance(side, LEG_OUT, SHIN).inverse();
            let xf = Affine3A::from_translation(ankle_at)
                * Affine3A::from_quat(level)
                * Affine3A::from_translation(-ankle_at);
            a.transformed(xf, |a| sabaton(a, sx, -l - ankle.y));
        });
    });
}

/// A plated shoe whose sole is at height `ground` in the shin's frame.
fn sabaton(art: &mut Art, sx: f32, ground: f32) {
    let g = ground;
    let path = [
        (Vec3::new(0.0, g + 0.042, 0.07), 0.052, 0.042),
        (Vec3::new(0.0, g + 0.056, 0.0), 0.068, 0.056),
        (Vec3::new(0.0, g + 0.036, -0.09), 0.064, 0.036),
        (Vec3::new(0.0, g + 0.018, -0.18), 0.03, 0.018),
    ];
    art.smooth(45.0, |a| {
        a.wrapped(
            L,
            skin::FOOT,
            path[0].0,
            path[3].0 - Vec3::Z * 0.02,
            Vec3::Y,
            sx * TAU,
            |a| a.sweep(&path, 6, PI / 6.0, Vec3::Y, true, SKIN),
        )
    });
}

/// How far the guardian's legs are held out to the side, and its shins
/// tipped back, as it stands (from `anim`'s standing pose).
const LEG_OUT: f32 = 0.12;
const SHIN: f32 = -0.05;

/// Which way the maul runs from the right hand, in the forearm's frame: on
/// in the line of the forearm, but turned out by as much as the arm comes
/// in, so that with both hands before the body the haft is upright.
const MAUL: Vec3 = Vec3::new(0.476, -0.871, -0.1197);
/// How far along it the middle of its head is, and how far it reaches.
const MAUL_HEAD: f32 = 0.5;
const MAUL_REACH: f32 = 0.59;

/// The guardian's joints, as modelled: the standing pose, feet a little
/// apart, both hands together before the belly.
pub(super) const TOMB_GUARDIAN: Joints = Joints {
    neck: Vec3::new(0.0, 1.06, -0.01),
    waist: Vec3::new(0.0, 0.68, 0.01),
    arms: [
        [
            Vec3::new(0.24, 0.985, 0.0),
            Vec3::new(0.1254, 0.7701, -0.0754),
            Vec3::new(0.0404, 0.6108, -0.2097),
        ],
        [
            Vec3::new(-0.24, 0.985, 0.0),
            Vec3::new(-0.0914, 0.7855, 0.0556),
            Vec3::new(-0.0143, 0.6819, -0.1287),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.105, 0.62, -0.01),
            Vec3::new(0.1385, 0.3424, -0.024),
            Vec3::new(0.1698, 0.0826, -0.0109),
        ],
        [
            Vec3::new(-0.105, 0.62, -0.01),
            Vec3::new(-0.1385, 0.3424, -0.024),
            Vec3::new(-0.1698, 0.0826, -0.0109),
        ],
    ]),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{anim, combat::EnemyKind};

    const KIND: EnemyKind = EnemyKind::TombGuardian;

    /// The middle of the maul's head, and where the haft passes through the
    /// left hand's palm and how far that is off it, posed by `name`.
    fn maul_in(name: &str) -> (Vec3, f32) {
        let pose = anim::named(KIND, name).unwrap();
        let moved = anim::part_transforms(&TOMB_GUARDIAN, &pose);
        let place = |side: usize, p: Vec3| {
            let [_, elbow, wrist] = TOMB_GUARDIAN.arms[side];
            let turn = Quat::from_rotation_arc(Vec3::NEG_Y, (wrist - elbow).normalize());
            moved[part::forearm(side)].transform_point3(elbow + turn * p)
        };
        let l = |side: usize| TOMB_GUARDIAN.arms[side][1].distance(TOMB_GUARDIAN.arms[side][2]);
        let grip = Vec3::new(0.0, -l(part::RIGHT) - PALM, 0.0);
        let head = place(part::RIGHT, grip + MAUL * MAUL_HEAD);
        let held = place(part::RIGHT, grip - MAUL * 0.11);
        let left = place(part::LEFT, Vec3::new(0.0, -l(part::LEFT) - PALM, 0.0));
        (head, held.distance(left))
    }

    #[test]
    fn both_hands_are_on_the_maul_but_for_a_blow() {
        for name in ["stand", "walk", "stride", "run", "slam-up", "slam"] {
            let (_, gap) = maul_in(name);
            assert!(gap < 0.03, "{name}: {gap}");
        }
        assert!(maul_in("windup").1 > 0.3);
    }

    #[test]
    fn a_slam_goes_up_over_the_helm_and_comes_down_on_the_floor_ahead() {
        let (rest, _) = maul_in("stand");
        assert!(rest.y > 0.1 && rest.y < 0.4 && rest.z < -0.4, "{rest}");
        let (up, _) = maul_in("slam-up");
        assert!(up.y > 1.4 && up.x.abs() < 0.12, "{up}");
        // Most of its head under the ceiling, where it can be seen.
        assert!(up.y < 1.52, "{up}");
        let (down, _) = maul_in("slam");
        assert!(down.y > 0.05 && down.y < 0.13, "{down}");
        assert!(down.z < -0.7 && down.x.abs() < 0.2, "{down}");
        // An ordinary blow is raised well out to its right instead.
        let (back, _) = maul_in("windup");
        assert!(back.x > up.x + 0.45, "{back} {up}");
        let (hit, _) = maul_in("strike");
        assert!(hit.z < -0.9 && hit.y > 0.3, "{hit}");
    }

    #[test]
    fn the_maul_never_goes_through_the_floor() {
        for name in anim::POSE_NAMES.iter().filter(|n| !n.starts_with('d')) {
            let (head, _) = maul_in(name);
            assert!(head.y > 0.05, "{name}: {head}");
        }
    }

    #[test]
    fn it_stands_on_flat_soles_with_the_lid_over_its_shoulders() {
        let parts = build_parts(Model::TombGuardian, false).unwrap();
        for side in [part::RIGHT, part::LEFT] {
            let foot = &parts[part::shin(side)];
            let lowest = foot.vertices.iter().map(|v| v.position[1]);
            assert!(lowest.fold(f32::MAX, f32::min).abs() < 6e-3);
            let sole = foot.vertices.iter().filter(|v| v.position[1] < 0.012);
            assert!(sole.count() >= 6);
        }
        // The slab stands higher than the pauldrons, behind the helm.
        let over = parts[part::TORSO]
            .vertices
            .iter()
            .filter(|v| v.position[1] > 1.18 && v.position[0].abs() > 0.15);
        assert!(over.clone().count() > 6);
        assert!(over.clone().all(|v| v.position[2] > 0.13));
    }

    #[test]
    fn it_wears_its_skin_and_fits_its_budget() {
        let m = build(Model::TombGuardian);
        let on_skin = m.vertices.iter().filter(|v| v.layer == L).count();
        assert!(on_skin * 10 > m.vertices.len() * 9);
        let tris = m.indices.len() / 3;
        assert!((1200..=1950).contains(&tris), "{tris}");
    }
}
