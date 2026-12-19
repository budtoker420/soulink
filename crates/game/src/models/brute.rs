//! The brute: a layer's sub-boss. Also the modelling tools the two bosses
//! share.
//!
//! The big shapes are modelled and rounded off; everything else (the face,
//! muscle, straps, rivets, fur, blood) is painted on its skin
//! (`textures::brute`). Each limb is built in its own frame (see [`hung`]),
//! so the animation poses exactly what was built.

use super::*;
use crate::textures::brute as skin;

/// The brute's skin, untinted: the picture carries the colour.
const SKIN: Mat = Mat::new(layer::SKIN_BRUTE, 1.0, 1.0, 1.0);
const L: u32 = layer::SKIN_BRUTE;

// ---------------------------------------------------------------------------
// Tools for building the bosses.

/// Runs `f` in a limb's own frame (its joint at the origin, the limb
/// hanging straight down -Y, its front -Z) and sets what it built at
/// `joint`, turned by the least turn that runs it along `dir`. That is the
/// turn the animation undoes before it poses a limb, so a limb built this
/// way is posed exactly as it was built in its frame, whatever the joints.
pub(super) fn hung(art: &mut Art, joint: Vec3, dir: Vec3, f: impl FnOnce(&mut Art)) {
    let q = Quat::from_rotation_arc(Vec3::NEG_Y, dir.normalize());
    art.transformed(Affine3A::from_rotation_translation(q, joint), f);
}

/// A point on the ring round the upright axis through `c` with radii `rx`
/// and `rz`, `a` round from the front (-Z) towards +X; `square` below 1
/// squares the ring off.
pub(super) fn ring_point(c: Vec3, rx: f32, rz: f32, a: f32, square: f32) -> Vec3 {
    let bend = |v: f32| v.signum() * v.abs().powf(square);
    let (s, co) = a.sin_cos();
    c + Vec3::new(rx * bend(s), 0.0, -rz * bend(co))
}

/// A body round upright axes: rings of (centre, radius x, radius z) listed
/// bottom to top, joined over the angles `arc` (0 the front, -Z, and a
/// quarter turn +X) in `segments` pieces. `square` below 1 squares the
/// rings off; `hem` (one entry per point, or empty) lifts the bottom ring
/// point by point for a ragged edge. Faces outwards; an arc running
/// backwards faces in. The ends are open (see [`lid`]).
pub(super) fn hull(
    art: &mut Art,
    rings: &[(Vec3, f32, f32)],
    (a0, a1): (f32, f32),
    segments: usize,
    square: f32,
    hem: &[f32],
    m: Mat,
) {
    let grid: Vec<Vec<Vec3>> = rings
        .iter()
        .enumerate()
        .map(|(i, &(c, rx, rz))| {
            (0..=segments)
                .map(|k| {
                    let a = a0 + (a1 - a0) * k as f32 / segments as f32;
                    let lift = if i == 0 && !hem.is_empty() {
                        hem[k % hem.len()]
                    } else {
                        0.0
                    };
                    ring_point(c, rx, rz, a, square) + Vec3::Y * lift
                })
                .collect()
        })
        .collect();
    for pair in grid.windows(2) {
        let (lo, hi) = (&pair[0], &pair[1]);
        for k in 0..segments {
            art.quad([lo[k + 1], lo[k], hi[k], hi[k + 1]], m);
        }
    }
}

/// Closes a ring of a [`hull`] with a fan to `apex`: a cap facing up if
/// `up`, else down.
#[allow(clippy::too_many_arguments)]
pub(super) fn lid(
    art: &mut Art,
    (c, rx, rz): (Vec3, f32, f32),
    (a0, a1): (f32, f32),
    segments: usize,
    square: f32,
    apex: Vec3,
    up: bool,
    m: Mat,
) {
    let at = |k: usize| {
        let a = a0 + (a1 - a0) * k as f32 / segments as f32;
        ring_point(c, rx, rz, a, square)
    };
    for k in 0..segments {
        let (p, q) = (at(k), at(k + 1));
        if up {
            art.tri(apex, q, p, m);
        } else {
            art.tri(apex, p, q, m);
        }
    }
}

/// Wraps `rect` of `layer` round what `f` builds on the model's right
/// (+X) side over the angles `arc` from the front (as for [`hull`]),
/// between heights `y0` (the patch's bottom) and `y1`, about the upright
/// axis through z = `z`: the patch's left edge at the back end of the arc
/// and its right edge at the front. Mirror what it builds for the left
/// side, and paint the patch as the right half seen from the right.
#[allow(clippy::too_many_arguments)]
pub(super) fn half_wrapped(
    art: &mut Art,
    layer: u32,
    rect: Rect,
    (y0, y1): (f32, f32),
    z: f32,
    (a0, a1): (f32, f32),
    f: impl FnOnce(&mut Art),
) {
    let mid = (a0 + a1) / 2.0;
    let front = Vec3::new(mid.sin(), 0.0, -mid.cos());
    art.wrapped(
        layer,
        rect,
        Vec3::new(0.0, y0, z),
        Vec3::new(0.0, y1, z),
        front,
        a1 - a0,
        f,
    );
}

/// Lays a patch that is all one finish (iron, brass, bone) over what `f`
/// builds, squarely across a box `size` wide round `centre`.
pub(super) fn fill(
    art: &mut Art,
    layer: u32,
    rect: Rect,
    centre: Vec3,
    size: f32,
    f: impl FnOnce(&mut Art),
) {
    art.projected(
        layer,
        rect,
        centre + Vec3::new(size / 2.0, size / 2.0, 0.0),
        Vec3::new(-size, 0.0, 0.0),
        Vec3::new(0.0, -size, 0.0),
        f,
    );
}

/// +1 for the right side, -1 for the left.
pub(super) fn side_sign(side: usize) -> f32 {
    if side == part::RIGHT { 1.0 } else { -1.0 }
}

/// The turn the animation gives a limb in a creature's standing pose:
/// `out` to the side and `angle` forward of hanging straight down.
pub(super) fn stance(side: usize, out: f32, angle: f32) -> Quat {
    Quat::from_rotation_z(side_sign(side) * out) * Quat::from_rotation_x(angle)
}

// ---------------------------------------------------------------------------
// The brute.

/// An armoured brute in a wide stance, a spiked club raised in its right
/// fist: a tusked, scowling half-giant in a riveted breastplate over
/// leather, a fur mantle and heavy iron pauldrons, bare-armed, a kilt of
/// leather strips over quilted breeches, greaves and heavy boots.
pub(super) fn brute(art: &mut Art) {
    trunk(art);
    head(art);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
    }
}

/// The trunk, breastplate, fur collar, pauldrons, belt and kilt.
fn trunk(art: &mut Art) {
    let dark = Mat::new(layer::LEATHER, 0.3, 0.27, 0.24);
    let iron_in = Mat::new(layer::IRON, 0.35, 0.34, 0.34);
    // A chest broader and deeper than the waist, and a gut hanging over
    // the belt.
    let rings = [
        (Vec3::new(0.0, 0.5, 0.03), 0.19, 0.15),
        (Vec3::new(0.0, 0.66, 0.02), 0.2, 0.16),
        (Vec3::new(0.0, 0.74, 0.0), 0.2, 0.175),
        (Vec3::new(0.0, 0.8, -0.015), 0.208, 0.19),
        (Vec3::new(0.0, 0.88, -0.01), 0.236, 0.2),
        (Vec3::new(0.0, 0.95, 0.0), 0.258, 0.205),
        (Vec3::new(0.0, 1.0, 0.01), 0.245, 0.185),
        (Vec3::new(0.0, 1.05, 0.02), 0.15, 0.12),
        (Vec3::new(0.0, 1.09, 0.01), 0.085, 0.08),
    ];
    art.smooth(70.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::TORSO, (0.5, 1.09), 0.02, (0.0, PI), |a| {
                hull(a, &rings, (0.0, PI), 6, 0.85, &[], SKIN);
            });
            lid(
                a,
                rings[0],
                (0.0, PI),
                6,
                0.85,
                Vec3::new(0.0, 0.5, 0.03),
                false,
                dark,
            );
        })
    });

    // The breastplate: a bowl over the chest with a keel down its middle,
    // standing a finger's width off it.
    art.smooth(30.0, |a| {
        a.projected(
            L,
            skin::PLATE,
            Vec3::new(0.26, 1.01, 0.0),
            Vec3::new(-0.52, 0.0, 0.0),
            Vec3::new(0.0, -0.22, 0.0),
            |a| a.mirrored(breastplate),
        )
    });

    // A ragged fur collar round the neck and over the shoulders, tufted at
    // its edge and dropping low behind.
    art.smooth(80.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::FUR, (0.9, 1.12), 0.025, (0.0, PI), |a| {
                collar(a);
            });
        })
    });
    // Its tufts left faceted, so they stand out as spiky clumps.
    art.mirrored(|a| {
        half_wrapped(a, L, skin::FUR, (0.9, 1.12), 0.025, (0.0, PI), tufts);
    });

    // Dark iron pauldrons: a fluted dome over two lames.
    art.mirrored(|a| {
        let base = Vec3::new(0.29, 0.985, 0.01);
        let top = base + Vec3::new(0.42, 0.9, 0.0).normalize() * 0.14;
        a.smooth(50.0, |a| {
            a.wrapped(L, skin::PAULDRON, base, top, Vec3::NEG_Z, TAU, |a| {
                a.lathe(
                    along(base, top, 1.0, 1.12),
                    &[(0.0, 0.15), (0.45, 0.135), (0.8, 0.085), (1.0, 0.0)],
                    8,
                    PI / 8.0,
                    SKIN,
                );
            })
        });
        for (y, grow) in [(0.95, 0.0), (0.89, 0.01)] {
            let lame = [
                (Vec3::new(0.305, y - 0.08, 0.01), 0.137 + grow, 0.152 + grow),
                (Vec3::new(0.295, y, 0.01), 0.125 + grow, 0.14 + grow),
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
                hull(a, &lame, (arc.1, arc.0), 4, 1.0, &[], iron_in);
            });
        }
    });

    // A broad belt under the gut, with a brass buckle.
    let belt = [
        (Vec3::new(0.0, 0.69, 0.006), 0.213, 0.183),
        (Vec3::new(0.0, 0.77, -0.006), 0.219, 0.191),
    ];
    art.smooth(70.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::BELT, (0.69, 0.77), 0.0, (0.0, PI), |a| {
                hull(a, &belt, (0.0, PI), 6, 0.85, &[], SKIN);
            })
        })
    });
    let buckle = Vec3::new(0.0, 0.728, -0.19);
    fill(art, L, skin::BRASS, buckle, 0.08, |a| {
        a.cuboid(buckle, Vec3::new(0.036, 0.032, 0.01), SKIN);
    });

    // A kilt of leather strips to mid-thigh, ragged, its inside dark.
    let kilt = [
        (Vec3::new(0.0, 0.48, 0.02), 0.252, 0.212),
        (Vec3::new(0.0, 0.6, 0.015), 0.236, 0.196),
        (Vec3::new(0.0, 0.71, 0.008), 0.212, 0.182),
    ];
    let hem = [0.0, 0.035, 0.01, 0.045, 0.0, 0.03, 0.05];
    art.smooth(60.0, |a| {
        a.mirrored(|a| {
            half_wrapped(a, L, skin::KILT, (0.47, 0.71), 0.015, (0.0, PI), |a| {
                hull(a, &kilt, (0.0, PI), 6, 1.0, &hem, SKIN);
            });
            let inside: Vec<(Vec3, f32, f32)> = kilt[..2]
                .iter()
                .map(|&(c, rx, rz)| (c, rx - 0.004, rz - 0.004))
                .collect();
            let hem_back: Vec<f32> = hem.iter().rev().copied().collect();
            hull(a, &inside, (PI, 0.0), 6, 1.0, &hem_back, dark);
        })
    });
}

/// The right half of the breastplate: rings of (centre, radius x, radius
/// z, how far the keel stands out), bottom to top.
fn breastplate(art: &mut Art) {
    const SEGMENTS: usize = 5;
    const ARC: f32 = 1.2;
    // Narrowing from the chest to the waist and bulging forward more than
    // sideways, its lower edge curving up from the middle over the gut.
    let rings = [
        (Vec3::new(0.0, 0.8, -0.015), 0.234, 0.224, 0.008),
        (Vec3::new(0.0, 0.87, -0.012), 0.25, 0.233, 0.02),
        (Vec3::new(0.0, 0.94, 0.0), 0.27, 0.23, 0.024),
        (Vec3::new(0.0, 1.01, 0.012), 0.257, 0.205, 0.012),
    ];
    let grid: Vec<Vec<Vec3>> = rings
        .iter()
        .enumerate()
        .map(|(i, &(c, rx, rz, keel))| {
            (0..=SEGMENTS)
                .map(|k| {
                    let a = ARC * k as f32 / SEGMENTS as f32;
                    let ridge = (1.0 - a / 0.5).max(0.0);
                    let curve = if i == 0 {
                        0.06 * (a / ARC).powi(2)
                    } else {
                        0.0
                    };
                    ring_point(c, rx, rz, a, 0.85) - Vec3::Z * (keel * ridge) + Vec3::Y * curve
                })
                .collect()
        })
        .collect();
    for pair in grid.windows(2) {
        for k in 0..SEGMENTS {
            art.quad(
                [pair[0][k + 1], pair[0][k], pair[1][k], pair[1][k + 1]],
                SKIN,
            );
        }
    }
}

/// The right half of the fur collar: tufts stand out round its shoulder
/// ring and hang ragged at its edge.
fn collar(art: &mut Art) {
    const SEGMENTS: usize = 7;
    let rings = [
        (Vec3::new(0.0, 0.93, 0.03), 0.29, 0.245),
        (Vec3::new(0.0, 1.0, 0.025), 0.285, 0.235),
        (Vec3::new(0.0, 1.075, 0.025), 0.18, 0.165),
        (Vec3::new(0.0, 1.12, 0.025), 0.105, 0.1),
    ];
    // The front of the collar sits high over the breastplate; behind, it
    // hangs low in tatters.
    let hem = [0.075, 0.06, 0.02, 0.045, 0.0, 0.035, 0.0, 0.02];
    let tuft = [0.0, 0.07, 0.0, 0.09, 0.01, 0.08, 0.0, 0.06];
    let grid: Vec<Vec<Vec3>> = rings
        .iter()
        .enumerate()
        .map(|(i, &(c, rx, rz))| {
            (0..=SEGMENTS)
                .map(|k| {
                    let a = PI * k as f32 / SEGMENTS as f32;
                    let grow = match i {
                        0 => 1.0 + 0.5 * tuft[k],
                        1 => 1.0 + tuft[k],
                        _ => 1.0,
                    };
                    let lift = if i == 0 { hem[k] } else { 0.0 };
                    ring_point(c, rx * grow, rz * grow, a, 0.9) + Vec3::Y * lift
                })
                .collect()
        })
        .collect();
    for pair in grid.windows(2) {
        for k in 0..SEGMENTS {
            art.quad(
                [pair[0][k + 1], pair[0][k], pair[1][k], pair[1][k + 1]],
                SKIN,
            );
        }
    }
}

/// Clumps of fur of mixed length sticking out past the collar's shoulder
/// line and its ragged edge, so its outline is broken.
fn tufts(art: &mut Art) {
    const LENGTH: [f32; 10] = [0.07, 0.12, 0.08, 0.13, 0.06, 0.11, 0.09, 0.125, 0.065, 0.1];
    for (i, length) in LENGTH.into_iter().enumerate() {
        let a = 0.25 + (PI - 0.35) * i as f32 / (LENGTH.len() - 1) as f32;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let (base, dir) = if i % 2 == 0 {
            // Off the shoulder line, sticking out.
            (
                ring_point(Vec3::new(0.0, 1.0, 0.025), 0.27, 0.22, a, 0.9),
                out + Vec3::Y * 0.25,
            )
        } else {
            // Off the edge, hanging out and down.
            (
                ring_point(Vec3::new(0.0, 0.95, 0.03), 0.275, 0.23, a, 0.9),
                out * 0.8 - Vec3::Y * 0.6,
            )
        };
        art.cone(base, base + dir.normalize() * length, 0.034, 3, SKIN);
    }
}

/// The head: a heavy tusked face under an iron half-helm with a nasal.
fn head(art: &mut Art) {
    // Heavy on its thick neck: built at a man's size, then scaled up.
    art.part(part::HEAD, |a| {
        a.scaled(HEAD_PIVOT, HEAD_SCALE, head_at_rest);
    });
}

/// The head before it is scaled up.
fn head_at_rest(a: &mut Art) {
    {
        let rings = [
            (Vec3::new(0.0, 1.03, -0.005), 0.075, 0.075),
            (Vec3::new(0.0, 1.07, -0.032), 0.092, 0.09),
            (Vec3::new(0.0, 1.11, -0.036), 0.095, 0.096),
            (Vec3::new(0.0, 1.145, -0.03), 0.092, 0.094),
            (Vec3::new(0.0, 1.17, -0.028), 0.09, 0.093),
            (Vec3::new(0.0, 1.195, -0.032), 0.09, 0.1),
            (Vec3::new(0.0, 1.235, -0.02), 0.085, 0.09),
        ];
        let round = (-PI, PI);
        a.smooth(65.0, |a| {
            a.wrapped(
                L,
                skin::FACE,
                Vec3::new(0.0, 1.03, -0.02),
                Vec3::new(0.0, 1.3, -0.02),
                Vec3::NEG_Z,
                TAU,
                |a| {
                    hull(a, &rings, round, 10, 0.95, &[], SKIN);
                    lid(
                        a,
                        rings[6],
                        round,
                        10,
                        0.95,
                        Vec3::new(0.0, 1.27, -0.015),
                        true,
                        SKIN,
                    );
                    // A broad, broken nose.
                    a.smooth(110.0, |a| {
                        a.beam(
                            Vec3::new(0.0, 1.167, -0.11),
                            Vec3::new(0.0, 1.148, -0.152),
                            Vec2::new(0.017, 0.028),
                            Vec2::new(0.012, 0.01),
                            SKIN,
                        );
                    });
                },
            )
        });
        // Tusks jutting up from the lower jaw.
        fill(a, L, skin::TUSK, Vec3::new(0.0, 1.115, -0.13), 0.05, |a| {
            a.mirrored(|a| {
                a.cone(
                    Vec3::new(0.03, 1.096, -0.112),
                    Vec3::new(0.038, 1.134, -0.142),
                    0.009,
                    4,
                    SKIN,
                );
            })
        });
        // The half-helm, and its nasal down the bridge of the nose.
        let helm = [
            (Vec3::new(0.0, 1.19, -0.026), 0.099, 0.109),
            (Vec3::new(0.0, 1.245, -0.02), 0.095, 0.103),
            (Vec3::new(0.0, 1.29, -0.012), 0.074, 0.08),
            (Vec3::new(0.0, 1.312, -0.008), 0.04, 0.044),
        ];
        a.smooth(55.0, |a| {
            a.wrapped(
                L,
                skin::HELM,
                Vec3::new(0.0, 1.19, -0.02),
                Vec3::new(0.0, 1.325, -0.015),
                Vec3::NEG_Z,
                TAU,
                |a| {
                    hull(a, &helm, round, 10, 0.95, &[], SKIN);
                    lid(
                        a,
                        helm[3],
                        round,
                        10,
                        0.95,
                        Vec3::new(0.0, 1.324, -0.006),
                        true,
                        SKIN,
                    );
                },
            )
        });
        fill(a, L, skin::IRON, Vec3::new(0.0, 1.18, -0.145), 0.06, |a| {
            a.beam(
                Vec3::new(0.0, 1.2, -0.137),
                Vec3::new(0.0, 1.153, -0.157),
                Vec2::new(0.012, 0.005),
                Vec2::new(0.009, 0.005),
                SKIN,
            );
        });
    }
}

/// An arm: a bare, heavy upper arm; a forearm in a leather bracer; a fist
/// bound in leather; and in the right fist, the club.
fn arm(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [shoulder, elbow, wrist] = BRUTE.arms[side];
    art.part(part::arm(side), |a| {
        hung(a, shoulder, elbow - shoulder, |a| {
            let rings = [
                (Vec3::new(0.0, -0.275, 0.0), 0.063, 0.067),
                (Vec3::new(0.0, -0.13, -0.01), 0.08, 0.09),
                (Vec3::new(sx * 0.008, -0.03, 0.0), 0.092, 0.088),
                (Vec3::new(0.0, 0.04, 0.0), 0.072, 0.07),
            ];
            a.smooth(75.0, |a| {
                a.wrapped(
                    L,
                    skin::ARM,
                    Vec3::new(0.0, -0.27, 0.0),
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
                            Vec3::new(0.0, 0.07, 0.0),
                            true,
                            SKIN,
                        );
                        lid(
                            a,
                            rings[0],
                            round,
                            8,
                            1.0,
                            Vec3::new(0.0, -0.29, 0.0),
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
                (Vec3::new(0.0, -l - 0.015, 0.0), 0.047, 0.053),
                (Vec3::new(0.0, -l + 0.03, 0.0), 0.058, 0.064),
                (Vec3::new(0.0, -0.12, 0.0), 0.071, 0.076),
                (Vec3::new(0.0, -0.01, 0.008), 0.073, 0.072),
                (Vec3::new(0.0, 0.035, 0.01), 0.054, 0.054),
            ];
            a.smooth(75.0, |a| {
                a.wrapped(
                    L,
                    skin::FOREARM,
                    Vec3::new(0.0, -0.235, 0.0),
                    Vec3::new(0.0, 0.06, 0.0),
                    Vec3::NEG_Z,
                    sx * TAU,
                    |a| {
                        let round = (-PI, PI);
                        hull(a, &rings, round, 8, 1.0, &[], SKIN);
                        lid(
                            a,
                            rings[4],
                            round,
                            8,
                            1.0,
                            Vec3::new(0.0, 0.06, 0.01),
                            true,
                            SKIN,
                        );
                    },
                )
            });
            fist(a, sx, l);
            if side == part::RIGHT {
                club(a, l);
            }
        });
    });
}

/// A clenched fist below the wrist at `(0, -l, 0)` in the forearm's frame.
fn fist(art: &mut Art, sx: f32, l: f32) {
    let y = -l;
    let rings = [
        (Vec3::new(0.0, y - 0.125, -0.008), 0.032, 0.04),
        (Vec3::new(0.0, y - 0.105, -0.008), 0.044, 0.058),
        (Vec3::new(0.0, y - 0.05, 0.0), 0.046, 0.06),
        (Vec3::new(0.0, y - 0.005, 0.005), 0.042, 0.052),
    ];
    art.smooth(70.0, |a| {
        a.wrapped(
            L,
            skin::FIST,
            Vec3::new(0.0, y - 0.13, 0.0),
            Vec3::new(0.0, y, 0.0),
            Vec3::NEG_Z,
            sx * TAU,
            |a| {
                let round = (-PI, PI);
                hull(a, &rings, round, 6, 0.75, &[], SKIN);
                lid(
                    a,
                    rings[0],
                    round,
                    6,
                    0.75,
                    Vec3::new(0.0, y - 0.132, -0.008),
                    false,
                    SKIN,
                );
                // The thumb, folded over the front of the fingers.
                a.limb(
                    Vec3::new(-sx * 0.03, y - 0.03, -0.045),
                    Vec3::new(-sx * 0.01, y - 0.078, -0.066),
                    0.018,
                    0.014,
                    5,
                    SKIN,
                );
            },
        )
    });
}

/// The club in the right fist, in the forearm's frame: a haft bound for
/// the grip, swelling to a gnarled, iron-banded and spiked head.
fn club(art: &mut Art, l: f32) {
    let grip = Vec3::new(0.0, -l - 0.065, -0.005);
    // Cocked forward of the forearm, so it stands up from the shoulder as
    // the brute waits and lies level as the blow lands (see `CLUB`).
    let dir = CLUB.normalize();
    let (butt, top) = (grip - dir * 0.12, grip + dir * 0.44);
    let at = |t: f32| butt + (top - butt) * t;
    art.smooth(70.0, |a| {
        a.wrapped(L, skin::HAFT, butt, at(0.7), Vec3::NEG_Z, TAU, |a| {
            a.lathe(
                along(butt, at(0.7), 1.0, 1.0),
                &[
                    (0.0, 0.03),
                    (0.05, 0.036),
                    (0.1, 0.028),
                    (0.85, 0.033),
                    (1.0, 0.04),
                ],
                6,
                PI / 6.0,
                SKIN,
            );
        })
    });
    let head = |t: f32| at(0.6) + (top - at(0.6)) * t;
    let profile = [
        (0.0, 0.04),
        (0.12, 0.066),
        (0.4, 0.085),
        (0.75, 0.082),
        (0.93, 0.058),
        (1.0, 0.03),
    ];
    art.smooth(60.0, |a| {
        a.wrapped(L, skin::CLUB, at(0.6), top, Vec3::NEG_Z, TAU, |a| {
            a.lathe(along(at(0.6), top, 1.0, 1.0), &profile, 8, PI / 8.0, SKIN);
        })
    });
    // Iron bands, and spikes between and above them.
    fill(art, L, skin::IRON, head(0.5), 0.2, |a| {
        for (t, r) in [(0.22, 0.081), (0.68, 0.09)] {
            a.revolve(
                along(head(t), head(t + 0.1), 1.0, 1.0),
                &[(0.0, r), (1.0, r)],
                8,
                PI / 8.0,
                false,
                SKIN,
            );
        }
        let frame = along(butt, top, 1.0, 1.0);
        let (ax, az) = (
            frame.transform_vector3(Vec3::X).normalize(),
            frame.transform_vector3(Vec3::Z).normalize(),
        );
        for (t, turn, r) in [
            (0.45, 0.0, 0.075),
            (0.45, 2.1, 0.075),
            (0.45, 4.2, 0.075),
            (0.88, 1.05, 0.055),
            (0.88, 3.15, 0.055),
            (0.88, 5.25, 0.055),
        ] {
            let out = ax * f32::sin(turn) - az * f32::cos(turn);
            let base = head(t) + out * r;
            a.cone(base, base + out * 0.065, 0.016, 4, SKIN);
        }
        a.cone(top - dir * 0.01, top + dir * 0.05, 0.018, 4, SKIN);
    });
}

/// A leg: a quilted thigh; a shin in an iron greave with a knee cop; a
/// heavy boot with a fur cuff.
fn leg(art: &mut Art, side: usize) {
    let sx = side_sign(side);
    let [hip, knee, ankle] = BRUTE.legs.expect("the brute has legs")[side];
    art.part(part::thigh(side), |a| {
        hung(a, hip, knee - hip, |a| {
            let l = knee.distance(hip);
            let rings = [
                (Vec3::new(0.0, -l - 0.025, 0.0), 0.07, 0.074),
                (Vec3::new(0.0, -0.15, -0.008), 0.093, 0.099),
                (Vec3::new(sx * 0.005, -0.035, 0.0), 0.1, 0.1),
                (Vec3::new(0.0, 0.045, 0.01), 0.085, 0.09),
            ];
            a.smooth(75.0, |a| {
                a.wrapped(
                    L,
                    skin::THIGH,
                    Vec3::new(0.0, -l - 0.025, 0.0),
                    Vec3::new(0.0, 0.06, 0.0),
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
                            Vec3::new(0.0, 0.08, 0.01),
                            true,
                            SKIN,
                        );
                    },
                )
            });
        });
    });
    art.part(part::shin(side), |a| {
        hung(a, knee, ankle - knee, |a| {
            let l = ankle.distance(knee);
            let rings = [
                (Vec3::new(0.0, -l - 0.01, 0.004), 0.058, 0.062),
                (Vec3::new(0.0, -0.17, 0.012), 0.07, 0.08),
                (Vec3::new(0.0, -0.08, 0.014), 0.078, 0.088),
                (Vec3::new(0.0, 0.04, 0.0), 0.066, 0.068),
            ];
            a.smooth(75.0, |a| {
                a.wrapped(
                    L,
                    skin::SHIN,
                    Vec3::new(0.0, -l, 0.0),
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
                            Vec3::new(0.0, 0.065, 0.0),
                            true,
                            SKIN,
                        );
                    },
                )
            });
            // The knee cop.
            a.smooth(60.0, |a| {
                fill(a, L, skin::IRON, Vec3::new(0.0, 0.0, -0.07), 0.1, |a| {
                    a.lathe(
                        along(
                            Vec3::new(0.0, 0.005, -0.045),
                            Vec3::new(0.0, 0.0, -0.1),
                            1.0,
                            1.0,
                        ),
                        &[(0.0, 0.055), (0.55, 0.045), (1.0, 0.0)],
                        6,
                        PI / 6.0,
                        SKIN,
                    );
                })
            });
            // The boot, built level as the brute stands (its leg splayed
            // out and back a little) so its sole lies flat on the floor.
            let ankle_at = Vec3::new(0.0, -l, 0.0);
            let level = stance(side, BRUTE_LEG_OUT, BRUTE_SHIN).inverse();
            let xf = Affine3A::from_translation(ankle_at)
                * Affine3A::from_quat(level)
                * Affine3A::from_translation(-ankle_at);
            a.transformed(xf, |a| boot(a, sx, -l - ankle.y));
        });
    });
}

/// A boot whose sole is at height `ground` in the shin's frame.
fn boot(art: &mut Art, sx: f32, ground: f32) {
    let g = ground;
    let path = [
        (Vec3::new(0.0, g + 0.04, 0.065), 0.05, 0.038),
        (Vec3::new(0.0, g + 0.05, 0.0), 0.064, 0.05),
        (Vec3::new(0.0, g + 0.032, -0.085), 0.064, 0.032),
        (Vec3::new(0.0, g + 0.022, -0.16), 0.05, 0.022),
    ];
    art.smooth(70.0, |a| {
        a.wrapped(
            L,
            skin::BOOT,
            path[0].0,
            path[3].0 - Vec3::Z * 0.025,
            Vec3::Y,
            sx * TAU,
            |a| a.sweep(&path, 6, PI / 6.0, Vec3::Y, true, SKIN),
        )
    });
    // A ragged fur cuff round the top of the boot.
    let top = g + 0.077;
    let cuff = [
        (Vec3::new(0.0, top - 0.04, 0.005), 0.074, 0.078),
        (Vec3::new(0.0, top + 0.03, 0.008), 0.08, 0.086),
    ];
    art.smooth(80.0, |a| {
        a.wrapped(
            L,
            skin::FUR,
            cuff[0].0,
            cuff[1].0,
            Vec3::NEG_Z,
            sx * TAU,
            |a| {
                hull(
                    a,
                    &cuff,
                    (-PI, PI),
                    8,
                    1.0,
                    &[0.0, 0.012, 0.0, 0.016, 0.004, 0.014, 0.0, 0.01, 0.0],
                    SKIN,
                )
            },
        )
    });
}

/// Where the head is scaled up about, and by how much.
const HEAD_PIVOT: Vec3 = Vec3::new(0.0, 1.04, -0.02);
const HEAD_SCALE: f32 = 1.16;

/// How far the brute's legs are held out to the side, and its shins tipped
/// forward, as it stands (from `anim`'s standing pose).
const BRUTE_LEG_OUT: f32 = 0.16;
const BRUTE_SHIN: f32 = -0.07;

/// Which way the club runs from the fist, in the forearm's frame: forward
/// of the forearm and out to the right, so that in the standing pose it
/// stands up over the shoulder, leaning back and out.
const CLUB: Vec3 = Vec3::new(0.242, -0.709, -0.662);

/// The brute's joints, as modelled: the standing pose, feet wide, the club
/// raised. Some five heads tall to the crown, its legs half of that,
/// heavy, its arms long.
pub(super) const BRUTE: Joints = Joints {
    neck: Vec3::new(0.0, 1.06, -0.02),
    waist: Vec3::new(0.0, 0.7, 0.01),
    arms: [
        [
            Vec3::new(0.27, 0.99, 0.01),
            Vec3::new(0.27, 0.7412, -0.015),
            Vec3::new(0.27, 0.9297, -0.1284),
        ],
        [
            Vec3::new(-0.27, 0.99, 0.01),
            Vec3::new(-0.27, 0.7412, -0.015),
            Vec3::new(-0.27, 0.5481, -0.1205),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.11, 0.64, -0.04),
            Vec3::new(0.1561, 0.3541, -0.0545),
            Vec3::new(0.2006, 0.0783, -0.0349),
        ],
        [
            Vec3::new(-0.11, 0.64, -0.04),
            Vec3::new(-0.1561, 0.3541, -0.0545),
            Vec3::new(-0.2006, 0.0783, -0.0349),
        ],
    ]),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim;

    fn mesh() -> MeshData {
        build(Model::Brute)
    }

    #[test]
    fn it_is_built_in_its_standing_pose_with_its_arms_in() {
        // Posed standing, the legs stay just where they were built, and each
        // whole arm only swings out from the shoulder, untwisted: the club
        // stands where it was built, turned out with the arm.
        let pose = anim::named(crate::combat::EnemyKind::Brute, "stand").unwrap();
        let moved = anim::part_transforms(&BRUTE, &pose);
        for side in [part::RIGHT, part::LEFT] {
            let [shoulder, elbow, wrist] = BRUTE.arms[side];
            let out = Quat::from_rotation_z(side_sign(side) * pose.arms[side].out);
            let swung = |p: Vec3| shoulder + out * (p - shoulder);
            for p in [elbow, wrist, wrist + Vec3::new(0.1, 0.2, -0.05)] {
                let now = moved[part::forearm(side)].transform_point3(p);
                assert!(
                    now.distance(swung(p)) < 1e-3,
                    "{side}: {now} vs {}",
                    swung(p)
                );
            }
            let now = moved[part::arm(side)].transform_point3(elbow);
            assert!(now.distance(swung(elbow)) < 1e-3);
            let [hip, knee, ankle] = BRUTE.legs.unwrap()[side];
            for (part, p) in [(part::thigh(side), knee), (part::shin(side), ankle)] {
                assert!(moved[part].transform_point3(p).distance(p) < 2e-3);
            }
            assert!(moved[part::thigh(side)].transform_point3(hip).distance(hip) < 1e-4);
        }
    }

    #[test]
    fn it_stands_on_the_floor_on_flat_soles() {
        let m = mesh();
        let lowest = m
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(f32::MAX, f32::min);
        assert!(lowest > -1e-3 && lowest < 0.01, "{lowest}");
        // Under each boot, a broad patch of points sits on the floor.
        for sign in [1.0, -1.0] {
            let sole = m
                .vertices
                .iter()
                .filter(|v| v.position[0] * sign > 0.1 && v.position[1] < 0.01)
                .count();
            assert!(sole >= 6, "{sole}");
        }
    }

    #[test]
    fn it_is_proportioned_like_a_heavy_man() {
        let m = mesh();
        let (lo, hi) = m.vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
        );
        // The club rises over the helm, under the ceiling.
        assert!(hi.y > 1.39 && hi.y < 1.48, "{}", hi.y);
        // Shoulders at about three quarters of its height to the crown, legs
        // about half of it, and a head about a fifth.
        let crown = HEAD_PIVOT.y + (1.324 - HEAD_PIVOT.y) * HEAD_SCALE;
        let [[shoulder, ..], _] = BRUTE.arms;
        let [[hip, ..], _] = BRUTE.legs.unwrap();
        assert!((shoulder.y / crown - 0.73).abs() < 0.03);
        assert!((hip.y / crown - 0.47).abs() < 0.03);
        assert!(((crown - BRUTE.neck.y) / crown - 0.21).abs() < 0.03);
        // Wider than deep, and wide at the shoulders.
        assert!(hi.x - lo.x > 0.8 && hi.x - lo.x < 1.0);
    }

    #[test]
    fn it_wears_its_skin_and_fits_its_budget() {
        let m = mesh();
        let on_skin = m
            .vertices
            .iter()
            .filter(|v| v.layer == layer::SKIN_BRUTE)
            .count();
        assert!(
            on_skin * 10 > m.vertices.len() * 9,
            "{on_skin} of {}",
            m.vertices.len()
        );
        let tris = m.indices.len() / 3;
        assert!((1200..=1950).contains(&tris), "{tris}");
    }
}
