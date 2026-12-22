//! What a caster carries in the other hand: a skull, books, and the things
//! a rite needs. Most stand on the floor as they would on an altar.

use super::bench::*;
use super::*;
use crate::textures::regalia::{EMBROIDERY, LEAVES, PAGE, PAGE_CIRCLE, SPINE, TOME};

const ALTAR: IconView = IconView::new(24.0, 18.0, 0.0);

pub(super) fn work(base: Base) -> Work {
    match base {
        Base::Tome => Work::new(tome, Pose::Laid, IconView::new(-32.0, 46.0, 0.0)).lit(tome_stone),
        Base::Grimoire => {
            Work::new(grimoire, Pose::Laid, IconView::new(22.0, 52.0, 0.0)).lit(grimoire_rite)
        }
        Base::Orb => Work::new(orb, Pose::Stood, ALTAR).lit(orb_fire),
        Base::Censer => Work::new(censer, Pose::Stood, ALTAR).lit(censer_coals),
        Base::Candle => {
            Work::new(candle, Pose::Stood, IconView::new(20.0, 24.0, 0.0)).lit(candle_flame)
        }
        Base::Bell => Work::new(bell, Pose::Stood, IconView::new(20.0, 12.0, 18.0)).lit(bell_band),
        Base::Mirror => {
            Work::new(mirror, Pose::Laid, IconView::new(12.0, 66.0, 34.0)).lit(mirror_stone)
        }
        Base::Hourglass => {
            Work::new(hourglass, Pose::Stood, IconView::new(30.0, 14.0, 0.0)).lit(hourglass_sand)
        }
        Base::Chalice => {
            Work::new(chalice, Pose::Stood, IconView::new(20.0, 26.0, 0.0)).lit(chalice_wine)
        }
        _ => Work::new(focus, Pose::Stood, ALTAR).lit(focus_eyes),
    }
}

/// Bound leather, as [`TOME`] and [`SPINE`] are painted.
const BINDING: Mat = Mat::new(layer::LEATHER, 1.35, 0.72, 0.5);

/// Paints everything built by `f` with the cut edges of leaves: `s` through
/// the thickness (z) and `t` along whichever way the face is long.
fn leaved(art: &mut Art, z: (f32, f32), span: f32, f: impl FnOnce(&mut Art)) {
    let first = art.mesh.vertices.len();
    f(art);
    for v in &mut art.mesh.vertices[first..] {
        let along = if v.normal[0].abs() > 0.5 {
            v.position[1]
        } else {
            v.position[0]
        };
        v.uv = LEAVES.uv((v.position[2] - z.0) / (z.1 - z.0), 0.5 + along / span);
        v.layer = layer::REGALIA;
    }
}

/// A great book, shut: thick boards in tooled red-brown leather, a round
/// ribbed spine, brass on its corners, two straps over the fore-edge and a
/// stone set in the middle of the front board.
fn tome(art: &mut Art) {
    let (w, h, t) = (0.08, 0.108, 0.034);
    leaved(art, (-t, t), 0.24, |a| {
        a.block(
            Vec3::new(-w + 0.007, -h + 0.007, -t + 0.006),
            Vec3::new(w, h - 0.007, t - 0.006),
            PATCH,
        );
    });
    for z in [-t, t - 0.007] {
        art.block(
            Vec3::new(-w, -h, z),
            Vec3::new(w - 0.004, h, z + 0.007),
            BINDING,
        );
    }
    plaque(
        art,
        -t - 0.0006,
        &[(-w, -h), (w - 0.004, -h), (w - 0.004, h), (-w, h)],
        TOME,
        PATCH,
    );
    // The spine, rounded, from the back board to the front.
    let grid: Vec<Vec<Node>> = [1.0f32, 0.62, 0.5, -0.5, -0.62, -1.0]
        .iter()
        .map(|&v| {
            (0..=6)
                .map(|k| {
                    let a = PI * k as f32 / 6.0;
                    let r = 1.0 + 0.0 * v;
                    node(
                        Vec3::new(w - 0.004 + 0.016 * a.sin() * r, h * v, t * a.cos()),
                        k as f32 / 6.0,
                        (1.0 - v) / 2.0,
                    )
                })
                .collect()
        })
        .collect();
    art.smooth(60.0, |a| sheet(a, &grid, Some(SPINE), |_, _| PATCH));
    // Corner plates, and a nail in each.
    for (sx, sy) in [(-1.0f32, 1.0f32), (-1.0, -1.0), (1.0, 1.0), (1.0, -1.0)] {
        let x = if sx > 0.0 { w - 0.004 } else { w + 0.0015 };
        let (cx, cy) = (sx * x, sy * (h + 0.0015));
        cutout(
            art,
            &[
                (cx, cy),
                (cx - sx * 0.04, cy),
                (cx - sx * 0.026, cy - sy * 0.022),
                (cx, cy - sy * 0.04),
            ],
            -t - 0.0035,
            -t + 0.008,
            BRASS,
            OLD_BRASS,
        );
    }
    // Straps from the back board round the fore-edge to the front.
    for y in [0.052, -0.052] {
        for (min, max, m) in [
            (
                Vec3::new(-w - 0.004, y - 0.009, -t - 0.003),
                Vec3::new(-w, y + 0.009, t),
                DARK_HIDE,
            ),
            (
                Vec3::new(-w - 0.004, y - 0.009, -t - 0.004),
                Vec3::new(-w + 0.028, y + 0.009, -t - 0.0005),
                DARK_HIDE,
            ),
            (
                Vec3::new(-w + 0.016, y - 0.012, -t - 0.007),
                Vec3::new(-w + 0.032, y + 0.012, -t - 0.001),
                BRASS,
            ),
        ] {
            art.block(min, max, m);
        }
    }
    collet(
        art,
        Vec3::new(0.002, 0.0, -t),
        Vec3::NEG_Z,
        0.015,
        0.009,
        BRASS,
    );
}

fn tome_stone(art: &mut Art) {
    cut(
        art,
        Vec3::new(0.002, 0.0, -0.041),
        Vec3::NEG_Z,
        0.0155,
        0.011,
        8,
        LIGHT,
    );
}

/// Half an open book's width and height, and how its leaves arch from the
/// gutter out to their edge: (across, how high).
const OPEN: Vec2 = Vec2::new(0.13, 0.095);
const ARCH: [(f32, f32); 6] = [
    (0.0, 0.012),
    (0.08, 0.03),
    (0.25, 0.041),
    (0.5, 0.039),
    (0.8, 0.03),
    (1.0, 0.022),
];

/// How high the open page stands `u` of the way out from the gutter.
fn arch(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    let i = ARCH.windows(2).position(|w| u <= w[1].0).unwrap_or(4);
    let (a, b) = (ARCH[i], ARCH[i + 1]);
    a.1 + (b.1 - a.1) * (u - a.0) / (b.0 - a.0)
}

/// A book that ought not to be read, lying open: two thick banks of brown
/// leaves arching from the gutter, written close and drawn on, over boards
/// of black hide with iron corners, a leaf half turned and a red ribbon.
fn grimoire(art: &mut Art) {
    art.block(
        Vec3::new(-OPEN.x - 0.008, -OPEN.y - 0.008, 0.0),
        Vec3::new(OPEN.x + 0.008, OPEN.y + 0.008, 0.009),
        DARK_HIDE,
    );
    for side in [1.0f32, -1.0] {
        // From the viewer's left to right: out to in on the left page, in
        // to out on the right.
        let us: Vec<(f32, f32)> = if side > 0.0 {
            ARCH.iter().rev().copied().collect()
        } else {
            ARCH.to_vec()
        };
        let row = |y: f32, t: f32| -> Vec<Node> {
            us.iter()
                .map(|&(u, z)| {
                    // The far corners curl.
                    let curl = 0.01 * u.powi(3) * (y / OPEN.y).max(0.0);
                    node(Vec3::new(side * u * OPEN.x, y, -z - curl), u, t)
                })
                .collect()
        };
        let turned = side > 0.0;
        let t = |t: f32| if turned { 1.0 - t } else { t };
        let grid = vec![row(OPEN.y, t(0.0)), row(0.0, t(0.5)), row(-OPEN.y, t(1.0))];
        art.smooth(60.0, |a| sheet(a, &grid, Some(PAGE), |_, _| PATCH));
        // The cut edges: foot, head and side.
        for (y, up) in [(-OPEN.y, false), (OPEN.y, true)] {
            let mut top: Vec<Node> = us
                .iter()
                .map(|&(u, z)| {
                    let curl = if up { 0.01 * u.powi(3) } else { 0.0 };
                    node(Vec3::new(side * u * OPEN.x, y, -z - curl), 0.0, u)
                })
                .collect();
            let mut foot: Vec<Node> = us
                .iter()
                .map(|&(u, _)| node(Vec3::new(side * u * OPEN.x, y, 0.0), 1.0, u))
                .collect();
            if up {
                top.reverse();
                foot.reverse();
            }
            // Seen from below, the page's edge is the top of the strip.
            sheet(art, &[top, foot], Some(LEAVES), |_, _| PATCH);
        }
        let x = side * OPEN.x;
        let (hi, lo) = (OPEN.y, -OPEN.y);
        let (za, zb) = (-ARCH[5].1 - 0.01, -ARCH[5].1);
        let c = |y: f32, z: f32, s: f32, t: f32| node(Vec3::new(x, y, z), s, t);
        let strip = if side > 0.0 {
            vec![
                vec![c(hi, 0.0, 1.0, 0.0), c(hi, za, 0.0, 0.0)],
                vec![c(lo, 0.0, 1.0, 1.0), c(lo, zb, 0.0, 1.0)],
            ]
        } else {
            vec![
                vec![c(hi, za, 0.0, 0.0), c(hi, 0.0, 1.0, 0.0)],
                vec![c(lo, zb, 0.0, 1.0), c(lo, 0.0, 1.0, 1.0)],
            ]
        };
        sheet(art, &strip, Some(LEAVES), |_, _| PATCH);
        for sy in [1.0f32, -1.0] {
            let (cx, cy) = (side * (OPEN.x + 0.0095), sy * (OPEN.y + 0.0095));
            cutout(
                art,
                &[(cx, cy), (cx - side * 0.034, cy), (cx, cy - sy * 0.034)],
                -0.004,
                0.01,
                IRON,
                IRON,
            );
        }
    }
    // A leaf standing half turned, blank on the side that shows.
    let old = Mat::new(layer::BONE, 0.68, 0.55, 0.38);
    let leaf = |y: f32| {
        [
            Vec3::new(0.0, y, -0.014),
            Vec3::new(0.018, y, -0.05),
            Vec3::new(0.05, y * 0.97, -0.068),
            Vec3::new(0.092, y * 0.93, -0.066),
        ]
    };
    let (top, foot) = (leaf(OPEN.y - 0.004), leaf(-OPEN.y + 0.006));
    for k in 0..3 {
        art.sheet(&[top[k], top[k + 1], foot[k + 1], foot[k]], old, old);
    }
    // The ribbon, out over the foot of the page.
    let red = Mat::new(layer::CLOTH, 0.42, 0.08, 0.06);
    bar(
        art,
        &[
            Vec3::new(-0.012, 0.02, -0.036),
            Vec3::new(-0.018, -0.06, -0.038),
            Vec3::new(-0.024, -OPEN.y - 0.002, -0.036),
            Vec3::new(-0.026, -OPEN.y - 0.02, -0.01),
            Vec3::new(-0.034, -OPEN.y - 0.045, -0.004),
        ],
        0.0055,
        0.002,
        red,
    );
}

/// The rite drawn on the right-hand page, alight.
fn grimoire_rite(art: &mut Art) {
    let (cs, ct, cr) = PAGE_CIRCLE;
    let r = 2.0 * cr * OPEN.x / 2.0;
    let centre = Vec2::new(-cs * OPEN.x, OPEN.y - ct * 2.0 * OPEN.y);
    let on = |p: Vec2| Vec3::new(p.x, p.y, -arch(-p.x / OPEN.x) - 0.0022);
    let ring = |r: f32, w: f32, n: usize, a: &mut Art| {
        let path: Vec<(Vec3, f32, f32)> = (0..n)
            .map(|k| {
                let a = TAU * k as f32 / n as f32;
                (on(centre + Vec2::new(a.sin(), a.cos()) * r), w, 0.001)
            })
            .collect();
        hoop_of(a, &path, 4, PI / 4.0, Vec3::Z, LIGHT);
    };
    ring(r, 0.0026, 18, art);
    for k in 0..3 {
        let at = |k: usize| {
            let a = TAU * k as f32 / 3.0;
            centre + Vec2::new(a.sin(), a.cos()) * r * 0.78
        };
        let (a, b) = (at(k), at(k + 1));
        bar(
            art,
            &[on(a), on((a + b) / 2.0), on(b)],
            0.0014,
            0.0012,
            LIGHT,
        );
    }
}

/// Where the orb hangs in its claws, and its radius.
const ORB: Vec3 = Vec3::new(0.0, 0.118, 0.0);
const ORB_R: f32 = 0.062;

/// A globe of smoky glass held up in three clawed fingers of black iron on
/// a stepped foot.
fn orb(art: &mut Art) {
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.0, 0.062),
            (0.01, 0.064),
            (0.016, 0.054),
            (0.026, 0.046),
            (0.034, 0.024),
            (0.05, 0.014),
            (0.06, 0.018),
        ],
        8,
        IRON,
    );
    art.smooth(80.0, |a| {
        a.ball(
            ORB,
            Vec3::splat(ORB_R),
            10,
            6,
            Mat::new(layer::PLAIN, 0.07, 0.075, 0.085),
        )
    });
    // Brass hoops that hold it, crossed at the head under a small finial.
    for turn in [0.0f32, PI / 2.0] {
        art.transformed(
            Affine3A::from_translation(ORB)
                * Affine3A::from_rotation_y(turn + 0.35)
                * Affine3A::from_rotation_x(PI / 2.0),
            |a| {
                a.smooth(70.0, |a| {
                    a.hoop(
                        Vec3::ZERO,
                        Vec2::splat(ORB_R + 0.0025),
                        0.0036,
                        14,
                        3,
                        BRASS,
                    )
                })
            },
        );
    }
    bead(art, ORB + Vec3::Y * (ORB_R + 0.005), 0.0088, BRASS);
    for k in 0..3 {
        let a = TAU * (k as f32 + 0.5) / 3.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let at = |r: f32, y: f32| out * r + Vec3::Y * y;
        art.smooth(60.0, |art| {
            art.sweep(
                &[
                    (at(0.008, 0.045), 0.0075, 0.0075),
                    (at(0.045, 0.05), 0.0085, 0.0085),
                    (at(0.067, 0.082), 0.0075, 0.0075),
                    (at(0.071, 0.122), 0.0065, 0.0065),
                    (at(0.052, 0.165), 0.0, 0.0),
                ],
                4,
                0.0,
                out.cross(Vec3::Y),
                false,
                IRON,
            );
        });
        stud(art, at(0.072, 0.09), out, 0.008, BRASS);
    }
}

/// The light that fills the globe, inside its claws.
fn orb_fire(art: &mut Art) {
    art.smooth(80.0, |a| {
        a.ball(ORB, Vec3::splat(ORB_R + 0.0012), 10, 6, LIGHT)
    });
}

/// A brass thurible standing on its foot: a round bowl under a domed lid
/// pierced for the smoke, and three chains gathered to a ring.
fn censer(art: &mut Art) {
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.0, 0.04),
            (0.009, 0.038),
            (0.017, 0.018),
            (0.026, 0.02),
            (0.044, 0.05),
            (0.066, 0.06),
            (0.084, 0.063),
        ],
        10,
        BRASS,
    );
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.086, 0.058),
            (0.11, 0.052),
            (0.13, 0.036),
            (0.14, 0.02),
            (0.15, 0.016),
            (0.158, 0.02),
            (0.178, 0.0),
        ],
        10,
        OLD_BRASS,
    );
    // The bed of coals under the lid.
    disc(art, Vec3::Y * 0.0925, Vec3::Y, 0.034, 6, HOLLOW);
    for k in 0..3 {
        let a = TAU * (k as f32 + 0.5) / 3.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let (foot, top) = (out * 0.066 + Vec3::Y * 0.08, out * 0.008 + Vec3::Y * 0.252);
        bead(art, foot, 0.0085, BRASS);
        let pts: Vec<Vec3> = (0..=5)
            .map(|i| {
                let v = i as f32 / 5.0;
                foot.lerp(top, v) + out * 0.022 * (PI * v).sin()
            })
            .collect();
        chain(art, &pts, 0.006, BRASS);
    }
    art.transformed(
        Affine3A::from_translation(Vec3::Y * 0.264) * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.0155), 0.0035, 8, 3, BRASS),
    );
}

/// The coals through the lid's piercings.
fn censer_coals(art: &mut Art) {
    for k in 0..8 {
        art.transformed(Affine3A::from_rotation_y(TAU * k as f32 / 8.0), |a| {
            let (lo, hi) = (
                Vec3::new(0.0, 0.092, -0.0585),
                Vec3::new(0.0, 0.122, -0.0455),
            );
            let mid = lo.lerp(hi, 0.4) + Vec3::NEG_Z * 0.0012;
            let w = Vec3::X * 0.0085;
            a.quad([mid - w, lo, mid + w, hi], LIGHT);
        });
    }
}

/// A fat candle burnt half down in a pricket dish of black iron with a
/// thumb ring, the wax run down its sides and pooled in the dish.
fn candle(art: &mut Art) {
    let wax = Mat::new(layer::BONE, 1.0, 0.9, 0.68);
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.0, 0.05),
            (0.005, 0.054),
            (0.012, 0.072),
            (0.02, 0.078),
            (0.022, 0.074),
            (0.013, 0.064),
            (0.012, 0.03),
        ],
        10,
        IRON,
    );
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.092, 0.018, 0.0))
            * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.0175), 0.0045, 8, 3, IRON),
    );
    // The pool, the candle, and the hollow burnt in the top of it.
    art.smooth(60.0, |a| {
        a.lathe(
            Affine3A::from_scale(Vec3::new(1.0, 1.0, 0.92)),
            &[
                (0.012, 0.056),
                (0.02, 0.05),
                (0.027, 0.035),
                (0.05, 0.0305),
                (0.132, 0.0285),
                (0.139, 0.026),
                (0.13, 0.013),
            ],
            11,
            0.0,
            wax,
        );
        // Runs of wax, each ending in a drop.
        for (turn, top, foot, r) in [
            (0.5f32, 0.137, 0.058, 0.0085f32),
            (-0.55, 0.137, 0.086, 0.007),
            (3.4, 0.136, 0.07, 0.0075),
            (-1.7, 0.136, 0.036, 0.0085),
        ] {
            let out = Vec3::new(turn.sin(), 0.0, -turn.cos());
            a.sweep(
                &[
                    (out * 0.022 + Vec3::Y * top, 0.5 * r, 0.5 * r),
                    (out * 0.0275 + Vec3::Y * (top - 0.006), r, 0.8 * r),
                    (out * 0.029 + Vec3::Y * (foot + 0.014), 0.8 * r, 0.7 * r),
                    (out * 0.03 + Vec3::Y * (foot + 0.004), 1.2 * r, r),
                    (out * 0.029 + Vec3::Y * (foot - 0.004), 0.0, 0.0),
                ],
                5,
                0.0,
                out,
                false,
                wax,
            );
        }
    });
    art.limb(
        Vec3::new(0.0, 0.128, 0.0),
        Vec3::new(0.002, 0.152, 0.0),
        0.0028,
        0.0022,
        4,
        HOLLOW,
    );
}

fn candle_flame(art: &mut Art) {
    art.smooth(80.0, |a| {
        a.sweep(
            &[
                (Vec3::new(0.001, 0.14, 0.0), 0.0, 0.0),
                (Vec3::new(0.002, 0.15, 0.0), 0.0105, 0.0105),
                (Vec3::new(0.003, 0.163, 0.0), 0.014, 0.014),
                (Vec3::new(0.0015, 0.183, 0.0), 0.0095, 0.0095),
                (Vec3::new(-0.0025, 0.196, 0.0), 0.004, 0.004),
                (Vec3::new(-0.001, 0.21, 0.0), 0.0, 0.0),
            ],
            8,
            0.0,
            Vec3::Z,
            false,
            LIGHT,
        );
    });
}

/// A priest's hand bell: bronze, flared at the lip, a band of gold work
/// round its waist, and a turned black handle.
fn bell(art: &mut Art) {
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.008, 0.066),
            (0.0, 0.076),
            (0.008, 0.079),
            (0.02, 0.072),
            (0.045, 0.058),
            (0.075, 0.052),
            (0.1, 0.044),
            (0.114, 0.028),
            (0.118, 0.012),
        ],
        14,
        BRONZE,
    );
    // Its clapper, which the floor keeps still.
    bead(art, Vec3::Y * 0.036, 0.014, IRON);
    let turn = |r0: f32, y0: f32, r1: f32, y1: f32| -> Vec<Vec<Node>> {
        [(r1, y1, 0.0), (r0, y0, 1.0)]
            .iter()
            .map(|&(r, y, s)| {
                (0..=14)
                    .map(|k| {
                        // Round from the viewer's left to their right.
                        let a = TAU * k as f32 / 14.0;
                        node(Vec3::new(r * a.cos(), y, -r * a.sin()), s, k as f32 / 7.0)
                    })
                    .collect()
            })
            .collect()
    };
    art.smooth(60.0, |a| {
        sheet(
            a,
            &turn(0.0615, 0.043, 0.0555, 0.072),
            Some(EMBROIDERY),
            |_, _| dyed(0.95, 0.75, 0.55),
        );
    });
    turned(
        art,
        Affine3A::IDENTITY,
        &[
            (0.112, 0.016),
            (0.122, 0.02),
            (0.13, 0.011),
            (0.15, 0.0145),
            (0.178, 0.017),
            (0.196, 0.0105),
            (0.205, 0.017),
            (0.218, 0.0),
        ],
        true,
        DARK_WOOD,
    );
}

/// Two lines of light either side of the bell's band.
fn bell_band(art: &mut Art) {
    for (y, r) in [(0.0385, 0.0632), (0.0765, 0.0536)] {
        art.smooth(80.0, |a| {
            a.hoop(Vec3::Y * y, Vec2::splat(r), 0.0028, 18, 4, LIGHT);
        });
    }
}

/// A lady's hand mirror of tarnished silver, its glass gone dark and
/// cracked across, a crest at its head and a turned handle.
fn mirror(art: &mut Art) {
    const C: f32 = 0.065;
    let (rx, ry) = (0.068, 0.082);
    let rim: Vec<(Vec3, f32, f32)> = oval(16, (0.0, C), rx, ry)
        .into_iter()
        .map(|(x, y)| (Vec3::new(x, y, 0.0), 0.0095, 0.011))
        .collect();
    art.smooth(60.0, |a| hoop_of(a, &rim, 4, 0.0, Vec3::Z, SILVER));
    cutout(
        art,
        &oval(14, (0.0, C), rx, ry),
        0.004,
        0.009,
        TARNISHED,
        TARNISHED,
    );
    // The glass, a slant of light across it: painted in, as nothing here
    // reflects.
    let grid: Vec<Vec<Node>> = (0..=6)
        .map(|i| {
            let v = 1.0 - i as f32 / 3.0;
            let half = (1.0 - v * v).max(0.0).sqrt();
            (0..=6)
                .map(|j| {
                    let u = (1.0 - j as f32 / 3.0) * half;
                    let slant = u * 0.8 + v * 0.6;
                    let shine = (1.0 - ((slant - 0.35) / 0.22).abs()).max(0.0);
                    let low = (1.0 - ((slant + 0.35) / 0.15).abs()).max(0.0);
                    Node {
                        p: Vec3::new(u * rx * 0.95, C + v * ry * 0.95, -0.002),
                        s: 0.0,
                        t: 0.0,
                        k: 0.45 + 1.2 * shine + 0.5 * low,
                    }
                })
                .collect()
        })
        .collect();
    sheet(art, &grid, None, |_, _| {
        Mat::new(layer::STEEL, 0.3, 0.36, 0.42)
    });
    strokes(
        art,
        -0.0032,
        0.0009,
        &[
            ((-0.05, 0.1), (-0.012, 0.07)),
            ((-0.012, 0.07), (0.012, 0.074)),
            ((0.012, 0.074), (0.05, 0.03)),
            ((-0.012, 0.07), (-0.03, 0.012)),
        ],
        SOCKET,
    );
    // Four small shells round the rim, the crest, and the handle.
    for a in [0.6f32, 2.54, 3.74, 5.68] {
        let at = Vec3::new(rx * a.cos() * 1.1, C + ry * a.sin() * 1.1, 0.0);
        bead(art, at, 0.0115, SILVER);
    }

    collet(
        art,
        Vec3::new(0.0, 0.16, 0.004),
        Vec3::NEG_Z,
        0.0135,
        0.014,
        SILVER,
    );
    art.smooth(50.0, |a| {
        a.lathe(
            along(Vec3::new(0.0, -0.13, 0.0), Vec3::ZERO, 1.0, 1.0),
            &[
                (0.0, 0.0),
                (0.03, 0.013),
                (0.12, 0.016),
                (0.18, 0.009),
                (0.45, 0.0135),
                (0.72, 0.009),
                (0.8, 0.017),
                (0.9, 0.015),
                (1.0, 0.024),
            ],
            7,
            0.0,
            SILVER,
        );
    });
}

fn mirror_stone(art: &mut Art) {
    cabochon(
        art,
        Vec3::new(0.0, 0.16, -0.008),
        0.0145,
        0.0145,
        0.01,
        LIGHT,
    );
}

/// The outline of an hourglass's bulbs, from the foot up.
const BULBS: [(f32, f32); 11] = [
    (0.02, 0.018),
    (0.028, 0.034),
    (0.048, 0.042),
    (0.07, 0.036),
    (0.088, 0.018),
    (0.1, 0.0065),
    (0.112, 0.018),
    (0.13, 0.036),
    (0.152, 0.042),
    (0.172, 0.034),
    (0.18, 0.018),
];

/// An hourglass between two round boards of dark wood on four turned posts,
/// brass at its neck.
fn hourglass(art: &mut Art) {
    for y in [0.0, 0.18] {
        art.smooth(40.0, |a| {
            a.lathe(
                Affine3A::from_translation(Vec3::Y * y),
                &[(0.0, 0.067), (0.014, 0.068), (0.02, 0.062)],
                11,
                0.0,
                DARK_WOOD,
            );
        });
    }
    art.smooth(60.0, |a| {
        a.revolve(Affine3A::IDENTITY, &BULBS, 9, 0.0, false, GLASS_DARK);
    });
    upright(
        art,
        0.0,
        0.0,
        &[(0.094, 0.012), (0.1, 0.0145), (0.106, 0.012)],
        8,
        BRASS,
    );
    for k in 0..4 {
        let a = TAU * (k as f32 + 0.5) / 4.0;
        let (x, z) = (0.055 * a.sin(), -0.055 * a.cos());
        upright(
            art,
            x,
            z,
            &[
                (0.018, 0.0065),
                (0.092, 0.0062),
                (0.1, 0.009),
                (0.108, 0.0062),
                (0.182, 0.0065),
            ],
            4,
            BRASS,
        );
    }
}

/// Its sand, most of it run through.
fn hourglass_sand(art: &mut Art) {
    let at = |y: f32| {
        let i = BULBS.windows(2).position(|w| y <= w[1].0).unwrap_or(9);
        let (a, b) = (BULBS[i], BULBS[i + 1]);
        a.1 + (b.1 - a.1) * (y - a.0) / (b.0 - a.0) + 0.0012
    };
    art.smooth(60.0, |a| {
        for ys in [
            &[0.021, 0.028, 0.048, 0.062][..],
            &[0.108, 0.112, 0.124][..],
        ] {
            let profile: Vec<(f32, f32)> = ys.iter().map(|&y| (y, at(y))).collect();
            a.lathe(Affine3A::IDENTITY, &profile, 10, 0.0, LIGHT);
        }
    });
}

/// A gilt chalice: a broad cup on a knopped stem and a wide lobed foot, two
/// scrolled handles.
fn chalice(art: &mut Art) {
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.0, 0.056),
            (0.006, 0.058),
            (0.014, 0.046),
            (0.024, 0.02),
            (0.05, 0.0105),
            (0.056, 0.02),
            (0.067, 0.025),
            (0.078, 0.02),
            (0.084, 0.0115),
            (0.096, 0.018),
            (0.11, 0.047),
            (0.13, 0.062),
            (0.175, 0.07),
            (0.18, 0.073),
            (0.16, 0.061),
        ],
        12,
        BRASS,
    );
    art.mirrored(|a| {
        let path: Vec<(Vec3, f32, f32)> = [
            (0.062, 0.162, 0.005),
            (0.085, 0.17, 0.0055),
            (0.099, 0.152, 0.006),
            (0.092, 0.126, 0.0055),
            (0.07, 0.112, 0.005),
            (0.05, 0.114, 0.0045),
        ]
        .map(|(x, y, r)| (Vec3::new(x, y, 0.0), r, r))
        .to_vec();
        a.smooth(60.0, |a| a.sweep(&path, 4, 0.0, Vec3::Z, true, BRASS));
    });
    // The dregs.
    disc(art, Vec3::Y * 0.16, Vec3::Y, 0.035, 6, OLD_BRASS);
    for k in 0..6 {
        let a = TAU * k as f32 / 6.0;
        let out = Vec3::new(a.sin(), 0.35, -a.cos());
        stud(
            art,
            Vec3::new(0.05 * a.sin(), 0.011, -0.05 * a.cos()),
            out,
            0.0065,
            SILVER,
        );
    }
}

/// What is in it.
fn chalice_wine(art: &mut Art) {
    art.lathe(
        Affine3A::IDENTITY,
        &[(0.164, 0.0575), (0.1665, 0.0615)],
        12,
        PI / 12.0,
        LIGHT,
    );
}
