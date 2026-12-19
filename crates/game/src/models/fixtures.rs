//! What stands in the Town: the merchant's stall, the trainer's practice
//! dummy and the braziers that light the place. Each stands on y = 0
//! about the origin, its front to -Z, and keeps within the radius the
//! Town gives it (`town::FixtureKind::radius`) wherever the player could
//! walk into it: only an awning overhead reaches further.

use super::brute::{hull, lid};
use super::*;
use crate::textures::town as sheet;

const PAINTED: Mat = Mat::new(layer::TOWN, 1.0, 1.0, 1.0);
const L: u32 = layer::TOWN;
const WOOD: Mat = Mat::new(layer::WOOD, 0.85, 0.78, 0.7);
const DARK_WOOD: Mat = Mat::new(layer::WOOD, 0.55, 0.5, 0.45);
const IRON: Mat = Mat::new(layer::IRON, 0.8, 0.75, 0.7);
const ROPE: Mat = Mat::new(layer::CLOTH, 0.62, 0.52, 0.34);

/// Runs `f`, then gives everything it built the patch `rect` of the town
/// sheet, each corner finding its place in the patch by `map` (fractions
/// across and down it).
fn mapped(art: &mut Art, rect: Rect, map: impl Fn(Vec3) -> (f32, f32), f: impl FnOnce(&mut Art)) {
    let first = art.mesh.vertices.len();
    f(art);
    for v in &mut art.mesh.vertices[first..] {
        let (s, t) = map(Vec3::from(v.position));
        v.uv = rect.uv(s, t);
        v.layer = L;
    }
}

/// A board or beam from `min` to `max`, its grain along the longest side.
pub(super) fn timber(art: &mut Art, min: Vec3, max: Vec3, m: Mat) {
    let size = max - min;
    let grain = if size.x >= size.y && size.x >= size.z {
        Vec3::X
    } else if size.y >= size.z {
        Vec3::Y
    } else {
        Vec3::Z
    };
    let half = Vec2::new(size.x, size.z) / 2.0;
    let centre = (min + max) / 2.0;
    art.with_grain(grain, |a| {
        a.taper(
            Affine3A::from_translation(Vec3::new(centre.x, 0.0, centre.z)),
            min.y,
            half,
            max.y,
            half,
            m,
        );
    });
}

// ---------------------------------------------------------------------------
// The stall.

/// The awning's back and front edges and how far it reaches either side.
const AWNING_BACK: (f32, f32) = (1.115, 0.17);
const AWNING_FRONT: (f32, f32) = (0.975, -0.3);
const AWNING_HALF: f32 = 0.47;
/// How far down the valance hangs from the awning's front edge.
const VALANCE: f32 = 0.075;
/// Where on the awning's patch the cloth ends and the valance begins.
const AWNING_T: f32 = 0.84;

/// The merchant's stall: a counter of old boards with goods laid out on
/// it (jars, bottles, folded cloth, a coffer), a sack leaning on its
/// front, a pot and a bunch of herbs hung from the front rail, under a
/// striped awning on four posts that slopes down to the front and ends in
/// a scalloped valance. About a tile wide, the counter at waist height.
pub(super) fn stall(art: &mut Art) {
    // The counter: a box of boards, a darker plinth round its foot, its
    // top overhanging all round.
    timber(
        art,
        Vec3::new(-0.375, 0.04, -0.128),
        Vec3::new(0.375, 0.415, 0.128),
        WOOD,
    );
    timber(
        art,
        Vec3::new(-0.38, 0.0, -0.133),
        Vec3::new(0.38, 0.045, 0.133),
        DARK_WOOD,
    );
    timber(
        art,
        Vec3::new(-0.405, 0.415, -0.162),
        Vec3::new(0.405, 0.448, 0.162),
        WOOD,
    );
    // Boards nailed across the front.
    for (y0, y1) in [(0.07, 0.17), (0.18, 0.29), (0.3, 0.4)] {
        timber(
            art,
            Vec3::new(-0.37, y0, -0.136),
            Vec3::new(0.37, y1, -0.128),
            WOOD,
        );
    }
    // Four posts, the back pair taller, and the rails across their heads.
    let (back, front) = (0.135, -0.148);
    let post = 0.021;
    for x in [-0.385f32, 0.385] {
        timber(
            art,
            Vec3::new(x - post, 0.0, back - post),
            Vec3::new(x + post, AWNING_BACK.0 - 0.01, back + post),
            DARK_WOOD,
        );
        timber(
            art,
            Vec3::new(x - post, 0.0, front - post),
            Vec3::new(x + post, AWNING_FRONT.0 + 0.012, front + post),
            DARK_WOOD,
        );
        art.with_grain(Vec3::Z, |a| {
            a.beam(
                Vec3::new(x, AWNING_BACK.0 - 0.02, back),
                Vec3::new(x, AWNING_FRONT.0 - 0.005, front),
                Vec2::splat(0.016),
                Vec2::splat(0.016),
                DARK_WOOD,
            );
        });
    }
    timber(
        art,
        Vec3::new(-0.41, AWNING_FRONT.0 - 0.03, front - 0.017),
        Vec3::new(0.41, AWNING_FRONT.0 - 0.002, front + 0.017),
        DARK_WOOD,
    );
    timber(
        art,
        Vec3::new(-0.41, AWNING_BACK.0 - 0.04, back - 0.017),
        Vec3::new(0.41, AWNING_BACK.0 - 0.01, back + 0.017),
        DARK_WOOD,
    );
    awning(art);
    goods(art);
}

/// The awning: cloth sagging a little between its back and front edges,
/// seen from above and below (darker underneath), and the valance hung
/// from its front edge, cut in scallops.
fn awning(art: &mut Art) {
    let under = Mat::new(L, 0.5, 0.47, 0.44);
    let h = AWNING_HALF;
    let (yb, zb) = AWNING_BACK;
    let (yf, zf) = AWNING_FRONT;
    let mid = (0.5 * (yb + yf) - 0.025, 0.5 * (zb + zf));
    let s = |x: f32| (h - x) / (2.0 * h);
    let along = |z: f32| AWNING_T * (zb - z) / (zb - zf);
    mapped(
        art,
        sheet::AWNING,
        |p| (s(p.x), along(p.z)),
        |a| {
            let p = Vec3::new;
            for (y0, z0, y1, z1) in [(yb, zb, mid.0, mid.1), (mid.0, mid.1, yf, zf)] {
                let top = [p(h, y0, z0), p(-h, y0, z0), p(-h, y1, z1), p(h, y1, z1)];
                a.quad(top, PAINTED);
                a.quad([top[3], top[2], top[1], top[0]], under);
            }
        },
    );
    // The valance: scallops along the front edge, both sides.
    let scallops = 6;
    let drop = |y: f32| AWNING_T + 0.02 + (1.0 - AWNING_T - 0.02) * (yf - y) / VALANCE;
    mapped(
        art,
        sheet::AWNING,
        |p| (s(p.x), drop(p.y)),
        |a| {
            for i in 0..scallops {
                let x0 = h - 2.0 * h * i as f32 / scallops as f32;
                let x1 = h - 2.0 * h * (i + 1) as f32 / scallops as f32;
                let xm = (x0 + x1) / 2.0;
                let shoulder = yf - 0.72 * VALANCE;
                let points = [
                    Vec3::new(x1, yf, zf),
                    Vec3::new(x0, yf, zf),
                    Vec3::new(x0, shoulder, zf),
                    Vec3::new((x0 + xm) / 2.0, yf - 0.93 * VALANCE, zf),
                    Vec3::new(xm, yf - VALANCE, zf),
                    Vec3::new((x1 + xm) / 2.0, yf - 0.93 * VALANCE, zf),
                    Vec3::new(x1, shoulder, zf),
                ];
                a.sheet(&points, PAINTED, under);
            }
        },
    );
}

/// What the merchant has to sell, laid out on the counter and hung from
/// the front rail.
fn goods(art: &mut Art) {
    let top = 0.448;
    let clay = Mat::new(layer::BONE, 0.82, 0.5, 0.34);
    let glaze = Mat::new(layer::BONE, 0.42, 0.36, 0.22);
    let glass = Mat::new(layer::PLAIN, 0.07, 0.13, 0.08);
    let cork = Mat::new(layer::WOOD, 1.0, 0.9, 0.75);
    // Two clay jars, the nearer one glazed dark at the shoulder.
    for (x, z, k, m) in [
        (-0.3f32, 0.03f32, 1.0f32, clay),
        (-0.195, 0.075, 0.8, glaze),
    ] {
        art.smooth(60.0, |a| {
            a.lathe(
                Affine3A::from_translation(Vec3::new(x, top, z)),
                &[
                    (0.0, 0.034 * k),
                    (0.035 * k, 0.05 * k),
                    (0.085 * k, 0.053 * k),
                    (0.125 * k, 0.038 * k),
                    (0.138 * k, 0.026 * k),
                    (0.152 * k, 0.03 * k),
                    (0.156 * k, 0.0),
                ],
                7,
                PI / 7.0,
                m,
            );
        });
    }
    // Bottles, stoppered.
    for (x, z, k) in [(-0.085f32, -0.06f32, 1.0f32), (-0.04, 0.035, 0.85)] {
        art.smooth(60.0, |a| {
            a.lathe(
                Affine3A::from_translation(Vec3::new(x, top, z)),
                &[
                    (0.0, 0.024 * k),
                    (0.07 * k, 0.027 * k),
                    (0.09 * k, 0.011),
                    (0.125 * k, 0.009),
                ],
                6,
                PI / 6.0,
                glass,
            );
        });
        art.lathe(
            Affine3A::from_translation(Vec3::new(x, top + 0.125 * k, z)),
            &[(0.0, 0.009), (0.016, 0.009)],
            5,
            0.0,
            cork,
        );
    }
    // Bolts of cloth folded in a stack, each turned a little.
    let cloths = [
        Mat::new(layer::CLOTH, 0.62, 0.24, 0.14),
        Mat::new(layer::CLOTH, 0.5, 0.48, 0.26),
        Mat::new(layer::CLOTH, 0.9, 0.8, 0.6),
    ];
    let mut y = top;
    for (i, m) in cloths.into_iter().enumerate() {
        let turn = Quat::from_rotation_y([0.06, -0.1, 0.03][i]);
        let h = 0.022;
        art.smooth(30.0, |a| {
            a.taper(
                Affine3A::from_rotation_translation(turn, Vec3::new(0.11, 0.0, 0.0)),
                y,
                Vec2::new(0.085, 0.07),
                y + h,
                Vec2::new(0.082, 0.067),
                m,
            );
        });
        y += h;
    }
    // A small iron-bound coffer.
    let coffer = Vec3::new(0.3, top, 0.05);
    timber(
        art,
        coffer + Vec3::new(-0.065, 0.0, -0.045),
        coffer + Vec3::new(0.065, 0.075, 0.045),
        WOOD,
    );
    for dx in [-0.035f32, 0.035] {
        art.block(
            coffer + Vec3::new(dx - 0.008, -0.001, -0.048),
            coffer + Vec3::new(dx + 0.008, 0.078, 0.048),
            IRON,
        );
    }
    // A sack of meal leaning on the front of the counter.
    let foot = Vec3::new(0.22, 0.0, -0.215);
    // Leaning back on the counter, its front edge just off the ground.
    let lean = Affine3A::from_translation(foot + Vec3::Y * 0.009) * Affine3A::from_rotation_x(0.12);
    art.transformed(lean, |a| {
        let rings = [
            (Vec3::new(0.0, 0.0, 0.0), 0.084, 0.072),
            (Vec3::new(0.0, 0.1, 0.0), 0.094, 0.082),
            (Vec3::new(0.0, 0.2, 0.004), 0.074, 0.066),
            (Vec3::new(0.0, 0.24, 0.006), 0.034, 0.03),
            (Vec3::new(0.0, 0.29, 0.008), 0.042, 0.036),
        ];
        a.smooth(70.0, |a| {
            a.wrapped(
                L,
                sheet::SACKING,
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.29, 0.0),
                Vec3::NEG_Z,
                TAU,
                |a| {
                    hull(a, &rings, (-PI, PI), 8, 1.0, &[], PAINTED);
                    lid(a, rings[0], (-PI, PI), 8, 1.0, Vec3::ZERO, false, PAINTED);
                    lid(
                        a,
                        rings[4],
                        (-PI, PI),
                        8,
                        1.0,
                        Vec3::new(0.0, 0.3, 0.008),
                        true,
                        PAINTED,
                    );
                },
            );
        });
    });
    // A pot and a bunch of drying herbs hung from the front rail.
    let rail = AWNING_FRONT.0 - 0.03;
    let front = -0.148;
    art.beam(
        Vec3::new(-0.22, rail, front),
        Vec3::new(-0.22, 0.86, front),
        Vec2::splat(0.003),
        Vec2::splat(0.003),
        IRON,
    );
    art.smooth(55.0, |a| {
        a.lathe(
            Affine3A::from_translation(Vec3::new(-0.22, 0.0, front)),
            &[
                (0.77, 0.0),
                (0.772, 0.032),
                (0.8, 0.048),
                (0.845, 0.046),
                (0.86, 0.041),
            ],
            8,
            PI / 8.0,
            IRON,
        );
    });
    art.beam(
        Vec3::new(0.2, rail, front),
        Vec3::new(0.2, 0.9, front),
        Vec2::splat(0.003),
        Vec2::splat(0.003),
        ROPE,
    );
    let herbs = Mat::new(layer::CLOTH, 0.34, 0.36, 0.17);
    art.cone(
        Vec3::new(0.2, 0.9, front),
        Vec3::new(0.205, 0.78, front - 0.01),
        0.035,
        5,
        herbs,
    );
    art.cone(
        Vec3::new(0.21, 0.9, front),
        Vec3::new(0.225, 0.8, front + 0.01),
        0.025,
        4,
        herbs,
    );
}

// ---------------------------------------------------------------------------
// The practice dummy.

/// The trainer's practice dummy: a stake on a crossed foot, a crossbar
/// for arms, a body and a head of stuffed sacking tied on with rope,
/// hacked about, straw coming out of the cuts and a target rubbed on its
/// chest. About a man's height, leaning a little from years of blows.
pub(super) fn dummy(art: &mut Art) {
    // The foot: two crossed boards with braces up to the stake.
    timber(
        art,
        Vec3::new(-0.2, 0.0, -0.028),
        Vec3::new(0.2, 0.05, 0.028),
        DARK_WOOD,
    );
    timber(
        art,
        Vec3::new(-0.028, 0.0, -0.2),
        Vec3::new(0.028, 0.05, 0.2),
        DARK_WOOD,
    );
    for (dx, dz) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        art.beam(
            Vec3::new(0.15 * dx, 0.05, 0.15 * dz),
            Vec3::new(0.03 * dx, 0.22, 0.03 * dz),
            Vec2::splat(0.013),
            Vec2::splat(0.012),
            DARK_WOOD,
        );
    }
    // Everything above the foot leans a little back and to one side.
    let lean = Affine3A::from_rotation_z(0.025) * Affine3A::from_rotation_x(0.04);
    art.transformed(lean, |a| {
        a.with_grain(Vec3::Y, |a| {
            a.beam(
                Vec3::new(0.0, 0.03, 0.0),
                Vec3::new(0.0, 0.88, 0.0),
                Vec2::splat(0.032),
                Vec2::splat(0.028),
                WOOD,
            );
        });
        // The crossbar for arms, a sacking sleeve on each end.
        a.with_grain(Vec3::X, |a| {
            a.beam(
                Vec3::new(-0.18, 0.665, 0.0),
                Vec3::new(0.18, 0.672, 0.0),
                Vec2::splat(0.018),
                Vec2::splat(0.018),
                WOOD,
            );
        });
        for side in [1.0f32, -1.0] {
            let (inner, outer) = (
                Vec3::new(0.1 * side, 0.668, 0.0),
                Vec3::new(0.168 * side, 0.672, 0.0),
            );
            a.smooth(70.0, |a| {
                a.wrapped(L, sheet::SACKING, inner, outer, Vec3::NEG_Z, TAU, |a| {
                    a.limb(inner, outer, 0.044, 0.038, 7, PAINTED);
                });
            });
            a.tube(
                outer - Vec3::X * side * 0.02,
                outer - Vec3::X * side * 0.006,
                0.042,
                0.04,
                7,
                ROPE,
            );
        }
        // The body: a stuffed sack, lumpy, tied round the stake below.
        let rings = [
            (Vec3::new(0.0, 0.38, 0.0), 0.05, 0.05),
            (Vec3::new(0.0, 0.42, 0.003), 0.11, 0.09),
            (Vec3::new(0.0, 0.5, 0.0), 0.132, 0.104),
            (Vec3::new(0.0, 0.6, -0.004), 0.138, 0.108),
            (Vec3::new(0.0, 0.68, 0.0), 0.124, 0.098),
            (Vec3::new(0.0, 0.735, 0.002), 0.085, 0.075),
            (Vec3::new(0.0, 0.762, 0.0), 0.04, 0.04),
        ];
        a.smooth(75.0, |a| {
            a.wrapped(
                L,
                sheet::SACKING,
                Vec3::new(0.0, 0.38, 0.0),
                Vec3::new(0.0, 0.762, 0.0),
                Vec3::NEG_Z,
                TAU,
                |a| {
                    hull(
                        a,
                        &rings,
                        (-PI, PI),
                        10,
                        1.0,
                        &[0.0, 0.006, -0.004, 0.008, 0.0],
                        PAINTED,
                    );
                    lid(
                        a,
                        rings[6],
                        (-PI, PI),
                        10,
                        1.0,
                        Vec3::new(0.0, 0.768, 0.0),
                        true,
                        PAINTED,
                    );
                },
            );
        });
        a.tube(
            Vec3::new(0.0, 0.37, 0.0),
            Vec3::new(0.0, 0.392, 0.0),
            0.055,
            0.052,
            7,
            ROPE,
        );
        // The head: a sack stuffed round and tied at the top and the neck.
        let centre = Vec3::new(0.0, 0.838, -0.006);
        a.smooth(75.0, |a| {
            a.wrapped(
                L,
                sheet::DUMMY_HEAD,
                centre - Vec3::Y * 0.078,
                centre + Vec3::Y * 0.082,
                Vec3::NEG_Z,
                TAU,
                |a| a.ball(centre, Vec3::new(0.07, 0.08, 0.068), 9, 5, PAINTED),
            );
        });
        a.tube(
            Vec3::new(0.0, 0.762, 0.0),
            Vec3::new(0.0, 0.782, -0.002),
            0.045,
            0.043,
            7,
            ROPE,
        );
        a.smooth(60.0, |a| {
            a.cone(
                centre + Vec3::Y * 0.07,
                centre + Vec3::new(0.012, 0.115, 0.004),
                0.022,
                5,
                ROPE,
            );
        });
        // Straw bristling out of the worst cuts and the head's tie.
        let straw = Mat::new(layer::CLOTH, 1.05, 0.88, 0.42);
        for (from, to) in [
            (Vec3::new(-0.035, 0.6, -0.1), Vec3::new(-0.06, 0.64, -0.165)),
            (
                Vec3::new(-0.025, 0.58, -0.1),
                Vec3::new(-0.015, 0.545, -0.16),
            ),
            (Vec3::new(0.09, 0.5, -0.07), Vec3::new(0.14, 0.47, -0.11)),
            (
                centre + Vec3::new(0.0, 0.1, 0.0),
                centre + Vec3::new(-0.03, 0.15, 0.01),
            ),
            (
                centre + Vec3::new(0.005, 0.1, 0.0),
                centre + Vec3::new(0.035, 0.145, -0.012),
            ),
        ] {
            a.cone(from, to, 0.012, 3, straw);
        }
    });
}

// ---------------------------------------------------------------------------
// The brazier.

/// The height of the brazier's rim, and where in its bowl the fire burns
/// (the coals' top), in its model space.
pub const BRAZIER_RIM: f32 = 0.64;
pub const BRAZIER_FIRE: Vec3 = Vec3::new(0.0, 0.6, 0.0);

/// An iron fire bowl on three legs: hammered iron, its rim rolled over,
/// the legs splayed and curled at the feet, an iron ring bracing them. Its
/// coals are [`Model::Embers`] and its fire the torch's [`Model::Flame`].
pub(super) fn brazier(art: &mut Art) {
    for k in 0..3 {
        let a = TAU * k as f32 / 3.0 + PI / 3.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let path = [
            (out * 0.07 + Vec3::Y * 0.5, 0.014, 0.014),
            (out * 0.145 + Vec3::Y * 0.34, 0.015, 0.014),
            (out * 0.188 + Vec3::Y * 0.14, 0.014, 0.013),
            (out * 0.198 + Vec3::Y * 0.04, 0.013, 0.012),
            (out * 0.215 + Vec3::Y * 0.012, 0.012, 0.01),
        ];
        art.smooth(50.0, |a| a.sweep(&path, 5, 0.0, out, true, IRON));
        // A foot pad under its curl.
        art.smooth(40.0, |a| {
            a.lathe(
                Affine3A::from_translation(out * 0.212),
                &[(0.0, 0.026), (0.012, 0.022), (0.018, 0.0)],
                6,
                0.0,
                IRON,
            );
        });
    }
    // The brace ring between the legs.
    let r = 0.164;
    art.hoop(Vec3::Y * 0.25, Vec2::splat(r), 0.008, 12, 4, IRON);
    // The bowl: hammered iron, its rim rolled out, blackened inside.
    let inside = Mat::new(layer::IRON, 0.35, 0.3, 0.27);
    art.smooth(60.0, |a| {
        // Open at the top: the inside is its own surface, below.
        a.revolve(
            Affine3A::IDENTITY,
            &[
                (0.455, 0.0),
                (0.462, 0.06),
                (0.5, 0.14),
                (0.56, 0.188),
                (0.622, 0.207),
                (BRAZIER_RIM, 0.2),
            ],
            10,
            PI / 10.0,
            false,
            IRON,
        );
    });
    art.smooth(60.0, |a| {
        a.revolve(
            Affine3A::IDENTITY,
            &[
                (BRAZIER_RIM, 0.2),
                (0.625, 0.184),
                (0.58, 0.165),
                (0.55, 0.0),
            ],
            10,
            PI / 10.0,
            false,
            inside,
        );
    });
}

/// A bed of coals in the brazier's bowl, drawn glowing: a low heap broken
/// into lumps, crusted dark in places and glowing through the cracks, a
/// few loose coals on top. Its colours are baked in: yellow-orange where
/// it burns hottest, deep red, and the dark of the crust.
pub(super) fn embers(art: &mut Art) {
    let hot = Vec3::new(1.0, 0.62, 0.2);
    let warm = Vec3::new(0.85, 0.3, 0.07);
    let crust = Vec3::new(0.2, 0.09, 0.04);
    let first = art.mesh.vertices.len();
    art.lathe(
        Affine3A::IDENTITY,
        &[
            (0.56, 0.172),
            (0.585, 0.165),
            (0.605, 0.12),
            (0.618, 0.06),
            (0.622, 0.0),
        ],
        9,
        0.0,
        Mat::new(layer::PLAIN, 1.0, 1.0, 1.0),
    );
    for (i, (x, z, turn, size)) in [
        (0.06f32, -0.04f32, 0.3f32, 0.034f32),
        (-0.07, -0.02, 1.1, 0.03),
        (-0.01, 0.07, 2.0, 0.036),
        (0.08, 0.06, 0.7, 0.026),
        (-0.06, -0.09, 2.6, 0.028),
        (0.0, -0.005, 1.6, 0.03),
        (0.11, -0.02, 2.9, 0.022),
    ]
    .into_iter()
    .enumerate()
    {
        let h = 0.62 - 0.35 * (x * x + z * z).sqrt() + 0.004 * i as f32;
        let tilt = Quat::from_rotation_y(turn) * Quat::from_rotation_x(0.3 * (turn - 1.5));
        art.taper(
            Affine3A::from_rotation_translation(tilt, Vec3::new(x, h - size * 0.4, z)),
            0.0,
            Vec2::new(size, size * 0.8),
            size * 0.9,
            Vec2::new(size * 0.7, size * 0.6),
            Mat::new(layer::PLAIN, 1.0, 1.0, 1.0),
        );
    }
    // Colour each face by a hash of where it is: most of it glowing, the
    // hottest where it faces up, crust in patches.
    let n = art.mesh.vertices.len();
    for t in (0..art.mesh.indices.len()).step_by(3) {
        let i = art.mesh.indices[t] as usize;
        if i < first {
            continue;
        }
        let tri = [0, 1, 2]
            .map(|k| Vec3::from(art.mesh.vertices[art.mesh.indices[t + k] as usize].position));
        let mid = (tri[0] + tri[1] + tri[2]) / 3.0;
        let key = (mid * 997.0).as_ivec3();
        let r = ((key.x.wrapping_mul(73_856_093)
            ^ key.y.wrapping_mul(19_349_663)
            ^ key.z.wrapping_mul(83_492_791))
        .rem_euclid(1000)) as f32
            / 1000.0;
        let up = Vec3::from(art.mesh.vertices[i].normal).y.max(0.0);
        let colour = if r < 0.28 {
            crust * (0.8 + 0.4 * r)
        } else {
            warm.lerp(hot, (0.4 * up + 0.8 * (r - 0.28)).min(1.0))
        };
        for k in 0..3 {
            let v = art.mesh.indices[t + k] as usize;
            if v < n {
                art.mesh.vertices[v].tint = colour.to_array();
            }
        }
    }
}
