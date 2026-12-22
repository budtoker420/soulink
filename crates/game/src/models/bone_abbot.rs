//! The bone abbot: the Crypt's boss.
//!
//! Built with the bosses' tools (see `brute.rs`) and the skeleton's skull,
//! the vestments, ribs and gilding painted on its own skin
//! (`textures::bone_abbot`).

use super::brute::{fill, half_wrapped, hull, hung, lid, ring_point, side_sign};
use super::skeleton::{SKULL_PIVOT, skull};
use super::*;
use crate::textures::bone_abbot as skin;

/// The abbot's skin, untinted: the picture carries the colour.
const SKIN: Mat = Mat::new(layer::SKIN_BONE_ABBOT, 1.0, 1.0, 1.0);
const L: u32 = layer::SKIN_BONE_ABBOT;
/// The whole way round.
const ROUND: (f32, f32) = (-PI, PI);
/// The cold light it works by, in its sockets and its crozier: a bolt's.
const GLOW: Mat = Mat::new(layer::PLAIN, 0.7, 1.35, 2.2);

/// Whoever kept the Crypt's dead, long since one of them: a skull under a
/// tall mitre, bare ribs over a rotted linen alb that trails on the floor,
/// a night-blue cope torn to strips, and a crozier in the right hand. Its
/// legs, if it has any, are lost in the alb.
pub(super) fn bone_abbot(art: &mut Art) {
    vestments(art);
    trunk(art);
    head(art);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
    }
}

/// The right half of a cloth round upright axes through `rings` (bottom to
/// top), folded in and out at each point by `depth` of each ring, its hem
/// lifted by `hem` (one more than the folds). Facing out, or in for its
/// lining. The tomb guardian's carved skirt hangs the same way.
pub(super) fn pleated(
    art: &mut Art,
    rings: &[(Vec3, f32, f32)],
    depth: &[f32],
    hem: &[f32],
    inward: bool,
    m: Mat,
) {
    folded(art, rings, (0.0, PI), depth, hem, inward, m);
}

/// [`pleated`], over the angles `arc` from the front.
fn folded(
    art: &mut Art,
    rings: &[(Vec3, f32, f32)],
    (a0, a1): (f32, f32),
    depth: &[f32],
    hem: &[f32],
    inward: bool,
    m: Mat,
) {
    const FOLD: [f32; 10] = [1.0, -0.8, 0.7, -1.0, 0.9, -0.6, 1.0, -0.9, 0.6, -0.8];
    let segments = hem.len() - 1;
    let shrink = if inward { 0.006 } else { 0.0 };
    let grid: Vec<Vec<Vec3>> = rings
        .iter()
        .enumerate()
        .map(|(i, &(c, rx, rz))| {
            (0..=segments)
                .map(|k| {
                    let a = a0 + (a1 - a0) * k as f32 / segments as f32;
                    let grow = 1.0 + depth[i] * FOLD[k % FOLD.len()];
                    let lift = if i == 0 { hem[k] } else { 0.0 };
                    ring_point(c, rx * grow - shrink, rz * grow - shrink, a, 1.0) + Vec3::Y * lift
                })
                .collect()
        })
        .collect();
    for pair in grid.windows(2) {
        for k in 0..segments {
            let [a, b, c, d] = [pair[0][k + 1], pair[0][k], pair[1][k], pair[1][k + 1]];
            if inward {
                art.quad([d, c, b, a], m);
            } else {
                art.quad([a, b, c, d], m);
            }
        }
    }
}

/// The alb, the cope behind it, the cape over the shoulders and the stole
/// down the front.
fn vestments(art: &mut Art) {
    let alb = [
        (Vec3::new(0.0, 0.0, 0.02), 0.32, 0.29),
        (Vec3::new(0.0, 0.2, 0.02), 0.25, 0.225),
        (Vec3::new(0.0, 0.46, 0.02), 0.19, 0.165),
        (Vec3::new(0.0, 0.7, 0.02), 0.142, 0.122),
        (Vec3::new(0.0, 0.79, 0.02), 0.138, 0.118),
    ];
    let depth = [0.09, 0.06, 0.02, 0.0, 0.0];
    // Rotted away in rents, deepest beside the front, and trailing between.
    let hem = [0.0, 0.05, 0.0, 0.17, 0.03, 0.0, 0.11, 0.0, 0.07, 0.0];
    art.smooth(70.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::ALB, (0.0, 0.79), 0.02, (0.0, PI), |a| {
                pleated(a, &alb, &depth, &hem, false, SKIN);
            });
            half_wrapped(a, L, skin::LINING, (0.0, 0.6), 0.02, (0.0, PI), |a| {
                pleated(a, &alb[..2], &depth, &hem, true, SKIN);
            });
        })
    });
    // The cope: from the shoulders to the floor behind, in long strips.
    let cope = [
        (Vec3::new(0.0, 0.0, 0.05), 0.4, 0.37),
        (Vec3::new(0.0, 0.36, 0.05), 0.325, 0.3),
        (Vec3::new(0.0, 0.72, 0.045), 0.265, 0.235),
        (Vec3::new(0.0, 0.97, 0.03), 0.215, 0.18),
    ];
    let depth = [0.05, 0.035, 0.02, 0.0];
    let hem = [0.13, 0.04, 0.24, 0.02, 0.08, 0.3, 0.03, 0.0];
    let arc = (1.35, PI);
    art.smooth(70.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::COPE, (0.0, 0.97), 0.04, arc, |a| {
                folded(a, &cope, arc, &depth, &hem, false, SKIN);
            });
            half_wrapped(a, L, skin::LINING, (0.0, 0.97), 0.04, arc, |a| {
                folded(a, &cope, arc, &depth, &hem, true, SKIN);
            });
        })
    });
    // The cape over the shoulders, open on the ribs, its collar standing.
    let cape = [
        (Vec3::new(0.0, 0.845, 0.012), 0.262, 0.2),
        (Vec3::new(0.0, 0.94, 0.012), 0.252, 0.185),
        (Vec3::new(0.0, 1.0, 0.012), 0.205, 0.15),
        (Vec3::new(0.0, 1.05, 0.012), 0.105, 0.1),
        (Vec3::new(0.0, 1.115, 0.025), 0.125, 0.122),
    ];
    let depth = [0.03, 0.0, 0.0, 0.0, 0.0];
    let hem = [0.06, 0.02, 0.0, 0.035, 0.0, 0.02, 0.05, 0.0];
    let arc = (0.62, PI);
    art.smooth(60.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::CAPE, (0.845, 1.115), 0.012, arc, |a| {
                folded(a, &cape, arc, &depth, &hem, false, SKIN);
            });
            half_wrapped(a, L, skin::LINING, (0.845, 1.115), 0.012, arc, |a| {
                folded(a, &cape[..2], arc, &depth, &hem, true, SKIN);
                folded(a, &cape[3..], arc, &[0.0; 2], &[0.0; 8], true, SKIN);
            });
        })
    });
    // The stole: two long bands down the front of the alb.
    art.mirrored(|a| {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let rows = [
            (0.055, 0.98, -0.128),
            (0.05, 0.8, -0.12),
            (0.055, 0.62, -0.142),
            (0.068, 0.42, -0.19),
            (0.075, 0.235, -0.235),
        ];
        a.projected(
            L,
            skin::STOLE,
            Vec3::new(0.11, 0.98, 0.0),
            Vec3::new(-0.08, 0.0, 0.0),
            Vec3::new(0.0, -0.75, 0.0),
            |a| {
                for w in rows.windows(2) {
                    let [(x0, y0, z0), (x1, y1, z1)] = [w[0], w[1]];
                    // It widens to its end, and lies back round the body.
                    let wide = |y: f32| 0.022 + 0.016 * (1.0 - y);
                    let corners = [
                        at(x0 + wide(y0), y0, z0 + 0.012),
                        at(x1 + wide(y1), y1, z1 + 0.012),
                        at(x1 - wide(y1), y1, z1),
                        at(x0 - wide(y0), y0, z0),
                    ];
                    a.sheet(&corners, SKIN, SKIN);
                }
            },
        );
    });
    // A clasp of tarnished gilt across the cape.
    fill(
        art,
        L,
        skin::GILT,
        Vec3::new(0.0, 0.985, -0.14),
        0.16,
        |a| {
            a.lathe(
                along(
                    Vec3::new(0.0, 0.985, -0.115),
                    Vec3::new(0.0, 0.985, -0.152),
                    1.0,
                    1.0,
                ),
                &[(0.0, 0.036), (0.6, 0.032), (1.0, 0.014)],
                6,
                PI / 6.0,
                SKIN,
            );
            a.mirrored(|a| {
                a.beam(
                    Vec3::new(0.02, 0.985, -0.13),
                    Vec3::new(0.125, 0.985, -0.103),
                    Vec2::new(0.008, 0.005),
                    Vec2::new(0.008, 0.005),
                    SKIN,
                );
            });
        },
    );
}

/// The bare ribs and the wasted belly under them, up to the bones of the
/// neck.
fn trunk(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, 0.74, 0.02), 0.112, 0.085),
        (Vec3::new(0.0, 0.8, 0.02), 0.106, 0.08),
        (Vec3::new(0.0, 0.86, 0.012), 0.138, 0.112),
        (Vec3::new(0.0, 0.94, 0.01), 0.142, 0.116),
        (Vec3::new(0.0, 1.0, 0.012), 0.115, 0.09),
        (Vec3::new(0.0, 1.03, 0.01), 0.045, 0.045),
        (Vec3::new(0.0, 1.1, 0.0), 0.028, 0.03),
    ];
    art.smooth(70.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::RIBS, (0.74, 1.1), 0.01, (0.0, PI), |a| {
                hull(a, &rings, (0.0, PI), 5, 0.9, &[], SKIN);
            })
        })
    });
}

/// The skull, a light far back in each socket, under a mitre with its two
/// lappets hanging behind.
fn head(art: &mut Art) {
    art.part(part::HEAD, |a| {
        let set = Affine3A::from_translation(BONE_ABBOT.neck - SKULL_PIVOT);
        a.transformed(set, |a| {
            a.scaled(SKULL_PIVOT, SKULL_SIZE, |a| {
                skull(a, Mat::new(layer::SKIN_SKELETON, 0.86, 0.84, 0.8));
                a.mirrored(|a| {
                    front_poly(
                        a,
                        -0.0815,
                        &[
                            (0.0185, 0.869),
                            (0.026, 0.8635),
                            (0.0325, 0.869),
                            (0.026, 0.8745),
                        ],
                        GLOW,
                    );
                });
            });
        });
        a.smooth(50.0, mitre);
        a.mirrored(|a| {
            // The lappets, off the back of the band.
            let rows = [
                (0.034, 1.175, 0.102),
                (0.045, 1.09, 0.142),
                (0.055, 0.96, 0.165),
            ];
            a.projected(
                L,
                skin::STOLE,
                Vec3::new(0.02, 1.175, 0.0),
                Vec3::new(0.07, 0.0, 0.0),
                Vec3::new(0.0, -0.4, 0.0),
                |a| {
                    for w in rows.windows(2) {
                        let [(x0, y0, z0), (x1, y1, z1)] = [w[0], w[1]];
                        let corners = [
                            Vec3::new(x0 - 0.017, y0, z0),
                            Vec3::new(x1 - 0.021, y1, z1),
                            Vec3::new(x1 + 0.021, y1, z1),
                            Vec3::new(x0 + 0.017, y0, z0),
                        ];
                        a.sheet(&corners, SKIN, SKIN);
                    }
                },
            );
        });
    });
}

/// The mitre: a stiff cap rising to a peak before and another behind, and
/// cleft between them from side to side.
fn mitre(art: &mut Art) {
    const COLUMNS: usize = 16;
    // How far up a peak each ring is, its radii, and how far back its
    // middle stands.
    const RINGS: [(f32, f32, f32); 4] = [
        (0.0, 0.075, 0.097),
        (0.3, 0.088, 0.1),
        (0.65, 0.1, 0.075),
        (1.0, 0.098, 0.03),
    ];
    let [foot, top] = skin::MITRE_SPAN;
    let at = |k: usize, (t, rx, rz): (f32, f32, f32), shrink: f32| {
        let a = TAU * k as f32 / COLUMNS as f32;
        let tall = skin::mitre_height(a.sin()) * (top - foot);
        Vec3::new(
            (rx - shrink) * a.sin(),
            foot + t * tall,
            -0.02 + 0.06 * t * t - (rz - shrink) * a.cos(),
        )
    };
    let axis = Vec3::new(0.0, foot, 0.0);
    let tip = Vec3::new(0.0, top, 0.0);
    art.wrapped(L, skin::MITRE, axis, tip, Vec3::NEG_Z, TAU, |a| {
        for pair in RINGS.windows(2) {
            for k in 0..COLUMNS {
                a.quad(
                    [
                        at(k + 1, pair[0], 0.0),
                        at(k, pair[0], 0.0),
                        at(k, pair[1], 0.0),
                        at(k + 1, pair[1], 0.0),
                    ],
                    SKIN,
                );
            }
        }
    });
    // Its dark inside, down in the cleft.
    fill(art, L, skin::LINING, Vec3::new(0.0, 1.3, 0.0), 0.5, |a| {
        for k in 0..COLUMNS {
            let (lip, deep) = (RINGS[3], (0.5, 0.09, 0.07));
            a.quad(
                [
                    at(k, deep, 0.012),
                    at(k + 1, deep, 0.012),
                    at(k + 1, lip, 0.0),
                    at(k, lip, 0.0),
                ],
                SKIN,
            );
        }
    });
}

/// An arm: a wide sleeve, a bell of it hanging open from the elbow, and
/// two bare bones coming out of it to a hand; the right closed on the
/// crozier, the left open to cast.
fn arm(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [shoulder, elbow, wrist] = BONE_ABBOT.arms[side];
    art.part(part::arm(side), |a| {
        hung(a, shoulder, elbow - shoulder, |a| {
            let rings = [
                (Vec3::new(0.0, -0.255, 0.0), 0.058, 0.062),
                (Vec3::new(0.0, -0.12, 0.0), 0.054, 0.058),
                (Vec3::new(0.0, 0.03, 0.0), 0.05, 0.052),
            ];
            a.smooth(75.0, |a| {
                a.wrapped(
                    L,
                    skin::SLEEVE,
                    Vec3::new(0.0, -0.27, 0.0),
                    Vec3::new(0.0, 0.05, 0.0),
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| {
                        hull(a, &rings, ROUND, 8, 1.0, &[], SKIN);
                        let top = Vec3::new(0.0, 0.055, 0.0);
                        lid(a, rings[2], ROUND, 8, 1.0, top, true, SKIN);
                        let foot = Vec3::new(0.0, -0.28, 0.0);
                        lid(a, rings[0], ROUND, 8, 1.0, foot, false, SKIN);
                    },
                )
            });
        });
    });
    art.part(part::forearm(side), |a| {
        hung(a, elbow, wrist - elbow, |a| {
            let l = wrist.distance(elbow);
            sleeve(a, sx);
            // The two bones of the forearm.
            a.smooth(75.0, |a| {
                for (x, r) in [(0.012, 0.0125), (-0.012, 0.0105)] {
                    let (from, to) = (
                        Vec3::new(x * sx, -l - 0.01, 0.0),
                        Vec3::new(1.2 * x * sx, -0.05, 0.004),
                    );
                    a.wrapped(L, skin::LONG, from, to, Vec3::NEG_Z, TAU, |a| {
                        a.revolve(
                            along(from, to, 1.0, 1.0),
                            &[(0.0, 1.35 * r), (0.2, r), (1.0, r)],
                            4,
                            PI / 4.0,
                            false,
                            SKIN,
                        );
                    });
                }
            });
            if side == part::RIGHT {
                fist(a, l);
                crozier(a, l);
            } else {
                open_hand(a, sx, l);
            }
        });
    });
}

/// The bell of a sleeve, from the elbow half way to the hand. With the
/// forearm held out level its back (+Z in the arm's frame) hangs lowest.
fn sleeve(art: &mut Art, sx: f32) {
    let rings = [
        (Vec3::new(0.0, -0.165, 0.045), 0.082, 0.1),
        (Vec3::new(0.0, -0.08, 0.015), 0.066, 0.075),
        (Vec3::new(0.0, 0.035, 0.0), 0.055, 0.058),
    ];
    let hem = [-0.05, -0.02, 0.0, 0.0, 0.0, 0.0, 0.0, -0.03, -0.05];
    let (foot, top) = (Vec3::new(0.0, -0.215, 0.0), Vec3::new(0.0, 0.055, 0.0));
    art.smooth(75.0, |a| {
        a.wrapped(L, skin::BELL, foot, top, Vec3::NEG_Z, sx * TAU, |a| {
            hull(a, &rings, ROUND, 8, 1.0, &hem, SKIN);
            lid(a, rings[2], ROUND, 8, 1.0, top, true, SKIN);
        });
        fill(a, L, skin::LINING, Vec3::new(0.0, -0.1, 0.0), 0.4, |a| {
            let inside = [rings[0], (Vec3::new(0.0, -0.04, 0.01), 0.03, 0.035)]
                .map(|(c, rx, rz)| (c, rx - 0.003, rz - 0.003));
            let back: Vec<f32> = hem.iter().rev().copied().collect();
            hull(a, &inside, (PI, -PI), 8, 1.0, &back, SKIN);
        });
    });
}

/// The right hand, closed round the crozier below the wrist at
/// `(0, -l, 0)` in the forearm's frame.
fn fist(art: &mut Art, l: f32) {
    let y = -l;
    let rings = [
        (Vec3::new(0.0, y - 0.092, -0.006), 0.02, 0.026),
        (Vec3::new(0.0, y - 0.075, -0.006), 0.029, 0.038),
        (Vec3::new(0.0, y - 0.03, 0.0), 0.03, 0.04),
        (Vec3::new(0.0, y + 0.004, 0.0), 0.022, 0.024),
    ];
    art.smooth(60.0, |a| {
        a.wrapped(
            L,
            skin::HAND,
            Vec3::new(0.0, y - 0.095, 0.0),
            Vec3::new(0.0, y + 0.004, 0.0),
            Vec3::NEG_Z,
            TAU,
            |a| {
                hull(a, &rings, ROUND, 6, 0.75, &[], SKIN);
                let end = Vec3::new(0.0, y - 0.097, -0.006);
                lid(a, rings[0], ROUND, 6, 0.75, end, false, SKIN);
                a.limb(
                    Vec3::new(-0.02, y - 0.015, -0.03),
                    Vec3::new(-0.006, y - 0.058, -0.045),
                    0.01,
                    0.007,
                    4,
                    SKIN,
                );
            },
        )
    });
}

/// The left hand, open: a flat palm and long bare fingers spread and
/// crooked.
fn open_hand(art: &mut Art, sx: f32, l: f32) {
    let y = -l;
    let palm = [
        (Vec3::new(0.0, y - 0.065, 0.0), 0.037, 0.012),
        (Vec3::new(0.0, y + 0.004, 0.0), 0.02, 0.015),
    ];
    art.smooth(80.0, |a| {
        a.wrapped(
            L,
            skin::HAND,
            Vec3::new(0.0, y - 0.18, 0.0),
            Vec3::new(0.0, y + 0.004, 0.0),
            Vec3::NEG_Z,
            sx * TAU,
            |a| {
                hull(a, &palm, ROUND, 6, 0.8, &[], SKIN);
                let end = Vec3::new(0.0, y - 0.07, 0.0);
                lid(a, palm[0], ROUND, 6, 0.8, end, false, SKIN);
                for (x, long) in [(-0.029, 0.88), (-0.01, 1.0), (0.01, 0.98), (0.029, 0.82)] {
                    let path = [
                        (Vec3::new(x, y - 0.058, 0.0), 0.0095, 0.0095),
                        (
                            Vec3::new(x * 1.45, y - 0.058 - 0.05 * long, 0.004),
                            0.0085,
                            0.0085,
                        ),
                        (
                            Vec3::new(x * 1.8, y - 0.058 - 0.09 * long, 0.024),
                            0.007,
                            0.007,
                        ),
                        (
                            Vec3::new(x * 1.95, y - 0.058 - 0.112 * long, 0.05),
                            0.0,
                            0.0,
                        ),
                    ];
                    a.sweep(&path, 4, PI / 4.0, Vec3::X, false, SKIN);
                }
                let thumb = [
                    (Vec3::new(-sx * 0.026, y - 0.018, 0.0), 0.01, 0.01),
                    (Vec3::new(-sx * 0.058, y - 0.052, 0.01), 0.0085, 0.0085),
                    (Vec3::new(-sx * 0.07, y - 0.09, 0.034), 0.0, 0.0),
                ];
                a.sweep(&thumb, 4, PI / 4.0, Vec3::Z, false, SKIN);
            },
        )
    });
}

/// How far below the wrist the crozier passes through the hand.
const PALM: f32 = 0.05;

/// The crozier in the right hand, in the forearm's frame: a black staff
/// shod in gilt, a knop, and a gilt crook curling round a stone lit cold.
fn crozier(art: &mut Art, l: f32) {
    let grip = Vec3::new(0.0, -l - PALM, 0.0);
    let at = |t: f32| grip + CROZIER * t;
    let (butt, neck) = (at(-CROZIER_BUTT), at(0.33));
    art.smooth(60.0, |a| {
        a.wrapped(L, skin::STAFF, butt, neck, Vec3::NEG_Z, TAU, |a| {
            a.lathe(
                along(butt, neck, 1.0, 1.0),
                &[
                    (0.0, 0.006),
                    (0.035, 0.0165),
                    (0.09, 0.0145),
                    (0.55, 0.0135),
                    (1.0, 0.0135),
                ],
                6,
                PI / 6.0,
                SKIN,
            );
        });
        fill(a, L, skin::GILT, at(0.42), 0.17, |a| {
            // The knop.
            a.lathe(
                along(at(0.3), at(0.385), 1.0, 1.0),
                &[
                    (0.0, 0.016),
                    (0.2, 0.024),
                    (0.5, 0.036),
                    (0.8, 0.024),
                    (1.0, 0.015),
                ],
                6,
                PI / 6.0,
                SKIN,
            );
            // The crook, over and away from the body and round in on
            // itself, drawing finer as it goes.
            let out = (Vec3::X - CROZIER * CROZIER.x).normalize();
            let hub = at(0.45) + out * 0.072;
            let mut path = vec![(at(0.375), 0.0135, 0.0135)];
            for k in 0..9 {
                let turn = k as f32 * 0.68;
                let r = 0.072 - 0.0052 * k as f32;
                let thick = 0.0145 - 0.0009 * k as f32;
                let p = hub - out * (r * turn.cos()) + CROZIER * (r * turn.sin());
                path.push((p, thick, thick));
            }
            a.sweep(&path, 5, 0.0, CROZIER.cross(out), true, SKIN);
        });
    });
    // The stone, hung in the curl.
    let out = (Vec3::X - CROZIER * CROZIER.x).normalize();
    let hub = at(0.452) + out * 0.074;
    art.ball(hub, Vec3::splat(0.022), 6, 3, GLOW);
}

/// Which way the crozier runs from the right hand, in the forearm's frame:
/// forward of it by nearly a right angle, so that it stands upright before
/// the body with the forearm held out.
const CROZIER: Vec3 = Vec3::new(0.2, -0.1665, -0.9655);
/// How much of it is below the hand.
const CROZIER_BUTT: f32 = 0.72;
/// How much bigger its skull is than a skeleton's own size.
const SKULL_SIZE: f32 = 1.22;

/// The abbot's joints, as modelled: the standing pose with its arms in by
/// its sides, the crozier upright before its right shoulder, the left hand
/// half raised.
pub(super) const BONE_ABBOT: Joints = Joints {
    neck: Vec3::new(0.0, 1.075, -0.02),
    waist: Vec3::new(0.0, 0.74, 0.02),
    arms: [
        [
            Vec3::new(0.185, 0.97, 0.01),
            Vec3::new(0.185, 0.725, -0.0397),
            Vec3::new(0.185, 0.7572, -0.2876),
        ],
        [
            Vec3::new(-0.185, 0.97, 0.01),
            Vec3::new(-0.185, 0.7352, -0.0757),
            Vec3::new(-0.185, 0.6563, -0.313),
        ],
    ],
    legs: None,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{anim, combat::EnemyKind};

    const KIND: EnemyKind = EnemyKind::BoneAbbot;

    /// The crozier's stone and its foot, posed by `name`.
    fn crozier_in(name: &str) -> (Vec3, Vec3) {
        let pose = anim::named(KIND, name).unwrap();
        let moved = anim::part_transforms(&BONE_ABBOT, &pose)[part::forearm(part::RIGHT)];
        let [_, elbow, wrist] = BONE_ABBOT.arms[part::RIGHT];
        let turn = Quat::from_rotation_arc(Vec3::NEG_Y, (wrist - elbow).normalize());
        let grip = Vec3::new(0.0, -elbow.distance(wrist) - PALM, 0.0);
        let at = |t: f32| moved.transform_point3(elbow + turn * (grip + CROZIER * t));
        (at(0.45), at(-CROZIER_BUTT))
    }

    fn wrists_in(name: &str) -> [Vec3; 2] {
        let pose = anim::named(KIND, name).unwrap();
        let moved = anim::part_transforms(&BONE_ABBOT, &pose);
        [part::RIGHT, part::LEFT]
            .map(|s| moved[part::forearm(s)].transform_point3(BONE_ABBOT.arms[s][2]))
    }

    #[test]
    fn its_crozier_stands_upright_and_its_foot_never_goes_through_the_floor() {
        let (stone, foot) = crozier_in("stand");
        assert!(foot.y < 0.1, "{foot}");
        assert!(stone.y - foot.y > 1.1, "{stone} {foot}");
        for name in anim::POSE_NAMES.iter().filter(|n| !n.starts_with('d')) {
            let (stone, foot) = crozier_in(name);
            assert!(foot.y > 0.0 && stone.y > 0.0, "{name}: {stone} {foot}");
        }
    }

    #[test]
    fn a_spell_is_raised_upright_then_thrust_out_ahead() {
        let (rest, _) = crozier_in("stand");
        let (up, foot) = crozier_in("spell-up");
        assert!(up.y > rest.y + 0.15 && up.y > foot.y + 1.0, "{up} {foot}");
        // Under the ceiling, where its light can be seen.
        assert!(up.y < 1.47, "{up}");
        let (out, _) = crozier_in("spell");
        assert!(out.z < up.z - 0.6 && out.y < up.y - 0.3, "{out}");
        // An ordinary blow is drawn back level, out to its side.
        let (back, foot) = crozier_in("windup");
        assert!((back.y - foot.y).abs() < 0.5 && back.z > 0.2, "{back}");
    }

    #[test]
    fn a_summons_lifts_both_arms_wide_and_drops_them() {
        let shoulder = BONE_ABBOT.arms[0][0].y;
        let ([r, l], [r1, l1]) = (wrists_in("summons-up"), wrists_in("summons"));
        assert!(r.y > shoulder + 0.1 && l.y > shoulder + 0.1, "{r} {l}");
        assert!(r.x - l.x > 0.75, "{r} {l}");
        assert!(r1.y < r.y - 0.3 && l1.y < l.y - 0.3, "{r1} {l1}");
        let [_, other] = wrists_in("spell-up");
        assert!(other.y < l.y - 0.3, "a spell raises only the crozier");
    }

    #[test]
    fn it_is_mitred_and_its_eyes_and_crozier_are_lit_cold() {
        let parts = build_parts(Model::BoneAbbot, false).unwrap();
        for i in [part::HEAD, part::forearm(part::RIGHT)] {
            let lit = parts[i].vertices.iter().filter(|v| v.layer == layer::PLAIN);
            assert!(lit.clone().count() >= 8);
            assert!(lit.clone().all(|v| v.tint[2] > 2.0 * v.tint[0]));
        }
        let head = &parts[part::HEAD];
        let top = head.vertices.iter().map(|v| v.position[1]);
        let top = top.fold(0.0, f32::max);
        assert!(top > BONE_ABBOT.neck.y + 0.35, "{top}");
        // Cleft: its sides stand well below its peaks.
        let sides = head
            .vertices
            .iter()
            .filter(|v| v.position[0].abs() > 0.09 && v.layer == L);
        let sides = sides.map(|v| v.position[1]).fold(0.0, f32::max);
        assert!(sides < top - 0.12, "{sides}");
        // The alb reaches the floor.
        let floor = parts[part::TORSO].vertices.iter();
        assert!(floor.filter(|v| v.position[1] < 0.01).count() >= 8);
    }

    #[test]
    fn it_wears_its_skin_and_fits_its_budget() {
        let m = build(Model::BoneAbbot);
        // All but its skull, which is a skeleton's.
        let on_skin = m
            .vertices
            .iter()
            .filter(|v| matches!(v.layer, L | layer::SKIN_SKELETON))
            .count();
        assert!(on_skin * 10 > m.vertices.len() * 9);
        let tris = m.indices.len() / 3;
        assert!((1200..=1990).contains(&tris), "{tris}");
    }
}
