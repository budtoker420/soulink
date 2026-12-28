//! Loot lying on the floor.

use super::*;
use crate::rng::Rng;
use crate::textures::gear::{
    BELT, BOOT, CLOAK, CLOAK_DYE, CUIRASS, CUIRASS_BOX, FLASK, FLASK_LEVEL, FOOT, FOOT_BOX,
    GAUNTLET, GAUNTLET_BOX, HELM, HELM_BAND, LABEL, QUIVER, SHIELD, SHIELD_BOSS, SHIELD_BOX,
    SHIELD_OUTLINE,
};

// ---------------------------------------------------------------------------
// Loot lying on the floor. Each rests on y = 0 around the origin, seen from
// above at the player's feet: broad, slightly over-sized shapes that say
// what they are at a glance. Weapons lie on the floor as their held models.

/// Dull plate armour.
pub(super) const ARMOUR_STEEL: Mat = Mat::new(layer::STEEL, 0.38, 0.38, 0.4);
/// Plate in shadow, for the lames under others.
pub(super) const ARMOUR_DARK: Mat = Mat::new(layer::STEEL, 0.26, 0.26, 0.27);
/// Worn boot and glove leather, and the darker turned edges of it.
pub(super) const ARMOUR_LEATHER: Mat = Mat::new(layer::LEATHER, 0.9, 0.78, 0.64);
pub(super) const DARK_LEATHER: Mat = Mat::new(layer::LEATHER, 0.5, 0.42, 0.36);
/// Parts wearing a gear-sheet patch painted at its final colour.
pub(super) const PAINTED: Mat = Mat::new(layer::GEAR, 1.0, 1.0, 1.0);
/// The dark inside of a boot, a quiver, a breastplate.
pub(super) const HOLLOW: Mat = Mat::new(layer::LEATHER, 0.12, 0.1, 0.09);
/// Dark grey-green glass. Glass and draughts wear the gear sheet's flask
/// patch (a grey about 0.17 in linear light, with a highlight streak), so
/// their tints are the colour wanted over that grey.
pub(super) const GLASS: Mat = Mat::new(layer::GEAR, 0.14, 0.18, 0.15);
pub(super) const CORK: Mat = Mat::new(layer::WOOD, 0.72, 0.58, 0.42);
/// The draughts: the palette's blood, frost and moss, deep and dull.
pub(super) const HEALTH_DRAUGHT: Mat = Mat::new(layer::GEAR, 0.9, 0.047, 0.035);
pub(super) const MANA_DRAUGHT: Mat = Mat::new(layer::GEAR, 0.105, 0.28, 0.95);
pub(super) const SIGHT_DRAUGHT: Mat = Mat::new(layer::GEAR, 0.32, 0.6, 0.105);

/// Where [`Model::Gem`] sits on the jewellery, in each one's model space:
/// its point sunk a little into the setting.
pub const AMULET_GEM: Vec3 = Vec3::new(0.0, 0.006, -0.085);
pub const RING_GEM: Vec3 = Vec3::new(0.0, 0.016, -0.033);
pub const TRINKET_GEM: Vec3 = Vec3::new(0.0, 0.028, -0.015);

/// A quad lying flat, facing up whichever way its corners go round.
pub(super) fn up_quad(art: &mut Art, mut corners: [Vec3; 4], m: Mat) {
    let n = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
    if n.y < 0.0 {
        corners.reverse();
    }
    art.quad(corners, m);
}

/// A carved groove on a flat top at height `y`, from `a` to `b` (x, z).
pub(super) fn groove(art: &mut Art, y: f32, a: Vec2, b: Vec2, half_width: f32) {
    let d = (b - a).normalize();
    let n = Vec2::new(d.y, -d.x) * half_width;
    let at = |p: Vec2| Vec3::new(p.x, y, p.y);
    up_quad(art, [at(a + n), at(a - n), at(b - n), at(b + n)], SOCKET);
}

/// An iron nasal helm standing on its rim: a round skull of dark worn
/// steel on four riveted ribs, a riveted brow band and nasal (all painted
/// from the gear sheet), a spike on the crown, dark eye holes either side
/// of the nasal, cheek guards and a neck guard. About 0.21 tall.
pub(super) fn helm(art: &mut Art) {
    const HEIGHT: f32 = 0.182;
    /// Sides round the skull; a flat faces straight ahead.
    const SIDES: usize = 16;
    let steel = Mat::new(layer::STEEL, 0.36, 0.36, 0.38);
    let id = Affine3A::IDENTITY;
    let flat = PI / SIDES as f32;
    let (b0, b1) = HELM_BAND;
    let band = ((1.0 - b1) * HEIGHT, (1.0 - b0) * HEIGHT);
    art.wrapped(
        layer::GEAR,
        HELM,
        Vec3::ZERO,
        Vec3::Y * HEIGHT,
        Vec3::NEG_Z,
        TAU,
        |a| {
            a.smooth(50.0, |a| {
                a.lathe(
                    id,
                    &[
                        (0.0, 0.098),
                        (0.035, 0.0995),
                        (0.07, 0.1),
                        (0.1, 0.096),
                        (0.125, 0.087),
                        (0.147, 0.072),
                        (0.164, 0.051),
                        (0.176, 0.027),
                        (HEIGHT, 0.0),
                    ],
                    SIDES,
                    flat,
                    steel,
                );
                a.lathe(id, &[(band.0, 0.105), (band.1, 0.104)], SIDES, flat, steel);
            });
            // The nasal, down the middle of the front face.
            a.beam(
                Vec3::new(0.0, 0.09, -0.099),
                Vec3::new(0.0, 0.01, -0.094),
                Vec2::new(0.012, 0.006),
                Vec2::new(0.01, 0.006),
                steel,
            );
        },
    );
    art.cone(
        Vec3::new(0.0, 0.172, 0.0),
        Vec3::new(0.0, 0.212, 0.0),
        0.014,
        6,
        GOLD,
    );
    // Eye holes on the flats either side of the nasal, and the guards on
    // the flats beside those.
    let apothem = |r: f32| r * flat.cos();
    art.mirrored(|a| {
        a.transformed(Affine3A::from_rotation_y(-2.0 * flat), |a| {
            front_poly(
                a,
                -apothem(0.1) - 0.002,
                &[
                    (-0.011, 0.04),
                    (0.011, 0.043),
                    (0.011, 0.064),
                    (-0.011, 0.064),
                ],
                SOCKET,
            );
        });
        let turn = PI / 4.0;
        let out = Vec3::new(turn.sin(), 0.0, -turn.cos());
        a.taper(
            Affine3A::from_rotation_translation(
                Quat::from_rotation_y(-turn),
                out * (apothem(0.1) + 0.003),
            ),
            0.002,
            Vec2::new(0.026, 0.004),
            0.072,
            Vec2::new(0.032, 0.004),
            ARMOUR_DARK,
        );
    });
    art.taper(
        Affine3A::from_rotation_translation(
            Quat::from_rotation_y(PI),
            Vec3::new(0.0, 0.0, apothem(0.1) + 0.003),
        ),
        0.002,
        Vec2::new(0.04, 0.004),
        0.072,
        Vec2::new(0.036, 0.004),
        ARMOUR_DARK,
    );
}

/// A breastplate lying on its back, neck towards +Z: a curved front plate,
/// dark inside, with a keel down the middle, rolled edges, rivets and
/// buckled shoulder straps painted from the gear sheet, two lames hanging
/// below the waist and a domed pauldron at each shoulder. About 0.4 by
/// 0.4.
pub(super) fn cuirass(art: &mut Art) {
    let (x0, y0, x1, y1) = CUIRASS_BOX;
    // Faces looking out from the body take the front view of the plate.
    let front = move |p: Vec3, n: Vec3| {
        (n.dot(Vec3::new(p.x, 0.0, p.z)) > 0.0)
            .then(|| (CUIRASS, (x1 - p.x) / (x1 - x0), (y1 - p.y) / (y1 - y0)))
    };
    // Modelled standing and facing -Z, then laid down face up.
    let lay = Affine3A::from_scale(Vec3::splat(0.92)) * Affine3A::from_rotation_x(PI / 2.0);
    art.transformed(lay, |a| {
        a.smooth(50.0, |a| {
            let half = (-PI / 2.0, PI / 2.0);
            painted_over(a, front, |a| {
                a.drape(
                    Vec3::ZERO,
                    half,
                    6,
                    &[
                        (0.0, 0.125, 0.07),
                        (0.09, 0.13, 0.085),
                        (0.18, 0.148, 0.098),
                        (0.26, 0.142, 0.088),
                        (0.31, 0.105, 0.06),
                    ],
                    &[0.0],
                    PAINTED,
                    Some(HOLLOW),
                );
                for (y, grow) in [(-0.075, 0.006), (-0.035, 0.003)] {
                    a.drape(
                        Vec3::ZERO,
                        half,
                        6,
                        &[
                            (y, 0.127 + grow, 0.072 + grow),
                            (y + 0.045, 0.125 + grow, 0.07 + grow),
                        ],
                        &[0.0],
                        PAINTED,
                        Some(HOLLOW),
                    );
                }
                a.sweep(
                    &[
                        (Vec3::new(0.0, -0.005, -0.071), 0.008, 0.005),
                        (Vec3::new(0.0, 0.09, -0.086), 0.008, 0.005),
                        (Vec3::new(0.0, 0.18, -0.099), 0.008, 0.005),
                        (Vec3::new(0.0, 0.26, -0.089), 0.007, 0.005),
                    ],
                    4,
                    PI / 4.0,
                    Vec3::Z,
                    true,
                    PAINTED,
                );
            });
            a.mirrored(|a| {
                for (base, r, h, m) in [
                    (Vec3::new(0.165, 0.235, 0.0), 0.062, 0.062, ARMOUR_DARK),
                    (Vec3::new(0.135, 0.285, 0.0), 0.075, 0.08, ARMOUR_STEEL),
                ] {
                    a.lathe(
                        along(base, base - Vec3::Z * h, 1.0, 1.0),
                        &[(0.0, r), (0.5, r * 0.86), (1.0, 0.0)],
                        6,
                        0.0,
                        m,
                    );
                }
            });
        })
    });
    art.settle();
}

/// One plated gauntlet lying palm down, fingers to -Z and the cuff to +Z,
/// its thumb to the `side` (+1 or -1) of X: segmented plated fingers, a
/// knuckle plate, lames over the back of the hand and a stitched leather
/// cuff, painted from the gear sheet seen from above.
pub(super) fn gauntlet(art: &mut Art, side: f32) {
    let (x0, z0, x1, z1) = GAUNTLET_BOX;
    let above = |p: Vec3, n: Vec3| {
        (n.y > -0.5).then(|| (GAUNTLET, (p.x - x0) / (x1 - x0), (p.z - z0) / (z1 - z0)))
    };
    let c = Vec3::new(0.0, 0.044, 0.0);
    let cuff = along(c + Vec3::Z * 0.015, c + Vec3::Z * 0.1, 1.0, 1.0);
    painted_over(art, above, |art| {
        art.smooth(70.0, |a| {
            a.lathe(
                cuff,
                &[(0.0, 0.03), (1.0, 0.044)],
                8,
                PI / 8.0,
                ARMOUR_LEATHER,
            )
        });
        art.block(
            Vec3::new(-0.036, 0.004, -0.075),
            Vec3::new(0.036, 0.04, 0.02),
            ARMOUR_LEATHER,
        );
        art.block(
            Vec3::new(-0.034, 0.04, -0.07),
            Vec3::new(0.034, 0.048, 0.012),
            ARMOUR_STEEL,
        );
        for (x, len) in [
            (-0.026, 0.05),
            (-0.009, 0.06),
            (0.008, 0.058),
            (0.025, 0.05),
        ] {
            art.beam(
                Vec3::new(x * side, 0.026, -0.07),
                Vec3::new(x * side, 0.014, -0.07 - len),
                Vec2::new(0.0085, 0.012),
                Vec2::new(0.0075, 0.01),
                ARMOUR_STEEL,
            );
        }
        art.beam(
            Vec3::new(side * 0.034, 0.022, -0.02),
            Vec3::new(side * 0.058, 0.014, -0.062),
            Vec2::new(0.01, 0.011),
            Vec2::new(0.008, 0.009),
            ARMOUR_STEEL,
        );
    });
    art.lathe(cuff, &[(1.0, 0.037), (1.03, 0.037)], 8, PI / 8.0, HOLLOW);
}

/// A pair of plated gauntlets lying side by side, a little askew.
pub(super) fn gauntlets(art: &mut Art) {
    art.transformed(
        Affine3A::from_rotation_translation(
            Quat::from_rotation_y(0.3),
            Vec3::new(-0.075, 0.0, 0.0),
        ),
        |a| gauntlet(a, 1.0),
    );
    art.transformed(
        Affine3A::from_rotation_translation(
            Quat::from_rotation_y(-0.25),
            Vec3::new(0.08, 0.0, 0.03),
        ),
        |a| gauntlet(a, -1.0),
    );
    art.settle();
}

/// A leather belt dropped in a loop on its edge, a big brass buckle at the
/// front and its holed tail lying out across the floor: tooled and
/// stitched, the gear sheet's length of belt laid end to end along it.
pub(super) fn belt(art: &mut Art) {
    let (rx, rz, h) = (0.12, 0.085, 0.034);
    let points: Vec<Vec3> = (0..=10)
        .map(|k| {
            let a = TAU * k as f32 / 10.0;
            Vec3::new(rx * a.sin(), 0.0, -rz * a.cos())
        })
        .collect();
    let first = art.mesh.vertices.len();
    art.band(&points, h, PAINTED, DARK_LEATHER);
    // One length of the patch to each piece of the loop, outside: each
    // piece is a flat quad outside then one inside, the outside's corners
    // running from its end point back to its start.
    let pieces = &mut art.mesh.vertices[first..];
    debug_assert_eq!(pieces.len(), 8 * (points.len() - 1));
    for piece in pieces.chunks_mut(8) {
        for (v, t) in piece[..4].iter_mut().zip([1.0, 0.0, 0.0, 1.0]) {
            v.uv = BELT.uv(1.0 - v.position[1] / h, t);
        }
    }
    // The buckle: a frame standing across the strap, and its tongue.
    let (z0, z1) = (-rz - 0.008, -rz - 0.002);
    for (min, max) in [
        (Vec3::new(-0.03, 0.0, z0), Vec3::new(-0.022, 0.046, z1)),
        (Vec3::new(0.022, 0.0, z0), Vec3::new(0.03, 0.046, z1)),
        (Vec3::new(-0.022, 0.038, z0), Vec3::new(0.022, 0.046, z1)),
        (Vec3::new(-0.022, 0.0, z0), Vec3::new(0.022, 0.008, z1)),
    ] {
        art.block(min, max, GOLD);
    }
    art.block(
        Vec3::new(-0.022, 0.019, z0 - 0.004),
        Vec3::new(0.01, 0.025, z0),
        GOLD,
    );
    // The tail, flat on the floor, with two holes.
    let (t0, t1) = (-rz - 0.034, -rz);
    painted_over(
        art,
        |p, _| Some((BELT, (p.z - t0) / (t1 - t0), (p.x - 0.03) / 0.135)),
        |a| {
            a.block(
                Vec3::new(0.03, 0.0, t0),
                Vec3::new(0.165, 0.006, t1),
                PAINTED,
            )
        },
    );
    for x in [0.11, 0.135] {
        let c = Vec2::new(x, (t0 + t1) / 2.0);
        groove(art, 0.0065, c - Vec2::X * 0.004, c + Vec2::X * 0.004, 0.004);
    }
    art.settle();
}

/// One boot standing, toe to -Z: a stitched leather shaft with a turned
/// cuff, a buckled ankle strap and a riveted greave down its front (all
/// wrapped from the gear sheet), a dark inside, and a foot with a welted
/// sole, a scuffed toe cap and a heel, painted from the side.
pub(super) fn boot(art: &mut Art) {
    let oval = Affine3A::from_scale_rotation_translation(
        Vec3::new(1.0, 1.0, 1.15),
        Quat::IDENTITY,
        Vec3::new(0.0, 0.0, 0.015),
    );
    let flat = PI / 8.0;
    art.wrapped(
        layer::GEAR,
        BOOT,
        Vec3::new(0.0, 0.02, 0.015),
        Vec3::new(0.0, 0.19, 0.015),
        Vec3::NEG_Z,
        TAU,
        |a| {
            a.smooth(70.0, |a| {
                a.revolve(
                    oval,
                    &[(0.02, 0.04), (0.09, 0.0395), (0.15, 0.041)],
                    8,
                    flat,
                    false,
                    PAINTED,
                );
                a.revolve(
                    oval,
                    &[(0.14, 0.047), (0.19, 0.05)],
                    8,
                    flat,
                    false,
                    PAINTED,
                );
            });
            a.block(
                Vec3::new(-0.026, 0.05, -0.034),
                Vec3::new(0.026, 0.15, -0.024),
                PAINTED,
            );
        },
    );
    art.lathe(oval, &[(0.17, 0.042), (0.186, 0.044)], 8, flat, HOLLOW);
    let (z0, y0, z1, y1) = FOOT_BOX;
    // Only faces seen from the side: the top keeps plain leather.
    let side = |p: Vec3, n: Vec3| {
        (n.y.abs() < 0.5).then(|| (FOOT, (p.z - z0) / (z1 - z0), (y1 - p.y) / (y1 - y0)))
    };
    painted_over(art, side, |art| {
        art.beam(
            Vec3::new(0.0, 0.035, 0.05),
            Vec3::new(0.0, 0.03, -0.1),
            Vec2::new(0.038, 0.032),
            Vec2::new(0.034, 0.024),
            ARMOUR_LEATHER,
        );
        art.smooth(80.0, |a| {
            a.ball(
                Vec3::new(0.0, 0.026, -0.1),
                Vec3::new(0.034, 0.024, 0.035),
                8,
                4,
                ARMOUR_LEATHER,
            );
        });
        art.block(
            Vec3::new(-0.04, 0.0, -0.138),
            Vec3::new(0.04, 0.008, 0.088),
            DARK_LEATHER,
        );
        art.block(
            Vec3::new(-0.036, 0.0, 0.03),
            Vec3::new(0.036, 0.018, 0.088),
            DARK_LEATHER,
        );
    });
}

/// A pair of greaved boots standing side by side, a little splayed.
pub(super) fn boots(art: &mut Art) {
    art.transformed(
        Affine3A::from_rotation_translation(
            Quat::from_rotation_y(0.12),
            Vec3::new(-0.065, 0.0, 0.0),
        ),
        boot,
    );
    art.transformed(
        Affine3A::from_rotation_translation(
            Quat::from_rotation_y(-0.2),
            Vec3::new(0.07, 0.0, 0.035),
        ),
        boot,
    );
    art.settle();
}

/// A heater shield lying face up, point to +Z: boards under chipped paint
/// with a blood-red cross, an iron rim riveted round them (painted from
/// the gear sheet over its face) and a domed iron boss.
pub(super) fn shield(art: &mut Art) {
    let painted = Mat::new(layer::GEAR, 0.75, 0.74, 0.72);
    let (x0, z0, x1, z1) = SHIELD_BOX;
    art.projected(
        layer::GEAR,
        SHIELD,
        Vec3::new(x0, 0.0, z0),
        Vec3::new(x1 - x0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, z1 - z0),
        |a| a.prism(&SHIELD_OUTLINE, 0.0, 0.022, painted, painted),
    );
    let (bx, bz) = SHIELD_BOSS;
    art.smooth(60.0, |a| {
        a.lathe(
            Affine3A::from_translation(Vec3::new(bx, 0.0, bz)),
            &[
                (0.019, 0.036),
                (0.024, 0.034),
                (0.034, 0.027),
                (0.042, 0.015),
                (0.045, 0.0),
            ],
            8,
            PI / 8.0,
            Mat::new(layer::IRON, 0.85, 0.82, 0.8),
        );
    });
}

/// A leather quiver lying on its side, mouth to +X, brass-banded, stitched
/// along its underside with a buckled strap along one side (wrapped from
/// the gear sheet), the fletchings of its arrows standing out of the mouth.
pub(super) fn quiver(art: &mut Art) {
    let r = 0.042;
    let (a, b) = (Vec3::new(-0.16, r, 0.0), Vec3::new(0.15, r, 0.0));
    let tube = along(a, b, 1.0, 1.0);
    art.wrapped(layer::GEAR, QUIVER, a, b, Vec3::Y, TAU, |art| {
        art.smooth(70.0, |a| {
            a.lathe(
                tube,
                &[(0.0, 0.034), (0.06, 0.04), (1.0, 0.044)],
                8,
                0.0,
                PAINTED,
            );
        });
    });
    for (t0, t1) in [(0.12, 0.17), (0.8, 0.85)] {
        let radius = |t: f32| 0.04 + (t - 0.06) / 0.94 * 0.004 + 0.003;
        art.lathe(tube, &[(t0, radius(t0)), (t1, radius(t1))], 8, 0.0, GOLD);
    }
    art.lathe(tube, &[(1.0, 0.037), (1.008, 0.037)], 8, 0.0, HOLLOW);

    let shaft = Mat::new(layer::WOOD, 0.9, 0.88, 0.86);
    let feather = Mat::new(layer::BONE, 0.72, 0.7, 0.66);
    let dyed = Mat::new(layer::CLOTH, 0.42, 0.07, 0.05);
    for (dy, dz, len, vane) in [
        (0.012, -0.013, 0.1, dyed),
        (-0.01, 0.009, 0.11, feather),
        (0.014, 0.017, 0.085, feather),
    ] {
        let start = Vec3::new(0.11, r + dy, dz);
        let end = start + Vec3::new(len, dy * 0.4, dz * 0.4);
        art.limb(start, end, 0.0045, 0.0045, 4, shaft);
        let d = (end - start).normalize();
        for u in [Vec3::Y, Vec3::Z] {
            let u = (u - d * d.dot(u)).normalize();
            let at = |t: f32, h: f32| end - d * t + u * h;
            art.sheet(
                &[
                    at(0.065, 0.004),
                    at(0.006, 0.004),
                    at(0.012, 0.016),
                    at(0.05, 0.015),
                ],
                vane,
                vane,
            );
            art.sheet(
                &[
                    at(0.065, -0.004),
                    at(0.05, -0.015),
                    at(0.012, -0.016),
                    at(0.006, -0.004),
                ],
                vane,
                vane,
            );
        }
    }
    art.settle();
}

/// A cloak dropped in a heap, folded once over itself: a lumpy lower
/// layer of heavy dyed wool with the upper half lying rucked over most of
/// it, each with its edge all round the hem painted from the gear sheet
/// (stitched, frayed, grimed where it lies). The hood lies on its back at
/// the +X end, dark inside, and a round brass brooch at the neck catches
/// the light. About 0.3 by 0.2, and 0.07 high.
pub(super) fn cloak(art: &mut Art) {
    let [r, g, b] = CLOAK_DYE;
    let wool = Mat::new(layer::CLOTH, r, g, b);
    let lining = Mat::new(layer::CLOTH, r * 0.4, g * 0.4, b * 0.4);
    // The outline of a layer at angle `a` (0 to -Z, turning towards +X):
    // an uneven rounded oblong `half` across, wobbling by `phase`.
    let oblong = |a: f32, half: Vec2, phase: f32| {
        let (sin, cos) = a.sin_cos();
        let squarish = |c: f32| c.signum() * c.abs().powf(0.75);
        let wobble = 1.0 + 0.06 * (3.0 * a + phase).sin() + 0.04 * (5.0 * a + 1.7 * phase).sin();
        Vec2::new(half.x * squarish(sin), -half.y * squarish(cos)) * wobble
    };
    // The lower layer, rucked into soft ridges.
    let lower_half = Vec2::new(0.118, 0.09);
    let lower = |p: Vec2| {
        0.027
            + 0.011 * (p.x * 34.0 + p.y * 19.0 + 0.6).sin()
            + 0.007 * (p.y * 47.0 - p.x * 13.0).sin()
    };
    // How high the lower layer's top is at `p`: its thickness, falling
    // away over its rounded edge as its loops do.
    let lower_top = |p: Vec2| {
        let out = (p / lower_half).length();
        let up = if out < 0.8 {
            1.16 - 0.16 * out / 0.8
        } else {
            (1.0 - (out - 0.8) / 0.2 * 0.2).max(0.0)
        };
        lower(p) * up
    };
    heap(
        art,
        18,
        |a| oblong(a, lower_half, 0.5),
        |_| 0.0,
        lower,
        wool,
    );
    // The upper half, folded back over the lower towards -X.
    let centre = Vec2::new(-0.028, 0.006);
    heap(
        art,
        14,
        |a| centre + oblong(a, Vec2::new(0.08, 0.074), 2.3),
        |p| lower_top(p) - 0.003,
        |p| {
            0.022
                + 0.01 * (p.y * 41.0 + p.x * 9.0 + 2.0).sin()
                + 0.006 * (p.x * 57.0 - p.y * 23.0).sin()
        },
        wool,
    );
    // The hood, modelled standing with its face open to -Z and then laid
    // on its back, crown to +X and face up, its gathered neck tucked into
    // the heap.
    let lay = Affine3A::from_mat3_translation(
        Mat3::from_cols(Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y),
        Vec3::new(0.066, 0.034, 0.0),
    );
    art.transformed(Affine3A::from_rotation_y(-0.2) * lay, |a| {
        a.smooth(80.0, |a| {
            a.drape(
                Vec3::ZERO,
                (1.15, TAU - 1.15),
                6,
                &[
                    (0.0, 0.034, 0.024),
                    (0.04, 0.054, 0.034),
                    (0.08, 0.046, 0.03),
                    (0.106, 0.024, 0.018),
                    (0.122, 0.0, 0.0),
                ],
                &[0.0],
                wool,
                Some(lining),
            );
        });
    });
    // The brooch at the neck: a round brass boss with a raised rim.
    let at = Vec2::new(0.06, -0.052);
    art.smooth(60.0, |a| {
        a.lathe(
            Affine3A::from_translation(Vec3::new(at.x, lower_top(at) - 0.004, at.y)),
            &[
                (0.0, 0.014),
                (0.007, 0.015),
                (0.009, 0.011),
                (0.014, 0.007),
                (0.017, 0.0),
            ],
            8,
            0.0,
            GOLD,
        );
    });
    // The weave at the cloth's own scale: finer than the finish laid at a
    // prop's density.
    for v in &mut art.mesh.vertices {
        if v.layer == layer::CLOTH {
            v.uv = v.uv.map(|c| c * 2.0);
        }
    }
    art.settle();
}

/// One layer of a heap of cloth lying on `ground` (the height under each
/// point (x, z)), `thick` deep, inside `outline` (its edge at each angle,
/// 0 to -Z turning towards +X): `sides` pieces round, in loops from its
/// edge in to its middle, smoothed. Its top is `wool`; its edge, from the
/// top's rim down to the ground, wears the gear sheet's [`CLOAK`] hem, a
/// length of it to every two pieces.
fn heap(
    art: &mut Art,
    sides: usize,
    outline: impl Fn(f32) -> Vec2,
    ground: impl Fn(Vec2) -> f32,
    thick: impl Fn(Vec2) -> f32,
    wool: Mat,
) {
    // Loops from the ground in to the middle, as (how far out towards the
    // outline, how much of the thickness: the middle bunches up a little
    // higher), and the hem's `t` on the first three.
    const LOOPS: [(f32, f32); 6] = [
        (1.1, 0.0),
        (1.06, 0.45),
        (1.0, 0.8),
        (0.8, 1.0),
        (0.45, 1.1),
        (0.0, 1.16),
    ];
    const HEM_T: [f32; 3] = [1.0, 0.5, 0.0];
    let mid = (outline(0.0) + outline(PI)) / 2.0;
    let point = |k: usize, (out, up): (f32, f32)| {
        let p = mid + (outline(TAU * k as f32 / sides as f32) - mid) * out;
        Vec3::new(p.x, ground(p) + thick(p) * up, p.y)
    };
    art.smooth(85.0, |a| {
        for (i, pair) in LOOPS.windows(2).enumerate() {
            for k in 0..sides {
                let corners = [
                    point(k + 1, pair[0]),
                    point(k, pair[0]),
                    point(k, pair[1]),
                    point(k + 1, pair[1]),
                ];
                if i >= 2 {
                    a.quad(corners, wool);
                    continue;
                }
                let first = a.mesh.vertices.len();
                a.quad(corners, PAINTED);
                let s0 = (k % 2) as f32 / 2.0;
                let st = [
                    (s0 + 0.5, HEM_T[i]),
                    (s0, HEM_T[i]),
                    (s0, HEM_T[i + 1]),
                    (s0 + 0.5, HEM_T[i + 1]),
                ];
                for v in &mut a.mesh.vertices[first..] {
                    let at = corners
                        .iter()
                        .position(|&c| c == Vec3::from(v.position))
                        .expect("a corner of the quad");
                    v.uv = CLOAK.uv(st[at].0, st[at].1);
                }
            }
        }
    });
}

/// The focus's plinth height, and where its skull sits: the skeleton's
/// skull, scaled up, centred and set on the plinth.
pub(super) const FOCUS_PLINTH: f32 = 0.03;

pub(super) fn focus_skull_xf() -> Affine3A {
    Affine3A::from_translation(Vec3::new(0.0, FOCUS_PLINTH, 0.02))
        * Affine3A::from_scale(Vec3::splat(1.3))
        * Affine3A::from_translation(Vec3::new(0.0, -0.8, 0.0))
}

/// A mage's focus: a skull on a small dark plinth banded in brass. Its
/// eyes are [`Model::FocusEyes`].
pub(super) fn focus(art: &mut Art) {
    art.block(
        Vec3::new(-0.085, 0.0, -0.085),
        Vec3::new(0.085, FOCUS_PLINTH, 0.085),
        Mat::new(layer::WOOD, 0.5, 0.42, 0.36),
    );
    art.block(
        Vec3::new(-0.089, 0.006, -0.089),
        Vec3::new(0.089, 0.014, 0.089),
        GOLD,
    );
    let bone = Mat::new(layer::BONE, 0.82, 0.76, 0.62);
    art.transformed(focus_skull_xf(), |a| skull(a, bone));
}

/// The focus skull's two eyes, in the focus's model space: small balls in
/// its sockets, shaded for drawing glowing.
pub(super) fn focus_eyes(art: &mut Art) {
    let eye = Mat::new(layer::PLAIN, 1.0, 1.0, 1.0);
    art.transformed(focus_skull_xf(), |a| {
        a.mirrored(|a| {
            a.ball(
                Vec3::new(0.025, 0.869, -0.088),
                Vec3::splat(0.0075),
                4,
                2,
                eye,
            );
        });
    });
    art.bake(0, |n, _| 0.8 + 0.2 * n.y);
}

/// An amulet dropped flat: a brass chain in a loop and, on a bail at its
/// front, a round pendant whose setting holds [`Model::Gem`] at
/// [`AMULET_GEM`].
pub(super) fn amulet(art: &mut Art) {
    let chain = Mat::new(layer::STEEL, 0.6, 0.48, 0.28);
    art.smooth(80.0, |a| {
        a.hoop(
            Vec3::new(0.0, 0.005, 0.03),
            Vec2::new(0.085, 0.07),
            0.005,
            14,
            4,
            chain,
        );
    });
    art.block(
        Vec3::new(-0.006, 0.0, -0.06),
        Vec3::new(0.006, 0.008, -0.036),
        GOLD,
    );
    art.lathe(
        Affine3A::from_translation(Vec3::new(AMULET_GEM.x, 0.0, AMULET_GEM.z)),
        &[(0.0, 0.026), (0.008, 0.028), (0.012, 0.022)],
        8,
        PI / 8.0,
        GOLD,
    );
}

/// A ring lying flat, much bigger than life so it can be seen: a brass
/// band and a raised cup at its front holding [`Model::Gem`] at
/// [`RING_GEM`].
pub(super) fn ring(art: &mut Art) {
    art.smooth(80.0, |a| {
        a.hoop(
            Vec3::new(0.0, 0.007, 0.0),
            Vec2::splat(0.03),
            0.007,
            12,
            5,
            GOLD,
        );
    });
    art.lathe(
        Affine3A::from_translation(Vec3::new(RING_GEM.x, 0.0, RING_GEM.z)),
        &[(0.0, 0.01), (0.016, 0.012), (0.022, 0.015)],
        6,
        0.0,
        GOLD,
    );
}

/// A small rune stone lying on its back, its rounded head to -Z: carved
/// grooves round [`Model::Gem`], set in its face at [`TRINKET_GEM`].
pub(super) fn trinket(art: &mut Art) {
    let stone = Mat::new(layer::BONE, 0.5, 0.5, 0.47);
    let top = 0.034;
    art.prism(
        &[
            (-0.05, 0.075),
            (0.05, 0.075),
            (0.054, -0.03),
            (0.04, -0.065),
            (0.0, -0.08),
            (-0.04, -0.065),
            (-0.054, -0.03),
        ],
        0.0,
        top,
        stone,
        stone,
    );
    let y = top + 0.0006;
    let w = 0.0028;
    let v = Vec2::new;
    for (a, b) in [
        (v(0.0, 0.01), v(0.0, 0.062)),
        (v(0.0, 0.03), v(0.024, 0.048)),
        (v(0.0, 0.03), v(-0.024, 0.048)),
        (v(-0.022, -0.042), v(0.0, -0.058)),
        (v(0.0, -0.058), v(0.022, -0.042)),
    ] {
        groove(art, y, a, b, w);
    }
}

/// A small cut gem, point down on the origin with a flat table on top,
/// about 0.036 across and 0.016 tall, shaded for drawing glowing.
pub(super) fn gem(art: &mut Art) {
    art.lathe(
        Affine3A::IDENTITY,
        &[(0.0, 0.0), (0.009, 0.018), (0.016, 0.012)],
        6,
        0.0,
        Mat::new(layer::PLAIN, 1.0, 1.0, 1.0),
    );
    art.bake(0, |n, _| 0.72 + 0.28 * n.y + 0.08 * n.x);
}

/// A round flask of `draught` standing on the floor: the draught filling
/// its belly, grey glass above, a cork in the neck. About 0.16 tall.
pub(super) fn flask(art: &mut Art, draught: Mat) {
    let id = Affine3A::IDENTITY;
    let flat = PI / 10.0;
    // The draught comes up to `level`, and the patch is laid so its
    // painted surface falls there.
    let level = 0.083;
    art.wrapped(
        layer::GEAR,
        FLASK,
        Vec3::ZERO,
        Vec3::Y * (level / (1.0 - FLASK_LEVEL)),
        Vec3::NEG_Z,
        TAU,
        |a| {
            a.smooth(60.0, |a| {
                a.revolve(
                    id,
                    &[
                        (0.0, 0.03),
                        (0.008, 0.044),
                        (0.02, 0.051),
                        (0.034, 0.053),
                        (0.058, 0.049),
                        (0.07, 0.043),
                        (0.078, 0.038),
                        (level, 0.0322),
                    ],
                    10,
                    flat,
                    false,
                    draught,
                );
                a.lathe(
                    id,
                    &[
                        (level, 0.0322),
                        (0.096, 0.017),
                        (0.124, 0.0135),
                        (0.129, 0.018),
                        (0.136, 0.017),
                    ],
                    10,
                    flat,
                    GLASS,
                );
            });
        },
    );
    art.smooth(60.0, |a| {
        a.lathe(id, &[(0.134, 0.0115), (0.156, 0.0125)], 8, PI / 8.0, CORK);
    });
}

/// A tall vial of sight elixir standing on the floor: green to its
/// shoulder, a bone label with a dark eye drawn on it, a cork. About 0.21
/// tall.
pub(super) fn vial(art: &mut Art) {
    let id = Affine3A::IDENTITY;
    let flat = PI / 8.0;
    art.wrapped(
        layer::GEAR,
        FLASK,
        Vec3::ZERO,
        Vec3::Y * (0.115 / (1.0 - FLASK_LEVEL)),
        Vec3::NEG_Z,
        TAU,
        |a| {
            a.smooth(60.0, |a| {
                a.revolve(
                    id,
                    &[(0.0, 0.022), (0.006, 0.027), (0.115, 0.027)],
                    8,
                    flat,
                    false,
                    SIGHT_DRAUGHT,
                );
                a.lathe(
                    id,
                    &[
                        (0.115, 0.027),
                        (0.15, 0.027),
                        (0.166, 0.017),
                        (0.18, 0.0135),
                        (0.186, 0.017),
                        (0.192, 0.016),
                    ],
                    8,
                    flat,
                    GLASS,
                );
            })
        },
    );
    art.smooth(60.0, |a| {
        a.lathe(id, &[(0.19, 0.011), (0.21, 0.012)], 8, PI / 8.0, CORK);
    });
    // The label, wrapped half way round the front, its eye drawn on it.
    let (y0, y1) = (0.05, 0.088);
    art.wrapped(
        layer::GEAR,
        LABEL,
        Vec3::Y * y0,
        Vec3::Y * y1,
        Vec3::NEG_Z,
        PI,
        |a| {
            a.smooth(60.0, |a| {
                a.lathe(
                    id,
                    &[(y0, 0.0285), (y1, 0.0285)],
                    8,
                    flat,
                    Mat::new(layer::GEAR, 0.9, 0.86, 0.76),
                );
            });
        },
    );
}

/// A waystone's stone faces front and back at this depth either side of
/// the middle, flat from its slab up to [`WAYSTONE_SHOULDER`], where its
/// rune is cut.
const WAYSTONE_FACE: f32 = 0.03;
/// The height of the waystone's slab, and of the shoulder where its flat
/// faces end and the stone narrows to a rough slanted top.
const WAYSTONE_SLAB: f32 = 0.022;
const WAYSTONE_SHOULDER: f32 = 0.13;

/// The rune cut in a waystone, raidho, the rune for a journey: a stave and,
/// to its right as it is read, a bowl from its head and a leg from the
/// middle of it. Strokes from point to point, (across to the reader's
/// right, up), on the stone's face.
const RAIDHO: [(Vec2, Vec2); 4] = [
    (Vec2::new(-0.014, 0.045), Vec2::new(-0.014, 0.115)),
    (Vec2::new(-0.014, 0.115), Vec2::new(0.012, 0.096)),
    (Vec2::new(0.012, 0.096), Vec2::new(-0.014, 0.079)),
    (Vec2::new(-0.014, 0.079), Vec2::new(0.018, 0.045)),
];

/// Lays [`RAIDHO`] on both faces of a waystone, each stroke `half_width`
/// either side of its line and `proud` in front of the face, read the right
/// way round from in front of either face.
fn raidho(art: &mut Art, half_width: f32, proud: f32, m: Mat) {
    for side in [-1.0f32, 1.0] {
        let z = side * (WAYSTONE_FACE + proud);
        // Seen from -Z the reader's right is -X; from +Z it is +X.
        let at = |p: Vec2| Vec3::new(side * p.x, p.y, z);
        for (a, b) in RAIDHO {
            // Each stroke runs on past its ends, so the joints are filled.
            let d = (b - a).normalize() * half_width;
            let n = d.perp();
            let mut corners = [at(a - d + n), at(b + d + n), at(b + d - n), at(a - d - n)];
            let facing = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
            if facing.z * side < 0.0 {
                corners.reverse();
            }
            art.quad(corners, m);
        }
    }
}

/// A waystone standing on the floor, kin to the stones of the portal's
/// ring: a rough-cut standing stone, flat faced to its shoulder and leaning
/// to a slanted top, bedded on a rough slab, with [`RAIDHO`] cut dark in
/// both faces for [`Model::WaystoneRune`] to glow in. About 0.18 tall.
pub(super) fn waystone(art: &mut Art) {
    let stone =
        |k: usize, shade: f32| Mat::new(layer::WALLS[k % 3], shade, shade * 0.97, shade * 0.92);
    // The slab, a little askew under the stone.
    art.taper(
        Affine3A::from_rotation_y(0.06),
        0.0,
        Vec2::new(0.072, 0.05),
        WAYSTONE_SLAB,
        Vec2::new(0.066, 0.045),
        stone(1, 0.66),
    );
    // The stone to its shoulder: straight front and back, its sides
    // drawing in a little.
    art.taper(
        Affine3A::from_translation(Vec3::new(0.002, 0.0, 0.0)),
        WAYSTONE_SLAB,
        Vec2::new(0.044, WAYSTONE_FACE),
        WAYSTONE_SHOULDER,
        Vec2::new(0.04, WAYSTONE_FACE),
        stone(0, 0.84),
    );
    // Above it, narrowing to a rough top that slants down to the right as
    // the reader sees it, the side towards +X standing taller.
    let (lo, hi) = (WAYSTONE_SHOULDER, [0.162, 0.184]);
    let (bottom, top) = ([-0.038, 0.042], [-0.024, 0.03]);
    let depth = [WAYSTONE_FACE, 0.021];
    let corners = std::array::from_fn(|i| {
        let right = i & 1 != 0;
        let up = i & 2 != 0;
        let back = i & 4 != 0;
        let span = if up { top } else { bottom };
        let x = span[usize::from(right)];
        let y = if up { hi[usize::from(right)] } else { lo };
        let z = depth[usize::from(up)] * if back { 1.0 } else { -1.0 };
        Vec3::new(x, y, z)
    });
    art.hexa(corners, stone(2, 0.8));
    // The rune, cut dark in both faces.
    raidho(art, 0.0045, 0.0005, SOCKET);
}

/// The light in a waystone's rune, in the waystone's own model space: its
/// strokes standing just proud of the dark cut, coloured as a portal's veil
/// (see `town_art::PORTAL_LIGHT`) and drawn glowing.
pub(super) fn waystone_rune(art: &mut Art) {
    let light = Mat::new(layer::PLAIN, VEIL.tint.x, VEIL.tint.y, VEIL.tint.z);
    raidho(art, 0.0022, 0.001, light);
}

/// A fleck, whatever it is a fleck of: a bare square.
pub(super) fn fleck(art: &mut Art) {
    let h = 0.5;
    art.quad(
        [
            Vec3::new(h, -h, 0.0),
            Vec3::new(-h, -h, 0.0),
            Vec3::new(-h, h, 0.0),
            Vec3::new(h, h, 0.0),
        ],
        Mat::new(layer::PLAIN, 1.0, 1.0, 1.0),
    );
}

/// A drop in the air, the shapes one leaves where it lands, and the one a
/// body does where it falls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Blot {
    /// A drop in flight, up +Y, its tail behind it.
    Drop,
    /// A drop come straight down: a ragged round.
    Splash,
    /// One come down hard: long points, and what flew off them.
    Burst,
    /// Several small ones close together.
    Spatter,
    /// One that came in along the surface: it tapers off the way it was
    /// going, up +Y.
    Tail,
    /// A lobed pool.
    Pool,
    /// A splash on a wall, at the top, with what runs down out of it.
    Runs,
    /// The same, and less of it runs.
    Trickle,
}

impl Blot {
    pub const ALL: [Blot; 8] = [
        Blot::Drop,
        Blot::Splash,
        Blot::Burst,
        Blot::Spatter,
        Blot::Tail,
        Blot::Pool,
        Blot::Runs,
        Blot::Trickle,
    ];

    /// What `--model` calls it.
    pub(super) fn name(self) -> &'static str {
        match self {
            Blot::Drop => "drop",
            Blot::Splash => "stain-splash",
            Blot::Burst => "stain-burst",
            Blot::Spatter => "stain-spatter",
            Blot::Tail => "stain-tail",
            Blot::Pool => "stain-pool",
            Blot::Runs => "stain-runs",
            Blot::Trickle => "stain-trickle",
        }
    }
}

/// How dark a stain is in its thick middle, against its thin edge.
const THICK: f32 = 0.72;
/// How far one part of a stain stands over another, in tiles: about half of
/// what stains lie over each other by ([`crate::particles`]).
const STAIN_THICK: f32 = 7e-5;
/// How far up [`Blot::Runs`] the middle of the splash is.
pub const RUNS_FROM: f32 = 0.26;

/// A stain, or the drop that leaves one: flat shapes, each a fan about its
/// middle, in the plane z = 0 and facing -Z.
pub(super) fn stain(art: &mut Art, blot: Blot) {
    // Rolled, for nothing drawn by rule looks spilt; and the same each time.
    let mut rng = Rng::for_floor(0x5b10, 0, blot as u64);
    let around = |n: usize| (0..n).map(move |k| TAU * k as f32 / n as f32);
    let small = |x: f32, y: f32, w: f32, h: f32| {
        let rim = around(7).map(|a| Vec2::new(x + w * a.cos(), y + h * a.sin()));
        rim.collect::<Vec<_>>()
    };
    match blot {
        Blot::Drop => {
            let half = [
                (0.0, 0.5),
                (-0.36, 0.36),
                (-0.5, 0.12),
                (-0.3, -0.16),
                (0.0, -0.5),
            ];
            let other = [(0.3, -0.16), (0.5, 0.12), (0.36, 0.36)];
            let rim: Vec<_> = half.into_iter().chain(other).map(Vec2::from).collect();
            spill(art, 0.0, Vec2::ZERO, &rim);
        }
        Blot::Splash => {
            spill(art, 0.0, Vec2::ZERO, &ragged(&mut rng, 0.29, 0.44, 9));
            spill(
                art,
                0.0,
                Vec2::new(0.44, -0.30),
                &small(0.44, -0.30, 0.04, 0.045),
            );
            spill(
                art,
                0.0,
                Vec2::new(-0.30, -0.44),
                &small(-0.30, -0.44, 0.05, 0.04),
            );
        }
        Blot::Burst => {
            let edge = ragged(&mut rng, 0.17, 0.46, 12);
            spill(art, 0.0, Vec2::ZERO, &edge);
            // What came off the ends of the longest points.
            let long = edge.iter().filter(|p| (0.26..0.42).contains(&p.length()));
            for tip in long.step_by(3).take(6) {
                let p = *tip * (0.46 / tip.length());
                let r = rng.range(0.015, 0.032);
                spill(art, 0.0, p, &small(p.x, p.y, r, r));
            }
        }
        Blot::Spatter => {
            for (x, y, w, h) in [
                (-0.12, 0.05, 0.13, 0.10),
                (0.24, 0.20, 0.08, 0.10),
                (0.17, -0.21, 0.10, 0.07),
                (-0.31, -0.27, 0.06, 0.07),
                (-0.26, 0.36, 0.07, 0.05),
                (0.42, -0.06, 0.04, 0.04),
                (0.02, 0.43, 0.03, 0.04),
                (-0.05, -0.42, 0.045, 0.03),
                (0.40, -0.40, 0.03, 0.025),
            ] {
                spill(art, 0.0, Vec2::new(x, y), &small(x, y, w, h));
            }
        }
        Blot::Tail => {
            let middle = Vec2::new(0.0, -0.24);
            // Thrown forward, up +Y, where it was going.
            let rim: Vec<_> = ragged(&mut rng, 0.19, 0.25, 7)
                .into_iter()
                .map(|p| {
                    let on = ((p.y - 0.02) / 0.2).clamp(0.0, 1.0);
                    middle + p * Vec2::new(1.0 - 0.85 * on, 1.0 + 1.9 * on)
                })
                .collect();
            spill(art, 0.0, middle, &rim);
            spill(
                art,
                0.0,
                Vec2::new(0.13, 0.30),
                &small(0.13, 0.30, 0.025, 0.05),
            );
            spill(
                art,
                0.0,
                Vec2::new(-0.12, 0.43),
                &small(-0.12, 0.43, 0.02, 0.04),
            );
        }
        Blot::Pool => {
            let rim: Vec<_> = around(44)
                .map(|a| {
                    let lobes = 0.036 * (2.0 * a + 1.0).sin()
                        + 0.036 * (3.0 * a + 4.0).sin()
                        + 0.028 * (5.0 * a + 2.0).sin()
                        + 0.016 * (9.0 * a + 0.6).sin();
                    Vec2::from_angle(a) * (0.37 + lobes + rng.range(-0.008, 0.008))
                })
                .collect();
            spill(art, 0.0, Vec2::ZERO, &rim);
            for (x, y, r) in [
                (0.42, -0.21, 0.035),
                (-0.12, 0.45, 0.03),
                (-0.45, -0.14, 0.022),
            ] {
                spill(art, 0.0, Vec2::new(x, y), &small(x, y, r, 0.8 * r));
            }
        }
        Blot::Runs | Blot::Trickle => {
            let middle = Vec2::new(0.0, RUNS_FROM);
            let rim: Vec<_> = ragged(&mut rng, 0.30, 0.46, 10)
                .into_iter()
                .map(|p| middle + p * Vec2::new(1.0, 0.5))
                .collect();
            spill(art, 0.0, middle, &rim);
            // Each hangs from the splash, thins, and swells where it stopped.
            // They lie over it a hair nearer, or the two would flicker.
            let runs = [
                (-0.24, 0.022, -0.16),
                (-0.11, 0.030, -0.33),
                (0.05, 0.034, -0.49),
                (0.16, 0.020, -0.10),
                (0.25, 0.026, -0.26),
                (-0.07, 0.036, -0.48),
                (0.12, 0.022, -0.13),
            ];
            let few = blot == Blot::Trickle;
            for &(x, w, low) in if few { &runs[5..] } else { &runs[..5] } {
                let middle = Vec2::new(x, low + 0.12);
                let half = [
                    (1.4, 0.24),
                    (1.1, 0.06),
                    (0.8, low + 0.12),
                    (1.3, low + 0.04),
                ];
                let left = half.map(|(k, y)| Vec2::new(x - k * w, y));
                let right = half.map(|(k, y)| Vec2::new(x + k * w, y));
                let mut rim: Vec<_> = left.into_iter().filter(|p| p.y > low).collect();
                rim.push(Vec2::new(x, low));
                rim.extend(right.into_iter().rev());
                spill(art, -STAIN_THICK, middle, &rim);
            }
        }
    }
}

/// A flat shape `z` along, seen from -Z: a fan about `middle` out to `rim`,
/// which goes round it anticlockwise as drawn with +X to the right.
fn spill(art: &mut Art, z: f32, middle: Vec2, rim: &[Vec2]) {
    let first = art.mesh.vertices.len();
    let m = Mat::new(layer::PLAIN, 1.0, 1.0, 1.0);
    for (k, &a) in rim.iter().enumerate() {
        let b = rim[(k + 1) % rim.len()];
        art.tri(middle.extend(z), b.extend(z), a.extend(z), m);
    }
    let thick = middle.extend(z);
    // What lies over the rest of it is thick all through.
    art.bake(
        first,
        |_, p| if z < 0.0 || p == thick { THICK } else { 1.0 },
    );
}

/// The rim of a round about `base` out with `points` thin points on it, some
/// of them as far out as `reach`.
fn ragged(rng: &mut Rng, base: f32, reach: f32, points: usize) -> Vec<Vec2> {
    let step = TAU / points as f32;
    let mut rim = Vec::new();
    for k in 0..points {
        let turn = step * (k as f32 + rng.range(-0.22, 0.22));
        // Most are short.
        let long = base + (reach - base) * rng.range(0.1, 1.0).powi(2);
        let thin = rng.range(0.10, 0.17) * step;
        for (aside, out) in [
            (-0.27 * step, base * rng.range(0.88, 1.06)),
            (-thin, base + 0.45 * (long - base)),
            (0.0, long),
            (thin, base + 0.4 * (long - base)),
        ] {
            rim.push(Vec2::from_angle(turn + aside) * out);
        }
    }
    rim
}

/// The glint over an item on the floor: a tall thin spindle crossed by two
/// short ones, bright at the heart and fading to its points, for drawing
/// glowing.
pub(super) fn glint(art: &mut Art) {
    let m = Mat::new(layer::PLAIN, 1.0, 1.0, 1.0);
    for (half, r) in [
        (Vec3::Y * 0.09, 0.014),
        (Vec3::X * 0.045, 0.01),
        (Vec3::Z * 0.045, 0.01),
    ] {
        let first = art.mesh.vertices.len();
        art.lathe(
            along(-half, half, 1.0, 1.0),
            &[(0.0, 0.0), (0.5, r), (1.0, 0.0)],
            4,
            0.0,
            m,
        );
        let reach = half.length();
        art.bake(first, |_, p| 1.0 - 0.85 * (p.length() / reach).min(1.0));
    }
}
