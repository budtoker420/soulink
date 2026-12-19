//! The lord: a layer's boss.
//!
//! Built with the brute's tools (see `brute.rs`): the big shapes modelled
//! and rounded off, the rest painted on its skin (`textures::lord`).

use super::brute::{fill, half_wrapped, hull, hung, lid, ring_point, side_sign};
use super::*;
use crate::textures::lord as skin;

/// The lord's skin, untinted: the picture carries the colour.
const SKIN: Mat = Mat::new(layer::SKIN_LORD, 1.0, 1.0, 1.0);
const L: u32 = layer::SKIN_LORD;

/// The lord of a layer: crowned and horned, blackened plate etched in gold
/// over a tattered blood-red robe and cape, a greatsword in the right hand
/// and the left reaching out, eyes burning in the slit of its helm. Its
/// legs are lost in its robe.
pub(super) fn lord(art: &mut Art) {
    robes(art);
    trunk(art);
    head(art);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
    }
}

/// The robe to the floor, pleated and scalloped at the hem, and the cape
/// behind with notches torn into its hem; both lined.
fn robes(art: &mut Art) {
    let robe = [
        (Vec3::new(0.0, 0.0, 0.02), 0.34, 0.3),
        (Vec3::new(0.0, 0.22, 0.02), 0.3, 0.26),
        (Vec3::new(0.0, 0.48, 0.02), 0.245, 0.205),
        (Vec3::new(0.0, 0.7, 0.02), 0.2, 0.165),
        (Vec3::new(0.0, 0.8, 0.02), 0.19, 0.155),
    ];
    // How deep the pleats fold at each ring: deep at the hem, gone by the
    // knee.
    let depth = [0.075, 0.035, 0.0, 0.0, 0.0];
    let hem = [0.0, 0.07, 0.01, 0.09, 0.025, 0.0, 0.08, 0.035, 0.06, 0.0];
    art.smooth(70.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::ROBE, (0.0, 0.8), 0.02, (0.0, PI), |a| {
                pleated(a, &robe, &depth, &hem, false);
            });
            half_wrapped(a, L, skin::LINING, (0.0, 0.8), 0.02, (0.0, PI), |a| {
                pleated(a, &robe[..2], &depth, &hem, true);
            });
        })
    });
    let cape = [
        (Vec3::new(0.0, 0.0, 0.05), 0.42, 0.4),
        (Vec3::new(0.0, 0.4, 0.05), 0.37, 0.35),
        (Vec3::new(0.0, 0.8, 0.045), 0.3, 0.27),
        (Vec3::new(0.0, 1.06, 0.04), 0.25, 0.21),
        (Vec3::new(0.0, 1.13, 0.03), 0.19, 0.165),
    ];
    let hem = [0.03, 0.12, 0.0, 0.16, 0.04, 0.0, 0.13, 0.015, 0.06];
    let arc = (1.65, PI);
    art.smooth(70.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::CAPE, (0.0, 1.13), 0.04, arc, |a| {
                hull(a, &cape, arc, 8, 1.0, &hem, SKIN);
            });
            let inside: Vec<(Vec3, f32, f32)> = cape
                .iter()
                .map(|&(c, rx, rz)| (c, rx - 0.005, rz - 0.005))
                .collect();
            let back: Vec<f32> = hem.iter().rev().copied().collect();
            half_wrapped(a, L, skin::LINING, (0.0, 1.13), 0.04, arc, |a| {
                hull(a, &inside, (arc.1, arc.0), 8, 1.0, &back, SKIN);
            });
        })
    });
}

/// The right half of the robe round upright axes through `rings` (bottom
/// to top), folded in and out at each point by `depth` of each ring, its
/// hem lifted by `hem` and a little more in each fold, so it hangs in
/// uneven scallops. Facing out, or in for its lining.
fn pleated(art: &mut Art, rings: &[(Vec3, f32, f32)], depth: &[f32], hem: &[f32], inward: bool) {
    const SEGMENTS: usize = 9;
    const FOLD: [f32; SEGMENTS + 1] = [1.0, -0.8, 0.7, -1.0, 0.9, -0.6, 1.0, -0.9, 0.6, -0.8];
    let shrink = if inward { 0.006 } else { 0.0 };
    let grid: Vec<Vec<Vec3>> = rings
        .iter()
        .enumerate()
        .map(|(i, &(c, rx, rz))| {
            (0..=SEGMENTS)
                .map(|k| {
                    let a = PI * k as f32 / SEGMENTS as f32;
                    let grow = 1.0 + depth[i] * FOLD[k];
                    let lift = if i == 0 {
                        hem[k] + 0.02 * (-FOLD[k]).max(0.0)
                    } else {
                        0.0
                    };
                    ring_point(c, rx * grow - shrink, rz * grow - shrink, a, 1.0) + Vec3::Y * lift
                })
                .collect()
        })
        .collect();
    for pair in grid.windows(2) {
        for k in 0..SEGMENTS {
            let [a, b, c, d] = [pair[0][k + 1], pair[0][k], pair[1][k], pair[1][k + 1]];
            if inward {
                art.quad([d, c, b, a], SKIN);
            } else {
                art.quad([a, b, c, d], SKIN);
            }
        }
    }
}

/// The cuirass, the lames round the waist, and the spiked pauldrons.
fn trunk(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, 0.72, 0.02), 0.19, 0.155),
        (Vec3::new(0.0, 0.82, 0.015), 0.2, 0.16),
        (Vec3::new(0.0, 0.93, 0.005), 0.215, 0.165),
        (Vec3::new(0.0, 1.02, 0.01), 0.225, 0.17),
        (Vec3::new(0.0, 1.09, 0.02), 0.2, 0.155),
        (Vec3::new(0.0, 1.14, 0.02), 0.12, 0.1),
        (Vec3::new(0.0, 1.17, 0.02), 0.07, 0.065),
    ];
    art.smooth(65.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::CUIRASS, (0.72, 1.17), 0.02, (0.0, PI), |a| {
                hull(a, &rings, (0.0, PI), 6, 0.85, &[], SKIN);
            })
        })
    });
    // Two lames round the waist, over the robe.
    art.smooth(45.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::FAULD, (0.7, 0.82), 0.02, (0.0, PI), |a| {
                for lame in [
                    [
                        (Vec3::new(0.0, 0.76, 0.02), 0.222, 0.182),
                        (Vec3::new(0.0, 0.82, 0.018), 0.212, 0.172),
                    ],
                    [
                        (Vec3::new(0.0, 0.7, 0.02), 0.232, 0.192),
                        (Vec3::new(0.0, 0.765, 0.02), 0.222, 0.182),
                    ],
                ] {
                    hull(a, &lame, (0.0, PI), 6, 0.85, &[], SKIN);
                }
            })
        })
    });
    // Pauldrons: a fluted dome over three lames, spiked in gold.
    let inside = Mat::new(layer::STEEL, 0.15, 0.14, 0.15);
    art.mirrored(|a| {
        let base = Vec3::new(0.215, 1.065, 0.01);
        let top = base + Vec3::new(0.5, 0.87, 0.0).normalize() * 0.13;
        a.smooth(50.0, |a| {
            a.wrapped(L, skin::PAULDRON, base, top, Vec3::NEG_Z, TAU, |a| {
                a.lathe(
                    along(base, top, 1.0, 1.12),
                    &[(0.0, 0.155), (0.45, 0.14), (0.8, 0.09), (1.0, 0.0)],
                    8,
                    PI / 8.0,
                    SKIN,
                );
            })
        });
        for (y, grow) in [(1.0, 0.0), (0.94, 0.012), (0.88, 0.024)] {
            let lame = [
                (Vec3::new(0.235, y - 0.075, 0.01), 0.14 + grow, 0.155 + grow),
                (Vec3::new(0.225, y, 0.01), 0.128 + grow, 0.143 + grow),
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
                hull(a, &lame, (arc.1, arc.0), 4, 1.0, &[], inside);
            });
        }
        fill(a, L, skin::GOLD, Vec3::new(0.3, 1.2, 0.0), 0.2, |a| {
            for (base, tip, r) in [
                (
                    Vec3::new(0.25, 1.15, 0.01),
                    Vec3::new(0.31, 1.29, 0.02),
                    0.03,
                ),
                (
                    Vec3::new(0.29, 1.12, -0.05),
                    Vec3::new(0.36, 1.22, -0.1),
                    0.022,
                ),
                (
                    Vec3::new(0.29, 1.12, 0.07),
                    Vec3::new(0.36, 1.22, 0.12),
                    0.022,
                ),
            ] {
                a.cone(base, tip, r, 4, SKIN);
            }
        });
    });
}

/// The head: a closed helm with burning eyes in its slit, a jewelled crown
/// and horns sweeping out and up from the temples.
fn head(art: &mut Art) {
    // Eyes burning like coals in the dark of the slit.
    let glow = Mat::new(layer::PLAIN, 4.0, 1.0, 0.14);
    // The whole head a tenth bigger, so it holds its own between the
    // pauldrons.
    art.part(part::HEAD, |a| {
        a.scaled(Vec3::new(0.0, 1.13, 0.0), 1.1, |a| {
            let rings = [
                (Vec3::new(0.0, 1.13, 0.0), 0.068, 0.072),
                (Vec3::new(0.0, 1.16, -0.005), 0.084, 0.09),
                (Vec3::new(0.0, 1.2, -0.01), 0.092, 0.1),
                (Vec3::new(0.0, 1.245, -0.01), 0.09, 0.098),
                (Vec3::new(0.0, 1.28, -0.005), 0.075, 0.082),
                (Vec3::new(0.0, 1.302, 0.0), 0.045, 0.05),
            ];
            let round = (-PI, PI);
            a.smooth(60.0, |a| {
                a.wrapped(
                    L,
                    skin::HELM,
                    Vec3::new(0.0, 1.13, 0.0),
                    Vec3::new(0.0, 1.31, 0.0),
                    Vec3::NEG_Z,
                    TAU,
                    |a| {
                        hull(a, &rings, round, 10, 0.9, &[], SKIN);
                        lid(
                            a,
                            rings[5],
                            round,
                            10,
                            0.9,
                            Vec3::new(0.0, 1.312, 0.002),
                            true,
                            SKIN,
                        );
                    },
                )
            });
            a.mirrored(|a| {
                front_poly(
                    a,
                    -0.112,
                    &[(0.01, 1.207), (0.045, 1.21), (0.044, 1.226), (0.011, 1.222)],
                    glow,
                );
            });
            // The crown: a band set with stones, and eight points, the front
            // one tallest.
            let band = [
                (Vec3::new(0.0, 1.248, -0.01), 0.1, 0.108),
                (Vec3::new(0.0, 1.29, -0.008), 0.102, 0.11),
            ];
            a.smooth(60.0, |a| {
                a.wrapped(
                    L,
                    skin::CROWN,
                    band[0].0,
                    band[1].0,
                    Vec3::NEG_Z,
                    TAU,
                    |a| hull(a, &band, round, 10, 1.0, &[], SKIN),
                )
            });
            fill(a, L, skin::GOLD, Vec3::new(0.0, 1.31, -0.1), 0.1, |a| {
                let (c, rx, rz) = band[1];
                let at = |t: f32| c + Vec3::new(rx * t.sin(), 0.0, -rz * t.cos());
                for k in 0..8 {
                    let t = TAU * k as f32 / 8.0;
                    let height = if k == 0 { 0.075 } else { 0.048 };
                    let out = Vec3::new(t.sin(), 0.0, -t.cos());
                    let tip = at(t) + out * 0.012 + Vec3::Y * height;
                    a.sheet(&[at(t + 0.2), at(t - 0.2), tip], SKIN, SKIN);
                }
            });
            // Horns.
            a.mirrored(|a| {
                let path = [
                    (Vec3::new(0.065, 1.235, 0.0), 0.03, 0.03),
                    (Vec3::new(0.125, 1.262, 0.012), 0.027, 0.027),
                    (Vec3::new(0.185, 1.3, 0.012), 0.021, 0.021),
                    (Vec3::new(0.212, 1.355, -0.018), 0.013, 0.013),
                    (Vec3::new(0.205, 1.405, -0.06), 0.0, 0.0),
                ];
                a.smooth(70.0, |a| {
                    a.wrapped(L, skin::HORN, path[0].0, path[4].0, Vec3::NEG_Z, TAU, |a| {
                        a.sweep(&path, 6, PI / 6.0, Vec3::Z, true, SKIN)
                    })
                });
            });
        });
    });
}

/// An arm in plate over mail: in the right gauntlet the greatsword, the
/// left hand open, reaching.
fn arm(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [shoulder, elbow, wrist] = LORD.arms[side];
    art.part(part::arm(side), |a| {
        hung(a, shoulder, elbow - shoulder, |a| {
            let rings = [
                (Vec3::new(0.0, -0.235, 0.0), 0.05, 0.053),
                (Vec3::new(0.0, -0.12, 0.0), 0.056, 0.06),
                (Vec3::new(sx * 0.004, -0.03, 0.0), 0.062, 0.06),
                (Vec3::new(0.0, 0.04, 0.0), 0.05, 0.05),
            ];
            a.smooth(70.0, |a| {
                a.wrapped(
                    L,
                    skin::ARM,
                    Vec3::new(0.0, -0.235, 0.0),
                    Vec3::new(0.0, 0.04, 0.0),
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| {
                        let round = (-PI, PI);
                        hull(a, &rings, round, 8, 1.0, &[], SKIN);
                        lid(
                            a,
                            rings[3],
                            round,
                            8,
                            1.0,
                            Vec3::new(0.0, 0.06, 0.0),
                            true,
                            SKIN,
                        );
                        lid(
                            a,
                            rings[0],
                            round,
                            8,
                            1.0,
                            Vec3::new(0.0, -0.25, 0.0),
                            false,
                            SKIN,
                        );
                    },
                )
            });
        });
    });
    art.part(part::forearm(side), |a| {
        hung(a, elbow, wrist - elbow, |a| {
            let l = wrist.distance(elbow);
            let rings = [
                (Vec3::new(0.0, -l - 0.01, 0.0), 0.04, 0.044),
                (Vec3::new(0.0, -0.12, 0.0), 0.05, 0.053),
                (Vec3::new(0.0, -0.02, 0.0), 0.054, 0.055),
                (Vec3::new(0.0, 0.035, 0.0), 0.046, 0.046),
            ];
            a.smooth(65.0, |a| {
                a.wrapped(
                    L,
                    skin::FOREARM,
                    Vec3::new(0.0, -l - 0.01, 0.0),
                    Vec3::new(0.0, 0.05, 0.0),
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| {
                        let round = (-PI, PI);
                        hull(a, &rings, round, 8, 1.0, &[], SKIN);
                        lid(
                            a,
                            rings[3],
                            round,
                            8,
                            1.0,
                            Vec3::new(0.0, 0.05, 0.0),
                            true,
                            SKIN,
                        );
                    },
                )
            });
            // The couter over the point of the elbow.
            a.smooth(60.0, |a| {
                fill(a, L, skin::STEEL, Vec3::new(0.0, 0.0, 0.05), 0.1, |a| {
                    a.lathe(
                        along(
                            Vec3::new(0.0, 0.0, 0.03),
                            Vec3::new(0.0, 0.0, 0.078),
                            1.0,
                            1.0,
                        ),
                        &[(0.0, 0.048), (0.55, 0.04), (1.0, 0.0)],
                        6,
                        PI / 6.0,
                        SKIN,
                    );
                })
            });
            // The gauntlet's flared cuff.
            let cuff = [
                (Vec3::new(0.0, -l - 0.025, 0.0), 0.058, 0.062),
                (Vec3::new(0.0, -l + 0.025, 0.0), 0.047, 0.05),
            ];
            a.smooth(60.0, |a| {
                a.wrapped(
                    L,
                    skin::HAND,
                    cuff[0].0,
                    cuff[1].0,
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| hull(a, &cuff, (-PI, PI), 8, 1.0, &[], SKIN),
                )
            });
            if side == part::RIGHT {
                fist(a, l);
                sword(a, l);
            } else {
                claw(a, sx, l);
            }
        });
    });
}

/// The right gauntlet, closed round the grip below the wrist at
/// `(0, -l, 0)` in the forearm's frame.
fn fist(art: &mut Art, l: f32) {
    let y = -l;
    let rings = [
        (Vec3::new(0.0, y - 0.1, -0.006), 0.026, 0.032),
        (Vec3::new(0.0, y - 0.085, -0.006), 0.034, 0.045),
        (Vec3::new(0.0, y - 0.04, 0.0), 0.036, 0.048),
        (Vec3::new(0.0, y, 0.004), 0.033, 0.042),
    ];
    art.smooth(70.0, |a| {
        a.wrapped(
            L,
            skin::HAND,
            Vec3::new(0.0, y - 0.105, 0.0),
            Vec3::new(0.0, y, 0.0),
            Vec3::NEG_Z,
            TAU,
            |a| {
                let round = (-PI, PI);
                hull(a, &rings, round, 6, 0.75, &[], SKIN);
                lid(
                    a,
                    rings[0],
                    round,
                    6,
                    0.75,
                    Vec3::new(0.0, y - 0.106, -0.006),
                    false,
                    SKIN,
                );
                a.limb(
                    Vec3::new(-0.024, y - 0.025, -0.035),
                    Vec3::new(-0.008, y - 0.062, -0.05),
                    0.014,
                    0.011,
                    5,
                    SKIN,
                );
            },
        )
    });
}

/// The left gauntlet, open and reaching: a flat palm (facing the floor as
/// the lord stands) and four clawed fingers and a thumb curling down.
fn claw(art: &mut Art, sx: f32, l: f32) {
    let y = -l;
    let palm = [
        (Vec3::new(0.0, y - 0.065, 0.0), 0.046, 0.017),
        (Vec3::new(0.0, y - 0.005, 0.0), 0.042, 0.02),
    ];
    art.smooth(80.0, |a| {
        a.wrapped(
            L,
            skin::HAND,
            Vec3::new(0.0, y - 0.15, 0.0),
            Vec3::new(0.0, y, 0.0),
            Vec3::NEG_Z,
            sx * TAU,
            |a| {
                let round = (-PI, PI);
                hull(a, &palm, round, 6, 0.8, &[], SKIN);
                lid(
                    a,
                    palm[0],
                    round,
                    6,
                    0.8,
                    Vec3::new(0.0, y - 0.07, 0.0),
                    false,
                    SKIN,
                );
                for x in [-0.033, -0.011, 0.011, 0.033] {
                    let path = [
                        (Vec3::new(x, y - 0.058, 0.0), 0.011, 0.011),
                        (Vec3::new(x * 1.15, y - 0.1, 0.012), 0.01, 0.01),
                        (Vec3::new(x * 1.25, y - 0.13, 0.035), 0.007, 0.007),
                        (Vec3::new(x * 1.3, y - 0.143, 0.057), 0.0, 0.0),
                    ];
                    a.sweep(&path, 4, PI / 4.0, Vec3::X, true, SKIN);
                }
                let thumb = [
                    (Vec3::new(-sx * 0.038, y - 0.02, 0.0), 0.012, 0.012),
                    (Vec3::new(-sx * 0.058, y - 0.055, 0.015), 0.01, 0.01),
                    (Vec3::new(-sx * 0.064, y - 0.085, 0.036), 0.0, 0.0),
                ];
                a.sweep(&thumb, 4, PI / 4.0, Vec3::Z, true, SKIN);
            },
        )
    });
}

/// The greatsword in the right fist, in the forearm's frame: a long,
/// notched blade with a fuller, a broad cross guard with downturned tips,
/// a bound grip and a gilt pommel.
fn sword(art: &mut Art, l: f32) {
    let grip = Vec3::new(0.0, -l - 0.045, -0.003);
    let dir = SWORD.normalize();
    // Its flats face ahead and behind, so it reads broad from in front.
    let wide = (Vec3::X - dir * dir.x).normalize();
    let turn = Quat::from_mat3(&Mat3::from_cols(dir.cross(wide), dir, wide));
    let mut sword = Art::new(art.density);
    greatsword(&mut sword);
    art.append(&sword.mesh, Affine3A::from_rotation_translation(turn, grip));
}

/// The greatsword, held at the origin, its blade up +Y and its edges
/// towards -Z and +Z: broad, so it reads at a distance.
fn greatsword(art: &mut Art) {
    let length = 0.6;
    let foot = Vec3::Y * 0.08;
    art.projected(
        L,
        skin::BLADE,
        foot + Vec3::new(0.0, length, -0.043),
        Vec3::Z * 0.086,
        Vec3::NEG_Y * length,
        |a| {
            a.plate(
                Affine3A::from_translation(foot),
                &[
                    [(0.0, length, 0.0); 3],
                    [
                        (-0.028, length - 0.1, 0.0),
                        (0.0, length - 0.1, 0.007),
                        (0.028, length - 0.1, 0.0),
                    ],
                    [(-0.038, 0.25, 0.0), (0.0, 0.25, 0.01), (0.038, 0.25, 0.0)],
                    [(-0.043, 0.0, 0.0), (0.0, 0.0, 0.011), (0.043, 0.0, 0.0)],
                ],
                &[SKIN, SKIN],
                false,
            );
        },
    );
    // The cross guard, its tips turned down towards the blade.
    let guard = Vec3::Y * 0.072;
    fill(art, L, skin::GOLD, guard, 0.25, |a| {
        a.beam(
            guard - Vec3::Z * 0.11,
            guard + Vec3::Z * 0.11,
            Vec2::splat(0.013),
            Vec2::splat(0.013),
            SKIN,
        );
        for s in [-1.0, 1.0] {
            let end = guard + Vec3::Z * (s * 0.105);
            a.cone(end, end + Vec3::new(0.0, 0.045, s * 0.02), 0.013, 4, SKIN);
        }
    });
    art.smooth(70.0, |a| {
        let (lo, hi) = (Vec3::Y * -0.11, Vec3::Y * 0.07);
        a.wrapped(L, skin::GRIP, lo, hi, Vec3::NEG_Z, TAU, |a| {
            a.limb(lo, hi, 0.016, 0.015, 6, SKIN);
        });
        fill(a, L, skin::GOLD, Vec3::Y * -0.13, 0.08, |a| {
            a.lathe(
                along(Vec3::Y * -0.158, Vec3::Y * -0.105, 1.0, 1.0),
                &[(0.0, 0.012), (0.45, 0.03), (1.0, 0.014)],
                6,
                PI / 6.0,
                SKIN,
            );
        });
    });
}

/// Which way the sword runs from the fist, in the forearm's frame: a
/// little behind the forearm's line and out to the right, so that the
/// lord stands with its point low, ahead and out, raises it straight up
/// clear of its helm to strike, and brings it down level at the target.
const SWORD: Vec3 = Vec3::new(0.183, -0.906, 0.381);

/// The lord's joints, as modelled: the standing pose with its arms in by
/// its sides (standing, it holds them a little out), the sword low in the
/// right hand, the left reaching. Its legs are lost in its robe.
pub(super) const LORD: Joints = Joints {
    neck: Vec3::new(0.0, 1.14, 0.0),
    waist: Vec3::new(0.0, 0.78, 0.02),
    arms: [
        [
            Vec3::new(0.205, 1.03, 0.01),
            Vec3::new(0.205, 0.8319, -0.0857),
            Vec3::new(0.205, 0.7324, -0.2592),
        ],
        [
            Vec3::new(-0.205, 1.03, 0.01),
            Vec3::new(-0.205, 0.8198, -0.055),
            Vec3::new(-0.205, 0.7473, -0.2414),
        ],
    ],
    legs: None,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{anim, combat::EnemyKind};

    #[test]
    fn standing_it_only_holds_its_arms_a_little_out() {
        let pose = anim::named(EnemyKind::Lord, "stand").unwrap();
        let moved = anim::part_transforms(&LORD, &pose);
        for side in [part::RIGHT, part::LEFT] {
            let [shoulder, elbow, wrist] = LORD.arms[side];
            let out = Quat::from_rotation_z(side_sign(side) * pose.arms[side].out);
            let swung = |p: Vec3| shoulder + out * (p - shoulder);
            for p in [elbow, wrist, wrist + Vec3::new(0.05, -0.3, -0.2)] {
                let now = moved[part::forearm(side)].transform_point3(p);
                assert!(now.distance(swung(p)) < 1e-3, "{side}: {now}");
            }
        }
    }

    #[test]
    fn it_holds_its_sword_point_low_then_raises_it_and_brings_it_down_level() {
        let parts = build_parts(Model::Lord, false).unwrap();
        let blade = &parts[part::forearm(part::RIGHT)];
        // The point of the sword: the blade's vertex furthest from the hand.
        let wrist = LORD.arms[0][2];
        let point = blade
            .vertices
            .iter()
            .filter(|v| v.layer == layer::SKIN_LORD)
            .map(|v| Vec3::from(v.position))
            .max_by(|a, b| a.distance(wrist).total_cmp(&b.distance(wrist)))
            .unwrap();
        let at = |name: &str| {
            let pose = anim::named(EnemyKind::Lord, name).unwrap();
            anim::part_transforms(&LORD, &pose)[part::forearm(part::RIGHT)].transform_point3(point)
        };
        let stand = at("stand");
        assert!(stand.y < 0.35 && stand.y > 0.0 && stand.z < -0.5, "{stand}");
        let raised = at("windup");
        assert!(raised.y > 1.6, "{raised}");
        let struck = at("strike");
        assert!(struck.z < -0.75 && struck.y > 0.3, "{struck}");
    }

    #[test]
    fn raised_to_strike_the_sword_clears_its_helm() {
        let parts = build_parts(Model::Lord, false).unwrap();
        let pose = anim::named(EnemyKind::Lord, "windup").unwrap();
        let moved = anim::part_transforms(&LORD, &pose);
        let helm = moved[part::HEAD].transform_point3(Vec3::new(0.0, 1.22, -0.01));
        // The sword: everything of the forearm beyond the hand.
        let [_, elbow, wrist] = LORD.arms[0];
        let nearest = parts[part::forearm(part::RIGHT)]
            .vertices
            .iter()
            .map(|v| Vec3::from(v.position))
            .filter(|p| p.distance(elbow) > elbow.distance(wrist) + 0.09)
            .map(|p| {
                moved[part::forearm(part::RIGHT)]
                    .transform_point3(p)
                    .distance(helm)
            })
            .fold(f32::MAX, f32::min);
        // The helm, scaled up, is about 0.11 from its middle to its side:
        // the blade passes well clear of it.
        assert!(nearest > 0.27, "{nearest}");
    }

    #[test]
    fn its_eyes_burn_and_it_is_crowned_and_horned() {
        let parts = build_parts(Model::Lord, false).unwrap();
        let head = &parts[part::HEAD];
        let eyes = head
            .vertices
            .iter()
            .filter(|v| v.layer == layer::PLAIN && v.tint[0] > 1.0)
            .count();
        assert!(eyes >= 8);
        let top = head
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(0.0, f32::max);
        assert!(top > 1.38, "{top}");
        // The robe reaches the floor all round.
        let floor = parts[part::TORSO]
            .vertices
            .iter()
            .filter(|v| v.position[1] < 0.01)
            .count();
        assert!(floor >= 8);
    }

    #[test]
    fn it_wears_its_skin_and_fits_its_budget() {
        let m = build(Model::Lord);
        let on_skin = m
            .vertices
            .iter()
            .filter(|v| v.layer == layer::SKIN_LORD)
            .count();
        assert!(
            on_skin * 4 > m.vertices.len() * 3,
            "{on_skin} of {}",
            m.vertices.len()
        );
        let tris = m.indices.len() / 3;
        assert!((1200..=1950).contains(&tris), "{tris}");
    }
}
